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

/// The two height actions' states while `[fly]` is in front, else 0.
static MUTED: [AtomicUsize; 2] = [const { AtomicUsize::new(0) }; 2];

pub fn mute(states: [usize; 2]) {
    for (m, s) in MUTED.iter().zip(states) {
        m.store(s, Relaxed);
    }
}

/// Whether the game's own value of the action with this state counts as let go.
#[inline]
pub fn muted(state: usize) -> bool {
    state != 0 && MUTED.iter().any(|m| m.load(Relaxed) == state)
}

/// Since when the flight actions, and the fly, have been seen without a break.
#[derive(Clone, Copy, Debug, Default)]
pub struct Watch {
    flying: Option<u64>,
    turned: Option<u64>,
}

impl Watch {
    /// One frame on foot: ([fly] in front, the mouse turns it).
    pub fn step(&mut self, now: u64, on_foot: bool, read: impl Fn(usize) -> bool) -> (bool, bool) {
        let since = |was: Option<u64>, is: bool| (on_foot && is).then(|| was.unwrap_or(now));
        self.flying = since(self.flying, flying(&read));
        self.turned = since(self.turned, turned(&read));
        let steady = |at: Option<u64>| at.is_some_and(|t| now.saturating_sub(t) >= STEADY_MS);
        (steady(self.flying), steady(self.turned))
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

    #[test]
    fn told_by_steady_reads() {
        let fly = |id| id == FLIGHT[0];
        let both = |id| id == FLIGHT[0] || id == PERSON[0];
        let mut w = Watch::default();
        assert_eq!(w.step(1000, true, fly), (false, false));
        assert_eq!(w.step(1499, true, fly), (false, false));
        assert_eq!(w.step(1500, true, fly), (true, true));
        // Someone who can jump isn't the fly: the camera stays theirs.
        assert_eq!(w.step(1510, true, both), (true, false));
        assert_eq!(w.step(1520, true, |_| false), (false, false));
        assert_eq!(w.step(1530, true, fly), (false, false), "from the start again");
        assert_eq!(w.step(9000, false, fly), (false, false), "in a helicopter these are its own");
    }

    #[test]
    fn only_the_height_is_muted() {
        mute([0x1000, 0x2000]);
        assert!(muted(0x1000) && muted(0x2000) && !muted(0x3000) && !muted(0));
        mute([0; 2]);
        assert!(!muted(0x1000) && !muted(0));
    }
}
