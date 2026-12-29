//! The keyboard as Windows has it, for a host that gives the game no keyboard keys (the `os-keys`
//! feature: the ASI). vodka-continued's Native renderer serves the game's input itself and, with its
//! own keyboard mode off, leaves the game's keyboard table empty: the mouse worked and no key did.
//!
//! Keys the host does deliver are left to it. A key is only taken over once Windows has had it down
//! for [`MISSING_MS`] with nothing in the table, longer than a host that delivers keys lags behind.
//! From then on keys count at once, until the host delivers one after all. A key taken over stays so
//! until it is let go, so a late delivery doesn't release it in the middle of a press.

use alloc::vec::Vec;

/// How long a key must be missing from the game's table before the host counts as not giving keys.
pub const MISSING_MS: u64 = 60;
const DOWN: u8 = 0x80;

#[derive(Default)]
pub struct OsKeys {
    /// The host gives the game no keys.
    pub on: bool,
    /// The first key found missing, and since when.
    missing: Option<(u16, u64)>,
    taken: Vec<u16>,
}

/// Not the mouse buttons, the plug-in's spare keys, or Shift / Ctrl / Alt without a side.
fn ours(code: u16) -> bool {
    (8..0xFF).contains(&code) && !matches!(code, 0x10..=0x12) && !crate::config::is_spare(code)
}

impl OsKeys {
    /// One frame: puts the keys the host left out into `table` and returns them, to be pressed for
    /// the game as well (its native bindings don't read the table).
    pub fn merge(&mut self, now: u64, focused: bool, keys: &[u16], table: &mut [u8; 256], down: impl Fn(u16) -> bool) -> Vec<u16> {
        if !focused {
            self.missing = None;
            self.taken.clear();
            return Vec::new();
        }
        let has = |table: &[u8; 256], c: u16| table[usize::from(c)] & DOWN != 0;
        let held: Vec<u16> = keys.iter().copied().filter(|&c| ours(c) && down(c)).collect();
        self.taken.retain(|c| held.contains(c));
        if held.iter().any(|c| has(table, *c) && !self.taken.contains(c)) {
            self.on = false;
            self.missing = None;
        } else if !self.on {
            let still = self.missing.filter(|(c, _)| held.contains(c));
            self.missing = still.or_else(|| held.first().map(|&c| (c, now)));
            self.on = self.missing.is_some_and(|(_, since)| now.saturating_sub(since) >= MISSING_MS);
        }
        if self.on {
            for &c in &held {
                if !has(table, c) && !self.taken.contains(&c) {
                    self.taken.push(c);
                }
            }
        }
        for &c in &self.taken {
            table[usize::from(c)] |= DOWN;
        }
        self.taken.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: u16 = 0x57;
    const SHIFT: u16 = 0xA0;
    const KEYS: [u16; 6] = [0x01, W, 0x44, SHIFT, 0x10, 0x7C];

    fn frame(k: &mut OsKeys, now: u64, focused: bool, host: &[u16], down: &[u16]) -> (Vec<u16>, [u8; 256]) {
        let mut table = [0u8; 256];
        for &c in host {
            table[usize::from(c)] = DOWN;
        }
        let taken = k.merge(now, focused, &KEYS, &mut table, |c| down.contains(&c));
        (taken, table)
    }

    #[test]
    fn a_host_without_keys_is_told_and_then_keys_count_at_once() {
        let mut k = OsKeys::default();
        assert!(frame(&mut k, 0, true, &[], &[W]).0.is_empty());
        assert!(frame(&mut k, MISSING_MS - 1, true, &[], &[W]).0.is_empty());
        let (taken, table) = frame(&mut k, MISSING_MS, true, &[], &[W]);
        assert_eq!((taken, table[usize::from(W)]), (alloc::vec![W], DOWN));
        assert!(frame(&mut k, 200, true, &[], &[]).0.is_empty(), "let go");
        assert_eq!(frame(&mut k, 216, true, &[], &[SHIFT, W]).0, [W, SHIFT], "at once now");
    }

    #[test]
    fn a_host_that_delivers_keys_keeps_them() {
        let mut k = OsKeys::default();
        // Windows has the key a frame or two before the game's table does.
        assert!(frame(&mut k, 0, true, &[], &[W]).0.is_empty());
        assert!(frame(&mut k, 16, true, &[], &[W]).0.is_empty());
        for t in 2..40 {
            assert!(frame(&mut k, t * 16, true, &[W], &[W]).0.is_empty());
        }
        assert!(!k.on);
        // Quick presses of different keys never add up.
        for t in 0..40u64 {
            let key = if t % 2 == 0 { W } else { 0x44 };
            assert!(frame(&mut k, 1000 + t * 16, true, &[], &[key]).0.is_empty());
        }
    }

    #[test]
    fn a_late_delivery_doesnt_let_go_of_a_key_in_the_middle() {
        let mut k = OsKeys { on: true, ..Default::default() };
        assert_eq!(frame(&mut k, 0, true, &[], &[W]).0, [W]);
        assert_eq!(frame(&mut k, 16, true, &[W], &[W]).0, [W], "still ours");
        // Another key, by the host: from now on the host's, but W is held to its end.
        assert_eq!(frame(&mut k, 32, true, &[W, 0x44], &[W, 0x44]).0, [W]);
        assert!(!k.on);
        assert!(frame(&mut k, 48, true, &[0x44], &[0x44]).0.is_empty());
    }

    #[test]
    fn never_unfocused_nor_mouse_spare_or_sideless_keys() {
        let mut k = OsKeys { on: true, ..Default::default() };
        assert_eq!(frame(&mut k, 0, true, &[], &[0x01, 0x10, 0x7C, W]).0, [W]);
        let (taken, table) = frame(&mut k, 16, false, &[], &[W]);
        assert!(taken.is_empty() && table.iter().all(|&b| b == 0));
        assert_eq!(frame(&mut k, 32, true, &[], &[W]).0, [W], "back in front: held again");
    }
}
