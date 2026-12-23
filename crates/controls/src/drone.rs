//! The scripted drone in "Close Surveillance" counts as a helicopter (vehicle kind 5), but it turns
//! on the right stick (`LOOK_LR`, "Rotate" in its prompts) and its camera is fixed to it, so the
//! sideways mouse, which only turns the camera, did nothing there. In the drone the mouse is that
//! stick (shaped as in `plane.rs`) and the `[drone]` section has the keys, as the fly's: the drone reads
//! the pitch, the roll and the throttle, not the yaw A / D have in a helicopter. A real helicopter reads its own yaw actions
//! (A / D) as well, and there the mouse stays the camera's.

/// The right stick sideways: vehicle yaw in a helicopter, the drone's "Rotate".
pub const LOOK_LR: usize = 0x06;
/// The right stick up/down, the camera's pitch as a stick in a helicopter.
pub const LOOK_UD: usize = 0x07;

/// VEH_FLY_YAW_LEFT / _RIGHT: a real helicopter's yaw.
const FLY_YAW: [usize; 2] = [0xB6, 0xB7];
/// How long the reads are watched before the vehicle counts as the drone (the yaw's first read may
/// come after LOOK_LR's).
pub const WATCH_MS: u64 = 500;

pub fn watches_action(id: usize) -> bool {
    id == LOOK_LR || id == LOOK_UD || FLY_YAW.contains(&id)
}

/// The drone, by what the game has read lately: `LOOK_LR`, and no helicopter yaw.
pub fn yawing(read: impl Fn(usize) -> bool) -> bool {
    read(LOOK_LR) && !FLY_YAW.iter().any(|&id| read(id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turning_by_its_reads() {
        // The drone reads LOOK_LR (right stick) plus the fly axes; a helicopter its yaw too.
        assert!(yawing(|id| id == LOOK_LR));
        assert!(!yawing(|id| id == LOOK_LR || id == 0xB6));
        assert!(!yawing(|_| false) && !yawing(|_| true));
        let names = include_str!("../../../data/actions.tsv");
        for (id, name) in [(LOOK_LR, "LOOK_LR"), (LOOK_UD, "LOOK_UD"), (FLY_YAW[0], "VEH_FLY_YAW_LEFT"), (FLY_YAW[1], "VEH_FLY_YAW_RIGHT")] {
            let line = names.lines().find(|l| l.starts_with(&alloc::format!("{id:#05x}\t"))).unwrap();
            assert!(line.trim_end().ends_with(&alloc::format!("\tINPUT_{name}")), "{line}");
        }
    }
}
