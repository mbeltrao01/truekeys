//! Short-press vs hold disambiguation for keys that bind `short:` and/or `hold:` targets.
//!
//! When a key carries `short:` / `short(a-b):` and/or `hold:` targets (for example `[foot] E`,
//! where a short press picks up a dropped weapon on `F21` before other interact actions on `F22`,
//! while holding `E` holds `F22` to carry a corpse without firing `PICKUP`):
//! - pressing the key records the press without firing either side yet;
//! - releasing it before `hold_ms` schedules its `short:` targets (from release);
//! - holding it past `hold_ms` activates its `hold:` targets continuously until release (and
//!   never fires the `short:` targets on release);
//! - `double:` targets are on while the second press of a double press is held (at least `tap_ms`):
//!   the key let go before `hold_ms` and pressed again within `double_ms`. A key with both waits that
//!   long before its `short:` targets go out, so a double press never fires them;
//! - losing focus or changing to a binding without `short:`/`hold:` cancels cleanly without
//!   firing stale `short:` targets.
//!
//! Pure; tested on the host.

use alloc::vec::Vec;

use crate::config::Target;

/// Whether a binding list uses `short:` or `hold:` targets.
pub fn uses_short_or_hold(targets: &[Target]) -> bool {
    targets.iter().any(|t| t.short || t.hold || t.double)
}

/// A `repeat(on-off):` target, `held` ms after its key went down: pressed now?
#[cfg_attr(test, allow(dead_code))]
pub fn repeat_on(held: u64, (on, off): (u32, u32)) -> bool {
    held % (u64::from(on) + u64::from(off)).max(1) < u64::from(on)
}

#[derive(Clone, Debug)]
struct Entry {
    code: u16,
    pressed_at: u64,
    entered_hold: bool,
    /// Let go after a short press, waiting for the second one of a `double:`: since when.
    let_go: Option<u64>,
    /// The second press is down.
    second: bool,
    targets: Vec<Target>,
}

/// Output of one frame's [`TapHold::step`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Step {
    /// `hold:` targets currently held down this frame.
    pub held: Vec<Target>,
    /// `short:` targets just triggered on release: `(target, on_ms, off_ms)`.
    pub fired: Vec<(Target, u64, u64)>,
}

#[derive(Clone, Debug, Default)]
pub struct TapHold {
    /// How soon the second press of a double press has to come (`[options] double_ms`).
    pub double_ms: u64,
    entries: Vec<Entry>,
}

impl TapHold {
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// Advances all tracked `short:` / `hold:` keys for one frame.
    ///
    /// - `held`: keys currently physically down (already filtered for active overlays like phone).
    /// - `was_down`: whether `code` was already down on the previous frame (prevents a key held
    ///   across a state transition from starting a new short-press entry mid-hold).
    /// - `lookup`: the active binding for `code` in the current section chain.
    pub fn step<'a>(
        &mut self,
        now: u64,
        hold_ms: u64,
        tap_ms: u64,
        focused: bool,
        held: &[u16],
        was_down: impl Fn(u16) -> bool,
        lookup: impl Fn(u16) -> Option<&'a [Target]>,
    ) -> Step {
        let mut out = Step::default();
        if !focused {
            self.entries.clear();
            return out;
        }
        // Start tracking freshly pressed keys whose current binding has short:/hold: targets.
        for &code in held {
            if self.entries.iter().any(|e| e.code == code) || was_down(code) {
                continue;
            }
            if let Some(targets) = lookup(code) {
                if uses_short_or_hold(targets) {
                    self.entries.push(Entry {
                        code,
                        pressed_at: now,
                        entered_hold: false,
                        let_go: None,
                        second: false,
                        targets: targets.to_vec(),
                    });
                }
            }
        }
        // Update existing entries: hold after hold_ms, fire short: on early release, or cancel if
        // the key's active section no longer uses short:/hold:.
        let mut keep = Vec::with_capacity(self.entries.len());
        for mut e in self.entries.drain(..) {
            let still_same_mode = lookup(e.code).is_some_and(uses_short_or_hold);
            let short = |out: &mut Step, at: u64| {
                for t in e.targets.iter().filter(|t| t.short) {
                    let (from, to) = match t.window {
                        (0, 0) => (0, tap_ms),
                        (a, b) => (u64::from(a), u64::from(b)),
                    };
                    out.fired.push((t.clone(), at + from, at + to));
                }
            };
            if !still_same_mode {
                continue;
            }
            if e.second {
                if held.contains(&e.code) {
                    out.held.extend(e.targets.iter().filter(|t| t.double).cloned());
                    keep.push(e);
                } else if now < e.pressed_at + tap_ms {
                    // Let go at once: still a press the game sees.
                    let until = e.pressed_at + tap_ms;
                    out.fired.extend(e.targets.iter().filter(|t| t.double).map(|t| (t.clone(), now, until)));
                }
                continue;
            }
            if let Some(at) = e.let_go {
                if now.saturating_sub(at) > self.double_ms {
                    // No second press came. One that comes now is a first press again.
                    short(&mut out, now);
                    if held.contains(&e.code) {
                        (e.let_go, e.pressed_at) = (None, now);
                        keep.push(e);
                    }
                } else {
                    if held.contains(&e.code) {
                        (e.second, e.pressed_at) = (true, now);
                        out.held.extend(e.targets.iter().filter(|t| t.double).cloned());
                    }
                    keep.push(e);
                }
                continue;
            }
            if held.contains(&e.code) {
                if !e.entered_hold && now.saturating_sub(e.pressed_at) >= hold_ms {
                    e.entered_hold = true;
                }
                if e.entered_hold {
                    for t in &e.targets {
                        if t.hold {
                            out.held.push(t.clone());
                        }
                    }
                }
                keep.push(e);
            } else if !e.entered_hold {
                if e.targets.iter().any(|t| t.double) {
                    e.let_go = Some(now);
                    keep.push(e);
                } else {
                    short(&mut out, now);
                }
            }
        }
        self.entries = keep;
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeats_from_the_press() {
        let on = |ms| repeat_on(ms, (70, 90));
        assert!(on(0) && on(69) && !on(70) && !on(159) && on(160) && !on(230));
    }
    use crate::config::{key_code, Config, What};

    fn foot_cfg() -> Config {
        let (cfg, notes) = Config::parse(
            "[options]\ntap_ms = 120\nhold_ms = 220\n\
             [foot]\nE = short(0-80):key:F21 short(115-195):key:F22 hold:key:F22\n\
             [wheel : -]\nE = tap:HUD_QUICK_SELECT_NEXT_ITEM\n",
        );
        assert!(notes.is_empty(), "{notes:?}");
        cfg
    }

    #[test]
    fn short_press_fires_staggered_taps_and_never_holds() {
        let cfg = foot_cfg();
        let chain = cfg.chain("foot", false);
        let e = key_code("E").unwrap();
        let f21 = key_code("F21").unwrap();
        let f22 = key_code("F22").unwrap();
        let mut th = TapHold::default();

        // Press at t=100, still down at t=180 (< 220ms): nothing sent yet.
        let s1 = th.step(100, cfg.hold_ms, cfg.tap_ms, true, &[e], |_| false, |c| cfg.lookup(&chain, c));
        assert!(s1.held.is_empty() && s1.fired.is_empty());
        let s2 = th.step(180, cfg.hold_ms, cfg.tap_ms, true, &[e], |c| c == e, |c| cfg.lookup(&chain, c));
        assert!(s2.held.is_empty() && s2.fired.is_empty());

        // Release at t=210 (110ms < 220ms): fires F21 [210..290] then F22 [325..405].
        let s3 = th.step(210, cfg.hold_ms, cfg.tap_ms, true, &[], |c| c == e, |c| cfg.lookup(&chain, c));
        assert!(s3.held.is_empty());
        assert_eq!(s3.fired.len(), 2);
        assert_eq!((&s3.fired[0].0.what, s3.fired[0].1, s3.fired[0].2), (&What::Key(f21), 210, 290));
        assert_eq!((&s3.fired[1].0.what, s3.fired[1].1, s3.fired[1].2), (&What::Key(f22), 325, 405));
    }

    #[test]
    fn long_hold_holds_f22_and_never_fires_pickup() {
        let cfg = foot_cfg();
        let chain = cfg.chain("foot", false);
        let e = key_code("E").unwrap();
        let f22 = key_code("F22").unwrap();
        let mut th = TapHold::default();

        let s1 = th.step(100, cfg.hold_ms, cfg.tap_ms, true, &[e], |_| false, |c| cfg.lookup(&chain, c));
        assert!(s1.held.is_empty() && s1.fired.is_empty());
        let s2 = th.step(319, cfg.hold_ms, cfg.tap_ms, true, &[e], |c| c == e, |c| cfg.lookup(&chain, c));
        assert!(s2.held.is_empty() && s2.fired.is_empty());
        // At t=320 (elapsed == 220ms): hold begins.
        let s3 = th.step(320, cfg.hold_ms, cfg.tap_ms, true, &[e], |c| c == e, |c| cfg.lookup(&chain, c));
        assert_eq!(s3.held.len(), 1);
        assert_eq!(s3.held[0].what, What::Key(f22));
        assert!(s3.fired.is_empty());
        // Still held at t=900.
        let s4 = th.step(900, cfg.hold_ms, cfg.tap_ms, true, &[e], |c| c == e, |c| cfg.lookup(&chain, c));
        assert_eq!(s4.held.len(), 1);
        // Release at t=950: stops holding, does NOT fire short: targets.
        let s5 = th.step(950, cfg.hold_ms, cfg.tap_ms, true, &[], |c| c == e, |c| cfg.lookup(&chain, c));
        assert!(s5.held.is_empty() && s5.fired.is_empty());
    }

    /// Runs `keys` (down from / to, ms) at 10 ms a frame until `end`: when F21 (short), F22 (hold)
    /// and F25 (double) were on, as (first, last) ms.
    fn run(presses: &[(u64, u64)], end: u64) -> [Option<(u64, u64)>; 3] {
        let (cfg, notes) = Config::parse("[options]\ntap_ms = 100\nhold_ms = 200\ndouble_ms = 250\n[foot]\nX = short:key:F21 hold:key:F22 double:key:F25\n");
        assert!(notes.is_empty(), "{notes:?}");
        let (chain, x) = (cfg.chain("foot", false), key_code("X").unwrap());
        let mut th = TapHold { double_ms: cfg.double_ms, ..Default::default() };
        let mut on = [None; 3];
        let mut taps: Vec<(Target, u64, u64)> = Vec::new();
        let mut was = false;
        for now in (0..end).step_by(10) {
            let down = presses.iter().any(|&(a, b)| (a..b).contains(&now));
            let held = if down { &[x][..] } else { &[] };
            let s = th.step(now, cfg.hold_ms, cfg.tap_ms, true, held, |_| was, |c| cfg.lookup(&chain, c));
            was = down;
            taps.extend(s.fired);
            let tapped = taps.iter().filter(|t| (t.1..t.2).contains(&now)).map(|t| &t.0);
            for t in s.held.iter().chain(tapped) {
                let i = ["F21", "F22", "F25"].iter().position(|k| t.what == What::Key(key_code(k).unwrap())).unwrap();
                on[i] = Some((on[i].map_or(now, |(a, _)| a), now));
            }
        }
        on
    }

    #[test]
    fn one_press_two_presses_and_a_hold() {
        // One press: its short: once no second one can come.
        assert_eq!(run(&[(0, 60)], 1000), [Some((320, 410)), None, None]);
        // Two: only the double:, as long as the second press lasts.
        assert_eq!(run(&[(0, 60), (200, 600)], 1000), [None, None, Some((200, 590))]);
        // The second let go at once is still tap_ms long.
        assert_eq!(run(&[(0, 60), (200, 210)], 1000), [None, None, Some((200, 290))]);
        // Held: the hold:, and letting go isn't a first press.
        assert_eq!(run(&[(0, 500), (560, 600)], 1000), [Some((860, 950)), Some((200, 490)), None]);
        // Too slow for a double: two single ones.
        assert_eq!(run(&[(0, 60), (400, 460)], 1000), [Some((320, 810)), None, None]);
    }

    #[test]
    fn a_key_without_double_doesnt_wait() {
        let cfg = foot_cfg();
        let (chain, e) = (cfg.chain("foot", false), key_code("E").unwrap());
        let mut th = TapHold { double_ms: 250, ..Default::default() };
        th.step(0, 220, 120, true, &[e], |_| false, |c| cfg.lookup(&chain, c));
        assert_eq!(th.step(50, 220, 120, true, &[], |_| true, |c| cfg.lookup(&chain, c)).fired.len(), 2);
    }

    #[test]
    fn focus_loss_or_layer_change_cancels_without_firing_short() {
        let cfg = foot_cfg();
        let foot = cfg.chain("foot", false);
        let wheel = cfg.with_wheel(foot.clone());
        let e = key_code("E").unwrap();
        let mut th = TapHold::default();

        // Focus lost mid-press cancels.
        th.step(100, cfg.hold_ms, cfg.tap_ms, true, &[e], |_| false, |c| cfg.lookup(&foot, c));
        let s = th.step(150, cfg.hold_ms, cfg.tap_ms, false, &[], |c| c == e, |c| cfg.lookup(&foot, c));
        assert!(s.held.is_empty() && s.fired.is_empty());

        // Switching to [wheel] mid-press cancels cleanly.
        th.step(200, cfg.hold_ms, cfg.tap_ms, true, &[e], |_| false, |c| cfg.lookup(&foot, c));
        let s = th.step(250, cfg.hold_ms, cfg.tap_ms, true, &[e], |c| c == e, |c| cfg.lookup(&wheel, c));
        assert!(s.held.is_empty() && s.fired.is_empty());
        let s = th.step(280, cfg.hold_ms, cfg.tap_ms, true, &[], |c| c == e, |c| cfg.lookup(&foot, c));
        assert!(s.held.is_empty() && s.fired.is_empty());

        // Key already held across a state boundary does not start a stale short press.
        let s1 = th.step(400, cfg.hold_ms, cfg.tap_ms, true, &[e], |c| c == e, |c| cfg.lookup(&foot, c));
        let s2 = th.step(450, cfg.hold_ms, cfg.tap_ms, true, &[], |c| c == e, |c| cfg.lookup(&foot, c));
        assert!(s1.held.is_empty() && s1.fired.is_empty());
        assert!(s2.held.is_empty() && s2.fired.is_empty());

        // Explicit clear() (config reload / state change) drops pending presses cleanly.
        th.step(500, cfg.hold_ms, cfg.tap_ms, true, &[e], |_| false, |c| cfg.lookup(&foot, c));
        th.clear();
        let s3 = th.step(550, cfg.hold_ms, cfg.tap_ms, true, &[], |c| c == e, |c| cfg.lookup(&foot, c));
        assert!(s3.held.is_empty() && s3.fired.is_empty());
    }
}
