//! The phone's camera: its zoom steps with the menu's up / down (the arrows), so the wheel does
//! there what it does in a menu, not switch weapons. The phone itself isn't on the screen meanwhile
//! (phone_hud.rs doesn't see it), so it is told by the reads: taking a photo along with the menu's
//! up and down.

/// VIEWFINDER_TAKE_PHOTO, GAME_MENU_UP, GAME_MENU_DOWN.
const READS: [usize; 3] = [VIEWFINDER, 0x1AD, 0x1AE];
const VIEWFINDER: usize = 0x02F;
/// TOGGLE_HOLSTER and OPEN_WHEEL_MENU, both on Tab (a tap draws a weapon), and RELOAD and DETONATE,
/// on T: with `[phone_camera]` in front they are let go.
pub const LET_GO: [usize; 4] = [0x048, 0x04A, 0x059, 0x05B];
/// How long all are read before it counts: as the phone opens or closes, the game reads nearly
/// every action for about half a second.
const STEADY_MS: u64 = 700;
/// How many frames back a read counts.
const FRAMES: u32 = 5;

pub fn watches_action(id: usize) -> bool {
    READS.contains(&id)
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PhoneCamera {
    since: Option<u64>,
}

impl PhoneCamera {
    /// One frame. `play`: the player is in the world, not in a menu.
    pub fn step(&mut self, now: u64, play: bool, read: impl Fn(usize, u32) -> bool) -> bool {
        if !play || !READS.iter().all(|&id| read(id, FRAMES)) {
            self.since = None;
            return false;
        }
        now.saturating_sub(*self.since.get_or_insert(now)) >= STEADY_MS
    }
}

/// The keys a notch presses there: what the wheel has in `[menu]`.
pub fn wheel_keys(cfg: &crate::config::Config, code: u16) -> impl Iterator<Item = u16> {
    let menu = cfg.chain("menu", false);
    let targets = cfg.lookup(&menu, code).map(|t| t.to_vec()).unwrap_or_default();
    targets.into_iter().filter_map(|t| if let crate::config::What::Key(key) = t.what { Some(key) } else { None })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Config, WHEEL_DOWN, WHEEL_UP};

    #[test]
    fn it_is_told_by_the_reads() {
        for (id, want) in READS.iter().zip(["VIEWFINDER_TAKE_PHOTO", "GAME_MENU_UP", "GAME_MENU_DOWN"]) {
            let line = include_str!("../../../data/actions.tsv").lines().find(|l| l.starts_with(&alloc::format!("{id:#05x}\t"))).unwrap();
            assert!(line.trim_end().ends_with(&alloc::format!("\tINPUT_{want}")), "{line}");
        }
        let mut c = PhoneCamera::default();
        // The phone opens: everything read for half a second, then its menu.
        assert!((0..500).step_by(16).all(|t| !c.step(t, true, |_, _| true)));
        assert!((500..2000).step_by(16).all(|t| !c.step(t, true, |id, _| id != VIEWFINDER)));
        assert!(!c.step(2000, true, |_, _| true) && !c.step(2690, true, |_, _| true) && c.step(2700, true, |_, _| true));
        assert!(!c.step(2710, true, |_, _| false), "closed");
        assert!(!c.step(3000, true, |_, _| true) && !c.step(4000, false, |_, _| true), "a menu");
    }

    #[test]
    fn the_light_has_a_key_of_its_own() {
        let name = |id: usize| include_str!("../../../data/actions.tsv").lines().find(|l| l.starts_with(&alloc::format!("{id:#05x}\t"))).unwrap().trim_end().rsplit("INPUT_").next().unwrap();
        assert_eq!(LET_GO.map(name), ["TOGGLE_HOLSTER", "OPEN_WHEEL_MENU", "RELOAD", "DETONATE"]);
        for text in [include_str!("../../../config/truekeys.ini"), include_str!("../../../config/presets/mbeltrao01.ini")] {
            let (cfg, notes) = Config::parse(text);
            assert!(notes.is_empty(), "{notes:?}");
            assert!(cfg.keybind.iter().any(|(a, k)| a == "GAME_MENU_TAB_LEFT" && *k == 0x7C));
            let chain = cfg.with_layer(cfg.chain("foot", false), "phone_camera");
            let keys = |code| cfg.lookup(&chain, code).unwrap_or_default().iter().filter_map(|t| if let crate::config::What::Key(k) = t.what { Some(k) } else { None }).collect::<alloc::vec::Vec<_>>();
            assert_eq!((keys(0x54), keys(0x09)), (alloc::vec![0x7C], alloc::vec![]), "T, not Tab");
            // What T does natively on foot is let go meanwhile.
            for (a, _) in cfg.keybind.iter().filter(|(_, k)| *k == 0x54) {
                assert!(LET_GO.map(name).contains(&a.as_str()) || matches!(a.as_str(), "TAG_TARGET" | "MELEE_GRAPPLE_RELEASE" | "VEH_RELOAD"), "{a}");
            }
        }
    }

    #[test]
    fn the_wheel_follows_the_menu_section() {
        let (cfg, _) = Config::parse(include_str!("../../../config/truekeys.ini"));
        let keys = |cfg: &Config, code| wheel_keys(cfg, code).collect::<alloc::vec::Vec<_>>();
        assert_eq!((keys(&cfg, WHEEL_UP), keys(&cfg, WHEEL_DOWN)), (alloc::vec![0x26], alloc::vec![0x28]));
        let (other, _) = Config::parse("[menu]\nWheelUp = key:I\nWheelDown =\n");
        assert_eq!((keys(&other, WHEEL_UP), keys(&other, WHEEL_DOWN)), (alloc::vec![0x49], alloc::vec![]));
    }
}
