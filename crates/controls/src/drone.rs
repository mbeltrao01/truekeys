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

/// What [drone]'s down key does natively (Ctrl: also the pad B's "exit"), by name: let go while the
/// drone is flown, so that flying down doesn't leave it. The section has the exit on a key of its own.
pub fn on_the_down_key(cfg: &crate::config::Config) -> alloc::vec::Vec<&str> {
    use crate::config::What;
    let Some(section) = cfg.sections.iter().find(|s| s.name == "drone") else { return Default::default() };
    let down = section.binds.iter().find(|(_, t)| t.iter().any(|t| matches!(&t.what, What::Action(n, ..) if n == "VEH_FLY_THROTTLE_DOWN")));
    let Some(&(key, _)) = down else { return Default::default() };
    cfg.keybind.iter().filter(|(_, k)| *k == key).map(|(n, _)| n.as_str()).collect()
}

/// The drone, by what the game has read lately: `LOOK_LR`, and no helicopter yaw.
pub fn yawing(read: impl Fn(usize) -> bool) -> bool {
    read(LOOK_LR) && !FLY_YAW.iter().any(|&id| read(id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_down_key_does_not_leave_the_drone() {
        use crate::config::{key_code, Config, What};
        let ini = include_str!("../../../config/truekeys.ini");
        let (c, _) = Config::parse(ini);
        let native = on_the_down_key(&c);
        let sends = |c: &Config, key: &str| -> alloc::vec::Vec<alloc::string::String> {
            let chain = c.with_layer(c.chain("heli", false), "drone");
            c.lookup(&chain, key_code(key).unwrap()).unwrap().iter().filter_map(|t| if let What::Action(n, ..) = &t.what { Some(n.clone()) } else { None }).collect()
        };
        for exit in ["CONTEXT_B", "SCRIPT_RRIGHT"] {
            assert!(native.contains(&exit), "{exit}");
            assert!(sends(&c, "F").iter().any(|n| n == exit) && !sends(&c, "LCtrl").iter().any(|n| n == exit), "{exit}");
        }
        assert!(native.len() + 2 <= 64, "fly.rs's table holds them");
        // Down on another key: what that one does is let go instead.
        let moved = ini.replace("LCtrl = VEH_FLY_THROTTLE_DOWN", "X = VEH_FLY_THROTTLE_DOWN");
        let (c, _) = Config::parse(&moved);
        assert!(on_the_down_key(&c).contains(&"VEH_DUCK") && !on_the_down_key(&c).contains(&"CONTEXT_B"));
    }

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
