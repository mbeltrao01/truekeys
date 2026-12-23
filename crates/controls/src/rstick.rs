//! The mouse as the game's right stick, where no camera takes it.
//!
//! With `[mouse] camera = native` the mouse goes straight into the cameras' look input (camera.rs)
//! and nothing else that listens to the right stick moves: a shop's preview, an object held up to
//! look at, a scripted camera, a minigame's second stick. Those read actions of their own, so
//! those actions get the mouse here:
//!
//! - [`Feed::Beside`]: the camera turns with the mouse and the actions only screens and minigames
//!   read get it too, as on a controller, where one stick is all of them. Nothing reads them
//!   otherwise.
//! - [`Feed::Whole`]: the look actions too. For when the cameras' look update has stopped (a
//!   camera of a script's own has the picture), in a shop's menu, and while `right_stick_key` has
//!   it switched on: the pressure washer still runs the ordinary look update, and nothing the game
//!   shows tells it apart (issue 97). Studying a character (aim + C) runs it too, but there the
//!   game reads an action it reads nowhere else in play ([`Study`]).
//!
//! The mouse goes through the arcade crosshair's position shape ([`crate::arcade::Aim`]): as far
//! as the mouse went, past the stick's dead zone, and a stop is a stop.

use alloc::vec::Vec;

use crate::arcade::{Aim, Shape};

/// Full axes, (right +, down +): SCRIPT, SPORTS, GAME_MENU, FRONTEND right axis,
/// MINIGAME_ROTATE_RIGHT_STICK, MINIGAME_TOPDOWN_AIM.
const AXES: [(usize, usize); 6] = [(0x2BB, 0x2BC), (0x284, 0x285), (0x1C1, 0x1C2), (0x188, 0x189), (0x32E, 0x32F), (0x335, 0x334)];
/// GAME_MENU_RIGHT_STICK_*: (left, right, up, down), 0..1 each.
const HALVES: [[usize; 4]; 1] = [[0x1BD, 0x1BE, 0x1BB, 0x1BC]];
/// DOCUMENT_SCROLL (down +).
const DOCUMENT_SCROLL: usize = 0x1CF;
/// LOOK, CINEMATIC_CAM, VEH_GUN.
const LOOK_AXES: [(usize, usize); 3] = [(0x006, 0x007), (0x091, 0x08E), (0x0A0, 0x0A1)];
const LOOK_HALVES: [usize; 4] = [0x00A, 0x00B, 0x008, 0x009];
/// CINEMATIC_CAM_UP_ONLY / _DOWN_ONLY.
const CINEMATIC_HALVES: (usize, usize) = (0x08F, 0x090);

/// The look update hasn't run for this long: no camera is taking the mouse.
pub const IDLE_US: u64 = 300_000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Feed {
    #[default]
    None,
    Beside,
    Whole,
}

/// What the step knows when it asks who gets the mouse.
#[derive(Clone, Copy, Debug, Default)]
pub struct Situation {
    /// `[mouse] right_stick`.
    pub on: bool,
    /// Switched on with `right_stick_key`, or a character is being studied ([`Study`]).
    pub manual: bool,
    /// In play, and nothing else has the mouse (the weapon wheel, a minigame with a module of its
    /// own, the phone, the pressure meter...).
    pub free: bool,
    /// The cameras' look update has stopped.
    pub idle: bool,
    /// A shop's menu is open (the camera is kept still there).
    pub shop: bool,
    /// `camera = look`: the look actions have the mouse already.
    pub looks: bool,
}

pub fn feed(s: Situation) -> Feed {
    if !s.free || !(s.on || s.manual) {
        Feed::None
    } else if s.manual || s.shop || (s.idle && !s.looks) {
        Feed::Whole
    } else {
        Feed::Beside
    }
}

/// ITEM_INSPECT_ZOOM: on foot the game reads it from the moment a character is studied until the
/// aim is let go, and not while only aiming.
const STUDYING: usize = 0x073;
/// Read this long before it counts (opening a menu reads every action for a frame), and how long
/// after the last read it is over.
const STUDY_STEADY_MS: u64 = 150;
const STUDY_OVER_MS: u64 = 100;

pub fn watches_action(id: usize) -> bool {
    id == STUDYING
}

/// A character is being studied. The view then only turns while the look actions are pushed: the
/// mouse pushes them ([`study_push`]), and with `camera = native` how far it turns is the mouse's own
/// movement (camera.rs NATIVE_ALONE).
#[derive(Clone, Copy, Debug, Default)]
pub struct Study {
    since: Option<u64>,
    seen: u64,
}

impl Study {
    /// One frame. `foot`: in play, on foot.
    pub fn step(&mut self, now: u64, foot: bool, read: impl Fn(usize) -> bool) -> bool {
        if !foot {
            self.since = None;
        } else if read(STUDYING) {
            self.seen = now;
            self.since.get_or_insert(now);
        } else if now.saturating_sub(self.seen) >= STUDY_OVER_MS {
            self.since = None;
        }
        self.since.is_some_and(|t| self.seen.saturating_sub(t) >= STUDY_STEADY_MS)
    }
}

/// The right stick's sensitivity while a character is studied and the mouse turns the view itself:
/// the push only has to be there, whatever `right_stick_sensitivity`.
pub const STUDY_SENSITIVITY: f32 = 3.0;
/// The least push there: a slow hand turns the view too.
const STUDY_PUSH: f32 = 0.5;

/// Raises a slight push of the look actions to [`STUDY_PUSH`], its direction kept.
pub fn study_push(values: &mut [(usize, f32)]) {
    let look = |id: usize| LOOK_AXES[0].0 == id || LOOK_AXES[0].1 == id;
    let most = values.iter().filter(|(id, _)| look(*id)).fold(0.0f32, |m, (_, v)| m.max(v.abs()));
    if most > 0.0 && most < STUDY_PUSH {
        for (_, v) in values {
            *v *= STUDY_PUSH / most;
        }
    }
}

const DEADZONE: f32 = 0.12;
const SMOOTHING_MS: u64 = 35;

#[derive(Clone, Copy, Default)]
pub struct RightStick(Aim);

impl RightStick {
    /// One frame: the mouse's counts (right +, down +), the sensitivity, `vertical_sensitivity`,
    /// the frame's length, `invert_y` (the look actions only). The actions' values, none of them 0.
    pub fn step(&mut self, feed: Feed, counts: (i32, i32), sensitivity: f32, vertical: f32, dt_ms: u64, invert_y: bool) -> Vec<(usize, f32)> {
        if feed == Feed::None {
            self.0 = Aim::default();
            return Vec::new();
        }
        let (x, y) = self.0.step_with(counts, sensitivity, vertical, dt_ms, Shape::Position { deadzone: DEADZONE, smoothing_ms: SMOOTHING_MS });
        let mut out = Vec::new();
        let halves = |[left, right, up, down]: [usize; 4], y: f32| [(left, (-x).max(0.0)), (right, x.max(0.0)), (up, (-y).max(0.0)), (down, y.max(0.0))];
        for (h, v) in AXES {
            out.extend([(h, x), (v, y)]);
        }
        for ids in HALVES {
            out.extend(halves(ids, y));
        }
        out.push((DOCUMENT_SCROLL, y));
        if feed == Feed::Whole {
            let y = if invert_y { -y } else { y };
            for (h, v) in LOOK_AXES {
                out.extend([(h, x), (v, y)]);
            }
            out.extend(halves(LOOK_HALVES, y));
            out.extend([(CINEMATIC_HALVES.0, (-y).max(0.0)), (CINEMATIC_HALVES.1, y.max(0.0))]);
        }
        out.retain(|&(_, v)| v != 0.0);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(id: usize) -> &'static str {
        let names = include_str!("../../../data/actions.tsv");
        names.lines().find(|l| l.starts_with(&alloc::format!("{id:#05x}\t"))).unwrap().trim_end().rsplit("\tINPUT_").next().unwrap()
    }

    #[test]
    fn the_ids_are_the_right_sticks() {
        for ((h, v), want) in AXES.iter().zip(["SCRIPT_RIGHT_AXIS", "SPORTS_RIGHT_AXIS", "GAME_MENU_RIGHT_AXIS", "FRONTEND_RIGHT_AXIS", "MINIGAME_ROTATE_RIGHT_STICK"]) {
            assert_eq!((name(*h), name(*v)), (&*alloc::format!("{want}_X"), &*alloc::format!("{want}_Y")));
        }
        assert_eq!((name(AXES[5].0), name(AXES[5].1)), ("MINIGAME_TOPDOWN_AIM_LR", "MINIGAME_TOPDOWN_AIM_UD"));
        for ((h, v), want) in LOOK_AXES.iter().zip(["LOOK", "CINEMATIC_CAM", "VEH_GUN"]) {
            assert_eq!((name(*h), name(*v)), (&*alloc::format!("{want}_LR"), &*alloc::format!("{want}_UD")));
        }
        assert_eq!(HALVES[0].map(name), ["LEFT", "RIGHT", "UP", "DOWN"].map(|d| alloc::format!("GAME_MENU_RIGHT_STICK_{d}")));
        assert_eq!(LOOK_HALVES.map(name), ["LEFT", "RIGHT", "UP", "DOWN"].map(|d| alloc::format!("LOOK_{d}_ONLY")));
        assert_eq!((name(CINEMATIC_HALVES.0), name(CINEMATIC_HALVES.1)), ("CINEMATIC_CAM_UP_ONLY", "CINEMATIC_CAM_DOWN_ONLY"));
        assert_eq!(name(DOCUMENT_SCROLL), "DOCUMENT_SCROLL");
    }

    #[test]
    fn who_gets_the_mouse() {
        let play = Situation { on: true, free: true, ..Default::default() };
        // The camera has it: the look actions stay out, or the view would turn twice.
        assert_eq!(feed(play), Feed::Beside);
        assert_eq!(feed(Situation { idle: true, ..play }), Feed::Whole);
        assert_eq!(feed(Situation { idle: true, looks: true, ..play }), Feed::Beside);
        assert_eq!(feed(Situation { shop: true, ..play }), Feed::Whole);
        assert_eq!(feed(Situation { manual: true, ..play }), Feed::Whole);
        // Something else has the mouse, or the option is off (the key still works then).
        assert_eq!(feed(Situation { free: false, manual: true, idle: true, ..play }), Feed::None);
        assert_eq!(feed(Situation { on: false, idle: true, shop: true, ..play }), Feed::None);
        assert_eq!(feed(Situation { on: false, manual: true, ..play }), Feed::Whole);
    }

    #[test]
    fn studying_a_character_is_told_by_the_reads() {
        assert_eq!(name(STUDYING), "ITEM_INSPECT_ZOOM");
        let (yes, no) = (|id| id == STUDYING, |_: usize| false);
        let mut s = Study::default();
        assert!(!s.step(1000, true, no), "aiming only");
        // Every action read for a moment: not that.
        assert!(!s.step(1010, true, yes) && !s.step(1090, true, yes) && !s.step(1200, true, no) && !s.step(1400, true, yes));
        assert!(!s.step(1500, true, yes) && s.step(1400 + STUDY_STEADY_MS, true, yes));
        assert!(s.step(1600, true, no), "a frame without a read");
        assert!(!s.step(1550 + STUDY_OVER_MS, true, no), "let go");
        assert!(!s.step(2000, true, yes) && s.step(2200, true, yes) && !s.step(2210, false, yes), "a menu");
        assert!(!s.step(2220, true, yes), "starts over");
    }

    fn settled(feed: Feed, d: (i32, i32), invert: bool) -> Vec<(usize, f32)> {
        let mut s = RightStick::default();
        (0..30).map(|_| s.step(feed, d, 1.0, 1.0, 16, invert)).last().unwrap()
    }

    #[test]
    fn directions_and_what_is_fed() {
        let get = |v: &[(usize, f32)], id: usize| v.iter().find(|&&(i, _)| i == id).map(|&(_, v)| v);
        let right = settled(Feed::Beside, (40, 0), false);
        assert_eq!((get(&right, 0x2BB), get(&right, 0x1BE), get(&right, 0x1BD), get(&right, 0x2BC)), (Some(1.0), Some(1.0), None, None));
        assert_eq!(get(&right, 0x006), None, "the camera turns by itself");
        let up = settled(Feed::Whole, (0, -40), false);
        assert_eq!((get(&up, 0x007), get(&up, 0x008), get(&up, 0x009), get(&up, 0x189)), (Some(-1.0), Some(1.0), None, Some(-1.0)));
        // invert_y: the view, not a menu's scrolling.
        let inv = settled(Feed::Whole, (0, -40), true);
        assert_eq!((get(&inv, 0x007), get(&inv, 0x189)), (Some(1.0), Some(-1.0)));
        assert!(settled(Feed::None, (40, 40), false).is_empty() && settled(Feed::Whole, (0, 0), false).is_empty());
    }

    #[test]
    fn a_slow_hand_still_pushes_while_studying() {
        let look = |v: &[(usize, f32)]| [0x006, 0x007].map(|id| v.iter().find(|(i, _)| *i == id).map_or(0.0, |(_, v)| *v));
        let mut v = alloc::vec![(0x006, -0.2), (0x007, 0.1), (0x189, 0.1)];
        study_push(&mut v);
        let [x, y] = look(&v);
        assert!((x + STUDY_PUSH).abs() < 1e-5 && (y - STUDY_PUSH / 2.0).abs() < 1e-5);
        let mut v = alloc::vec![(0x006, 0.9), (0x007, -0.1)];
        study_push(&mut v);
        assert_eq!(look(&v), [0.9, -0.1], "a full push stays");
        study_push(&mut []);
    }

    #[test]
    fn switching_off_leaves_nothing_owed() {
        let mut s = RightStick::default();
        let _ = s.step(Feed::Whole, (500, 0), 1.0, 1.0, 16, false);
        let _ = s.step(Feed::None, (0, 0), 1.0, 1.0, 16, false);
        assert!(s.step(Feed::Whole, (0, 0), 1.0, 1.0, 16, false).is_empty());
    }
}
