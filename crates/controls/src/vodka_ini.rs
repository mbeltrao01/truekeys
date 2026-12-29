//! The installer and plug-in must understand each other's VODKA restore comments.
//! Keep everything outside our own line byte-for-byte, including BOM and line endings.

extern crate alloc;
use self::alloc::string::String;
use self::alloc::vec::Vec;

pub const MAX_BINDINGS: usize = 1 << 20;

/// A launcher may create an empty custom profile or use keys from another VODKA
/// version. Reject obvious mismatches without keeping a second list of supported keys.
pub fn flat_profile(text: &str) -> bool {
    text.trim_start_matches('\u{feff}').lines().all(|line| {
        let code = line.split('#').next().unwrap_or("").trim();
        code.is_empty() || code.split_once('=').is_some_and(|(name, value)| {
            let key = name.trim();
            !key.is_empty() && !key.starts_with('[') && (!key.eq_ignore_ascii_case("Enabled") || flag(value).is_some())
        })
    })
}

pub(super) const MARKER: &str = "Enabled = 0  # truekeys; before: ";
pub(super) const UNSET: &str = "not set";
const EMPTY: &str = "empty file";

/// VODKA's on / off words (its parse_flag).
pub fn flag(value: &str) -> Option<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "1" | "on" | "true" | "yes" => Some(true),
        "0" | "off" | "false" | "no" => Some(false),
        _ => None,
    }
}

fn enabled(line: &str) -> Option<&str> {
    let (key, value) = line.split('#').next()?.split_once('=')?;
    key.trim().eq_ignore_ascii_case("Enabled").then_some(value.trim())
}

/// The last Enabled wins. Return its byte offset and value, excluding any comment.
fn last_enabled(text: &str) -> Option<(usize, &str)> {
    let mut offset = text.len();
    for line in text.trim_start_matches('\u{feff}').split_inclusive('\n').rev() {
        offset -= line.len();
        if let Some(v) = enabled(line) {
            return Some((offset, v));
        }
    }
    None
}

/// VODKA's settings that act on the keys and the mouse apart from `Enabled`: players had dead clicks
/// and a dead E until these were off too (#193, #199, #246). Only a line that is there and on is
/// changed: an older VODKA may not know the name, and stops on a line it can't read.
const EXTRAS: [&str; 4] = ["NativeActions", "KeyboardDriving", "WheelWeaponSwitch", "AutoPadLayout"];
const NOTE: &str = " = 0  # truekeys; before: ";

fn setting<'a>(line: &'a str, name: &str) -> Option<&'a str> {
    let (key, value) = line.split('#').next()?.split_once('=')?;
    key.trim().eq_ignore_ascii_case(name).then_some(value.trim())
}

/// The last line of each extra setting that is on (the last wins): byte offset and name.
fn extras_on(text: &str) -> Vec<(usize, &'static str)> {
    let body = text.trim_start_matches('\u{feff}');
    EXTRAS.iter().filter_map(|&name| {
        let mut offset = text.len();
        body.split_inclusive('\n').rev().find_map(|line| {
            offset -= line.len();
            setting(line, name).map(|v| (offset, v))
        }).filter(|(_, v)| flag(v) == Some(true)).map(|(at, _)| (at, name))
    }).collect()
}

fn enabled_on(text: &str) -> bool {
    last_enabled(text).is_none_or(|(_, value)| flag(value) != Some(false))
}

/// Whether VODKA's own keyboard mode, or a setting that goes with it, is on.
pub fn mode_on(text: &str) -> bool {
    enabled_on(text) || !extras_on(text).is_empty()
}

/// An empty file can take priority over a launcher fallback. Mark it so restoring
/// the only line leaves an empty file instead of removing it.
pub fn switch_off_file(text: Option<&str>) -> Option<String> {
    match text {
        Some("") => Some(alloc::format!("{MARKER}{EMPTY}\n")),
        other => switch_off(other.unwrap_or("")),
    }
}

pub fn switch_off(text: &str) -> Option<String> {
    if !mode_on(text) {
        return None;
    }
    let mut out = String::from(text);
    // From the end, so that the offsets before stay right.
    let mut extras = extras_on(text);
    extras.sort_unstable_by(|a, b| b.cmp(a));
    for (offset, name) in extras {
        out.insert_str(offset, &alloc::format!("{name}{NOTE}"));
    }
    if !enabled_on(text) {
        return Some(out);
    }
    // Lines put in above only move what follows them: look `Enabled` up again.
    if let Some((offset, _)) = last_enabled(&out) {
        out.insert_str(offset, MARKER);
    } else {
        let bom = text.len() - text.trim_start_matches('\u{feff}').len();
        let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
        out.insert_str(bom, &alloc::format!("{MARKER}{UNSET}{eol}"));
    }
    Some(out)
}

pub fn switch_back(text: &str) -> Option<String> {
    if !text.contains(NOTE) {
        return None;
    }
    let body = text.trim_start_matches('\u{feff}');
    let mut out = String::from(&text[..text.len() - body.len()]);
    let mut changed = false;
    for line in body.split_inclusive('\n') {
        if let Some((name, before)) = EXTRAS.iter().find_map(|n| Some((*n, line.strip_prefix(n)?.strip_prefix(NOTE)?))) {
            if setting(before, name).and_then(flag).is_some() {
                out.push_str(before);
                changed = true;
                continue;
            }
        }
        match line.strip_prefix(MARKER) {
            Some(s) if matches!(s.trim(), UNSET | EMPTY) => {}
            Some(s) if enabled(s).and_then(flag).is_some() => out.push_str(s),
            // Americas Launcher saves just the prior flag, not the assignment.
            Some(s) if flag(s).is_some() => {
                out.push_str("Enabled = ");
                out.push_str(s);
            }
            _ => {
                out.push_str(line);
                continue;
            }
        }
        changed = true;
    }
    changed.then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn round(text: &str) {
        let off = switch_off(text).unwrap();
        assert_eq!(switch_off(&off), None);
        assert_eq!(switch_back(&off).as_deref(), Some(text));
    }
    #[test]
    fn restore_launcher_values_and_ignore_other_comments() {
        for v in ["1", "0", "yes", "OFF", "true", "no"] {
            let marked = format!("\u{FEFF}Enabled = 0  # truekeys; before: {v}\r\nMoveUp = W\r\n");
            assert_eq!(switch_back(&marked), Some(format!("\u{FEFF}Enabled = {v}\r\nMoveUp = W\r\n")));
        }
        let empty = "Enabled = 0  # truekeys; before: empty file\r\n";
        assert_eq!(switch_back(empty).as_deref(), Some(""));
        let marked = "Enabled = 0  # truekeys; before: not set\r\nMoveUp = Z";
        assert_eq!(switch_back(marked).as_deref(), Some("MoveUp = Z"));
        for untouched in [
            "MoveUp = W  # truekeys; before: not set\n",
            "# formerly Enabled = 0  # truekeys; before: 1\n",
            "Enabled = 1  # truekeys; before: 0\n",
            "Enabled = 0  # truekeys; before: Broken = note\n",
            "Enabled = 0  # truekeys; before: Enabled = bad\n",
            "Enabled = 0  # truekeys; before: Enabled =   # no value\n",
        ] {
            assert_eq!(switch_back(untouched), None, "{untouched:?}");
        }
    }

    #[test]
    fn empty_and_missing_profiles_have_distinct_restore_markers() {
        let empty = switch_off_file(Some("")).unwrap();
        let created = switch_off_file(None).unwrap();
        assert_eq!(empty, "Enabled = 0  # truekeys; before: empty file\n");
        assert_eq!(created, "Enabled = 0  # truekeys; before: not set\n");
        for changed in [empty, created] {
            assert_eq!(switch_off_file(Some(&changed)), None);
            assert_eq!(switch_back(&changed).as_deref(), Some(""));
        }
    }

    #[test]
    fn settings_that_go_with_the_mode_are_switched_off_and_restored() {
        let text = "\u{FEFF}Enabled = 1\r\nNativeActions = 1  # mine\r\nWheelWeaponSwitch = 0\nKeyboardDriving = on\nMoveUp = W";
        round(text);
        let off = switch_off(text).unwrap();
        assert!(off.contains("NativeActions = 0  # truekeys; before: NativeActions = 1  # mine\r\n"), "{off}");
        assert!(off.contains("KeyboardDriving = 0  # truekeys; before: KeyboardDriving = on\n"), "{off}");
        assert!(off.contains("\nWheelWeaponSwitch = 0\n"), "already off: left alone");
        // The mode off, one of the others still on.
        let only = "Enabled = 0\nAutoPadLayout = yes\n";
        round(only);
        assert_eq!(switch_off(only).unwrap(), "Enabled = 0\nAutoPadLayout = 0  # truekeys; before: AutoPadLayout = yes\n");
        // The last line of a setting wins.
        assert!(!mode_on("Enabled = 0\nNativeActions = 1\nNativeActions = 0\n"));
    }

    #[test]
    fn preserve_mixed_endings_and_final_byte() {
        round("\u{FEFF}Enabled = 1  # user  \r\nMoveUp = W\nMoveDown = S");
        round("MoveUp = Z\r\n  ENABLED = on\t");
        round("\u{FEFF}MoveUp = Z\r\nMoveDown = S");
        round("  \r\n\n");
    }
}
