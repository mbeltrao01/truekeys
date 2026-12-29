//! "Advanced Skunk Apeonomics" turns the player into a fly while the game still counts them as on
//! foot (issues 137, 172, 178). On a pad the triggers are its height, the left stick goes forward /
//! back / sideways and the right stick turns it. Here the mouse is the right stick (the direction)
//! and the keys are the rest: the `[fly]` section, in front of `[foot]` while the game reads the
//! flight actions on foot.
//!
//! Two things go beyond a section of keys:
//! - W and S press the aircraft throttle natively (`VEH_FLY_THROTTLE_*`), which is the fly's height.
//!   With `[fly]` in front they are speed, so the native presses of those two are let go for the
//!   game ([`muted`]) and only what `[fly]` sends counts.
//! - `camera = native` doesn't turn the fly; the look actions do, as `camera = look` sends them
//!   (found by players in those issues). That is only done when the game also stopped reading what a
//!   person on foot does ([`turned`]): if it read the flight actions in ordinary play too, the camera
//!   there would change. If it isn't told, `right_stick_key` does it by hand.

use core::sync::atomic::{AtomicUsize, Ordering::Relaxed};

/// VEH_FLY_PITCH_UD, VEH_FLY_ROLL_LR, VEH_FLY_PITCH_DOWN_ONLY, VEH_FLY_THROTTLE_UP.
const FLIGHT: [usize; 4] = [0x0E0, 0x0DA, 0x0E2, 0x0B2];
/// VEH_FLY_THROTTLE_UP / _DOWN.
pub const HEIGHT: [usize; 2] = [0x0B2, 0x0B3];
/// JUMP, ENTER, DUCK: a person on foot.
const PERSON: [usize; 3] = [0x031, 0x032, 0x047];
/// How long the flight actions must have been read without a break.
pub const STEADY_MS: u64 = 500;

pub fn watches_action(id: usize) -> bool {
    FLIGHT.contains(&id) || HEIGHT.contains(&id) || PERSON.contains(&id)
}

/// The game reads the flight actions now.
pub fn flying(read: impl Fn(usize) -> bool) -> bool {
    FLIGHT.iter().any(|&id| read(id))
}

/// ... and none of what a person on foot does: the player is the fly.
pub fn turned(read: impl Fn(usize) -> bool) -> bool {
    flying(&read) && !PERSON.iter().any(|&id| read(id))
}

/// The states of the actions let go: the two height ones while `[fly]` is in front, and for a drone
/// (drone.rs) what else its down key does.
static MUTED: [AtomicUsize; 64] = [const { AtomicUsize::new(0) }; 64];
static MUTED_LEN: AtomicUsize = AtomicUsize::new(0);

pub fn mute(states: &[usize]) {
    let n = states.len().min(MUTED.len());
    for (m, &s) in MUTED.iter().zip(states) {
        m.store(s, Relaxed);
    }
    MUTED_LEN.store(n, Relaxed);
}

/// Whether the game's own value of the action with this state counts as let go.
#[inline]
pub fn muted(state: usize) -> bool {
    state != 0 && MUTED[..MUTED_LEN.load(Relaxed).min(MUTED.len())].iter().any(|m| m.load(Relaxed) == state)
}

/// Since when the flight actions, and the fly, have been seen without a break.
///
/// Coming out of a menu the game reads every action for a moment (seen in a player's log: 0.8 s,
/// the pool table's too), so nothing counts for [`SETTLE_MS`] after that, unless the player was the
/// fly just before the menu.
#[derive(Clone, Copy, Debug, Default)]
pub struct Watch {
    foot: Option<u64>,
    flying: Option<u64>,
    turned: Option<u64>,
    /// [fly] has been in front for `SETTLE_MS`: a menu in between doesn't start over.
    known: bool,
}

/// How long after getting on foot (from a menu, a vehicle) the reads don't count.
pub const SETTLE_MS: u64 = 2000;

impl Watch {
    /// One frame: ([fly] in front, the mouse turns it). `other` says the reads of another activity,
    /// which the fly can't be in, are there too.
    pub fn step(&mut self, now: u64, on_foot: bool, other: bool, read: impl Fn(usize) -> bool) -> (bool, bool) {
        let since = |was: Option<u64>, is: bool| is.then(|| was.unwrap_or(now));
        self.foot = since(self.foot, on_foot);
        let settled = self.foot.is_some_and(|t| now.saturating_sub(t) >= SETTLE_MS);
        let counts = on_foot && !other && (settled || self.known);
        self.flying = since(self.flying, counts && flying(&read));
        self.turned = since(self.turned, counts && turned(&read));
        let for_ms = |at: Option<u64>, ms| at.is_some_and(|t| now.saturating_sub(t) >= ms);
        if for_ms(self.flying, SETTLE_MS) {
            self.known = true;
        } else if settled && self.flying.is_none() {
            self.known = false;
        }
        (for_ms(self.flying, STEADY_MS), for_ms(self.turned, STEADY_MS))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ids_are_the_actions() {
        let names = include_str!("../../../data/actions.tsv");
        let want = ["VEH_FLY_PITCH_UD", "VEH_FLY_ROLL_LR", "VEH_FLY_PITCH_DOWN_ONLY", "VEH_FLY_THROTTLE_UP", "VEH_FLY_THROTTLE_UP", "VEH_FLY_THROTTLE_DOWN", "JUMP", "ENTER", "DUCK"];
        for (id, name) in FLIGHT.iter().chain(&HEIGHT).chain(&PERSON).zip(want) {
            let line = names.lines().find(|l| l.starts_with(&alloc::format!("{id:#05x}\t"))).unwrap();
            assert!(line.trim_end().ends_with(&alloc::format!("\tINPUT_{name}")), "{line}");
        }
    }

    const FLY: fn(usize) -> bool = |id| id == FLIGHT[0];

    /// Frames of 10 ms from `from` to `to`: what the last one says.
    fn run(w: &mut Watch, from: u64, to: u64, foot: bool, other: bool, read: fn(usize) -> bool) -> (bool, bool) {
        (from..=to).step_by(10).map(|now| w.step(now, foot, other, read)).last().unwrap()
    }

    #[test]
    fn told_by_steady_reads() {
        let both = |id| id == FLIGHT[0] || id == PERSON[0];
        let mut w = Watch::default();
        run(&mut w, 0, 5000, true, false, |_| false);
        assert_eq!(run(&mut w, 5010, 5500, true, false, FLY), (false, false));
        assert_eq!(w.step(5510, true, false, FLY), (true, true));
        // Someone who can jump isn't the fly: the camera stays theirs.
        assert_eq!(w.step(5520, true, false, both), (true, false));
        assert_eq!(w.step(5530, true, false, |_| false), (false, false));
        assert_eq!(w.step(5540, true, false, FLY), (false, false), "from the start again");
        assert_eq!(w.step(9000, false, false, FLY), (false, false), "in a helicopter these are its own");
    }

    #[test]
    fn a_menu_closing_isnt_the_fly() {
        // The log: on foot at 41087, every action read until 41894.
        let mut w = Watch::default();
        run(&mut w, 40000, 41080, false, false, |_| true);
        for now in (41087..41894).step_by(10) {
            assert_eq!(w.step(now, true, false, |_| true), (false, false), "{now}");
        }
        assert_eq!(run(&mut w, 41900, 50000, true, false, |_| false), (false, false));
        // The pool table's reads at the same time say so at any moment.
        assert_eq!(run(&mut w, 50010, 53000, true, true, |_| true), (false, false));
    }

    #[test]
    fn a_menu_during_the_flight() {
        let mut w = Watch::default();
        assert_eq!(run(&mut w, 0, 6000, true, false, FLY), (true, true));
        assert_eq!(run(&mut w, 6010, 9000, false, false, |_| false), (false, false));
        assert_eq!(run(&mut w, 9010, 9510, true, false, FLY), (true, true), "back at once");
        // Not the fly any more: the next menu starts over.
        run(&mut w, 9520, 12000, true, false, |_| false);
        run(&mut w, 12010, 12500, false, false, |_| false);
        assert_eq!(run(&mut w, 12510, 13500, true, false, FLY), (false, false));
    }

    #[test]
    fn only_the_height_is_muted() {
        mute(&[0x1000, 0x2000]);
        assert!(muted(0x1000) && muted(0x2000) && !muted(0x3000) && !muted(0));
        mute(&[]);
        assert!(!muted(0x1000) && !muted(0));
    }
}
