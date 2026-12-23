//! VODKA (a larp-based host): its own keyboard and mouse mode changes the same places in the game as
//! truekeys, so it has to be off. That is one line of VODKA's bindings file, `Enabled = 0`, in the
//! game folder's `bindings.ini` unless VODKA's launcher was told another file. The installer writes
//! that line there and `vodka = on` in truekeys.ini; with that option the plug-in checks the file
//! VODKA really uses at each start (crates/controls/src/vodka.rs, the same lines) and switches it off
//! there too, asking for one restart.
//!
//! The file is the user's: only the `Enabled` line changes, with a comment holding the line that
//! was there, and uninstalling (or installing without the option) puts it back.

use std::path::Path;

pub const FILE: &str = "bindings.ini";
const NOTE: &str = "# truekeys; before: ";
const UNSET: &str = "not set";

/// VODKA's on / off words.
fn flag(value: &str) -> Option<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "1" | "on" | "true" | "yes" => Some(true),
        "0" | "off" | "false" | "no" => Some(false),
        _ => None,
    }
}

/// VODKA's settings that act on the keys and the mouse apart from `Enabled`: players had dead clicks
/// and a dead E until these were off too (#193, #199, #246). Only a line that is there and on is
/// changed: an older VODKA may not know the name, and stops on a line it can't read.
const EXTRAS: [&str; 4] = ["NativeActions", "KeyboardDriving", "WheelWeaponSwitch", "AutoPadLayout"];

/// The last line of `key` (VODKA takes the last): its index and value (without a comment), if any.
fn last_line(lines: &[&str], key: &str) -> Option<(usize, String)> {
    lines.iter().enumerate().rev().find_map(|(i, l)| {
        let code = l.split('#').next().unwrap_or("").trim();
        let (k, v) = code.split_once('=')?;
        k.trim().eq_ignore_ascii_case(key).then(|| (i, String::from(v.trim())))
    })
}

/// The extra settings that are on: line and name.
fn extras_on(lines: &[&str]) -> Vec<(usize, &'static str)> {
    EXTRAS.iter().filter_map(|&key| last_line(lines, key).filter(|(_, v)| flag(v) == Some(true)).map(|(i, _)| (i, key))).collect()
}

fn enabled_on(lines: &[&str]) -> bool {
    last_line(lines, "Enabled").is_none_or(|(_, v)| flag(&v) != Some(false))
}

/// Whether VODKA's own keyboard mode is on in this file (it is unless a line says otherwise), or
/// one of the settings that go with it.
fn mode_on(text: &str) -> bool {
    let lines: Vec<&str> = text.trim_start_matches('\u{FEFF}').lines().collect();
    enabled_on(&lines) || !extras_on(&lines).is_empty()
}

fn split(text: &str) -> (&str, &str, &str) {
    let bom = if text.starts_with('\u{FEFF}') { "\u{FEFF}" } else { "" };
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    (bom, eol, &text[bom.len()..])
}

/// The file with VODKA's own keyboard mode off; `None` when it is off already.
pub fn switch_off(text: &str) -> Option<String> {
    if !mode_on(text) {
        return None;
    }
    let (bom, eol, body) = split(text);
    let mut lines: Vec<String> = body.lines().map(String::from).collect();
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    let (enabled, extras, at) = (enabled_on(&refs), extras_on(&refs), last_line(&refs, "Enabled").map(|(i, _)| i));
    for (i, key) in extras {
        lines[i] = format!("{key} = 0  {NOTE}{}", lines[i].trim_end());
    }
    match at {
        _ if !enabled => {}
        Some(i) => lines[i] = format!("Enabled = 0  {NOTE}{}", lines[i].trim_end()),
        None => lines.insert(0, format!("Enabled = 0  {NOTE}{UNSET}")),
    }
    Some(lines.into_iter().fold(bom.to_string(), |acc, l| acc + &l + eol))
}

/// The file with truekeys' line put back as it was; `None`: none of ours in it.
pub fn switch_back(text: &str) -> Option<String> {
    if !text.contains(NOTE) {
        return None;
    }
    let (bom, eol, body) = split(text);
    let mut out = bom.to_string();
    for l in body.lines() {
        match l.split_once(NOTE) {
            Some((_, before)) if before.trim() == UNSET => {}
            Some((_, before)) => out = out + before + eol,
            None => out = out + l + eol,
        }
    }
    Some(out)
}

/// Whether truekeys.ini says the game runs under VODKA (`vodka = on` in [options]).
pub fn ini_on(ini: &str) -> bool {
    let mut options = false;
    for l in ini.lines() {
        let code = l.split('#').next().unwrap_or("").trim();
        if code.starts_with('[') {
            options = code.trim_start_matches('[').trim_end_matches(']').split(':').next().unwrap_or("").trim().eq_ignore_ascii_case("options");
        } else if let Some((k, v)) = code.split_once('=').filter(|_| options) {
            if k.trim() == "vodka" {
                return v.trim().eq_ignore_ascii_case("on");
            }
        }
    }
    false
}

/// truekeys.ini with `vodka = on` / `off` in [options] (the line replaced, or added under the
/// section's header).
pub fn set_ini(ini: &str, on: bool) -> String {
    let want = format!("vodka = {}", if on { "on" } else { "off" });
    let (bom, eol, body) = split(ini);
    let mut lines: Vec<String> = body.lines().map(String::from).collect();
    let mut options = false;
    let mut header = None;
    let mut at = None;
    for (i, l) in lines.iter().enumerate() {
        let code = l.split('#').next().unwrap_or("").trim();
        if code.starts_with('[') {
            options = code.trim_start_matches('[').trim_end_matches(']').split(':').next().unwrap_or("").trim().eq_ignore_ascii_case("options");
            if options && header.is_none() {
                header = Some(i);
            }
        } else if options && code.split_once('=').is_some_and(|(k, _)| k.trim() == "vodka") {
            at = Some(i);
        }
    }
    match (at, header) {
        (Some(i), _) => lines[i] = want,
        (None, Some(h)) => lines.insert(h + 1, want),
        (None, None) => {
            lines.insert(0, want);
            lines.insert(0, "[options]".into());
        }
    }
    lines.into_iter().fold(bom.to_string(), |acc, l| acc + &l + eol)
}

fn write(path: &Path, text: &str) -> std::io::Result<()> {
    let tmp = path.with_extension("ini.truekeys-tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, path)
}

fn read(path: &Path) -> Result<String, String> {
    match std::fs::read_to_string(path) {
        Ok(t) => Ok(t),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(format!("reading {}: {e}", path.display())),
    }
}

/// Switches VODKA's own keyboard mode off in the game folder's bindings file.
pub fn switch_off_in(dir: &Path, log: &mut Vec<String>) -> Result<(), String> {
    let path = dir.join(FILE);
    let old = read(&path)?;
    let Some(new) = switch_off(&old) else {
        log.push(format!("VODKA: its own keyboard mode is off already ({FILE})"));
        return Ok(());
    };
    write(&path, &new).map_err(|e| format!("writing {}: {e}; put Enabled = 0 in it by hand", path.display()))?;
    log.push(format!("VODKA: switched its own keyboard mode off ({FILE}: Enabled = 0)"));
    log.push("VODKA: if its launcher uses another bindings file, truekeys switches the mode off there at the first start and asks for one restart".into());
    Ok(())
}

/// Victory's bindings files, one per installed version, where the plug-in switched the mode off
/// (crates/controls/src/vodka.rs): back as they were.
fn switch_back_victory(versions: &Path, log: &mut Vec<String>) {
    for version in std::fs::read_dir(versions).into_iter().flatten().flatten() {
        let path = version.path().join(FILE);
        let Some(new) = std::fs::read_to_string(&path).ok().and_then(|old| switch_back(&old)) else { continue };
        log.push(match write(&path, &new) {
            Ok(()) => format!("VODKA: Victory's keyboard mode setting is back as it was ({})", version.file_name().to_string_lossy()),
            Err(e) => format!("VODKA: writing {}: {e}", path.display()),
        });
    }
}

/// Puts the game folder's bindings file back (a file truekeys made goes, when nothing else is in it).
pub fn switch_back_in(dir: &Path, log: &mut Vec<String>) -> Result<(), String> {
    // Not from the tests: these are the real files of whoever runs them.
    if !cfg!(test) {
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            switch_back_victory(&Path::new(&local).join("VIctoryBogdy/launcher/versions"), log);
        }
    }
    let path = dir.join(FILE);
    let Some(old) = read(&path)?.into() else { return Ok(()) };
    let Some(new) = switch_back(&old) else { return Ok(()) };
    if new.trim_start_matches('\u{FEFF}').trim().is_empty() {
        std::fs::remove_file(&path).map_err(|e| format!("removing {}: {e}", path.display()))?;
    } else {
        write(&path, &new).map_err(|e| format!("writing {}: {e}", path.display()))?;
    }
    log.push(format!("VODKA: its keyboard mode setting is back as it was ({FILE})"));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn round(text: &str) -> String {
        let off = switch_off(text).expect("was on");
        assert!(!mode_on(&off), "{off}");
        assert_eq!(switch_off(&off), None);
        assert_eq!(switch_back(&off).as_deref(), Some(text));
        off
    }

    #[test]
    fn the_settings_beside_enabled_go_off_too() {
        let off = round("Enabled = 0\nNativeActions = 1 # x\nKeyboardDriving = on\nWheelWeaponSwitch = 0\nMoveUp = W\n");
        assert_eq!(off, "Enabled = 0\nNativeActions = 0  # truekeys; before: NativeActions = 1 # x\nKeyboardDriving = 0  # truekeys; before: KeyboardDriving = on\nWheelWeaponSwitch = 0\nMoveUp = W\n");
        // Not there: not added. Already off: the user's.
        assert_eq!(switch_off("Enabled = 0\nAutoPadLayout = 0\n"), None);
        assert!(!round("Enabled = 1\nAutoPadLayout = 1\n").contains("NativeActions"));
    }

    #[test]
    fn bindings_file() {
        assert_eq!(round("Sensitivity = 0.135\nEnabled = 1 # mine\n"), "Sensitivity = 0.135\nEnabled = 0  # truekeys; before: Enabled = 1 # mine\n");
        assert!(round("MoveUp = W\n").starts_with("Enabled = 0  # truekeys; before: not set\n"));
        round("");
        round("\u{FEFF}Enabled = on\r\nA = Space\r\n");
        assert_eq!(switch_off("Enabled = 1\nenabled = no\n"), None, "the last line counts");
        // The plug-in's twin writes the same lines (crates/controls/src/vodka.rs).
        assert_eq!(switch_off("Enabled = 1\n").unwrap(), "Enabled = 0  # truekeys; before: Enabled = 1\n");
    }

    #[test]
    fn truekeys_ini_option() {
        let ini = "[options]\naim_key = Mouse2\nvodka = off\n\n[foot]\nvodka = on\n";
        assert!(!ini_on(ini), "only [options] counts");
        let on = set_ini(ini, true);
        assert!(ini_on(&on) && on.contains("[options]\naim_key = Mouse2\nvodka = on\n"));
        assert_eq!(set_ini(&on, false), ini);
        let added = set_ini("[options]\ntap_ms = 120\n", true);
        assert_eq!(added, "[options]\nvodka = on\ntap_ms = 120\n");
        assert!(ini_on(&set_ini("[foot]\nW = MOVE_UD*-1\n", true)));
        // The default file has the line.
        assert!(!ini_on(crate::payload::INI) && crate::payload::INI.contains("\nvodka = off\n"));
    }

    #[test]
    fn victorys_files_go_back() {
        let d = std::env::temp_dir().join(format!("truekeys-installer-test-victory-{}", std::process::id()));
        let text = "Enabled = 1\nNativeActions = 1\nMoveUp = W\n";
        for (v, t) in [("v1.0.0", switch_off(text).unwrap()), ("v2.0.0", "Enabled = 0  # truekeys\n".to_string())] {
            std::fs::create_dir_all(d.join(v)).unwrap();
            std::fs::write(d.join(v).join(FILE), t).unwrap();
        }
        std::fs::create_dir_all(d.join("v3.0.0")).unwrap();
        let mut log = Vec::new();
        switch_back_victory(&d, &mut log);
        assert_eq!(log.len(), 1, "{log:?}");
        assert_eq!(std::fs::read_to_string(d.join("v1.0.0").join(FILE)).unwrap(), text);
        assert_eq!(std::fs::read_to_string(d.join("v2.0.0").join(FILE)).unwrap(), "Enabled = 0  # truekeys\n", "switched off by hand: stays");
        assert!(!d.join("v3.0.0").join(FILE).exists());
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn files() {
        let d = std::env::temp_dir().join(format!("truekeys-installer-test-vodka-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join(FILE);
        let mut log = Vec::new();
        // No file: one with only our line, gone again afterwards.
        switch_off_in(&d, &mut log).unwrap();
        assert!(std::fs::read_to_string(&p).unwrap().starts_with("Enabled = 0"));
        switch_back_in(&d, &mut log).unwrap();
        assert!(!p.exists());
        // VODKA's own file: back exactly.
        std::fs::write(&p, "Enabled = 1\r\nMoveUp = W\r\n").unwrap();
        switch_off_in(&d, &mut log).unwrap();
        switch_back_in(&d, &mut log).unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "Enabled = 1\r\nMoveUp = W\r\n");
        std::fs::remove_dir_all(&d).unwrap();
    }
}
