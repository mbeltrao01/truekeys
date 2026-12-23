//! Presets: sequences of the same edits a person makes by hand, so they work on any file. A step
//! whose starting line isn't there is skipped with a note, never guessed.
//!
//! Ported from ClearW0lf's truekeys editor (GPL-3.0-or-later, used here under GPL-3.0). One change:
//! the motorbike lean moves the file's own lean lines to the new keys instead of writing `pad:`
//! targets itself (truekeys' rule: no new controller input).

use super::doc::Doc;
use super::keys::key_eq;
use super::model::{warnings, Model, WarnKind};
use super::ops::{move_native_words, remove_bind, set_bind, set_option, unbind};

pub struct Preset {
    pub id: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    /// Shown before it is applied.
    pub caution: Option<&'static str>,
}

pub static PRESETS: &[Preset] = &[
    Preset { id: "default", label: "Upstream default", description: "The bindings truekeys ships with.", caution: None },
    Preset {
        id: "gta",
        label: "GTA V / FPS style",
        description: "L Alt switches character, Mouse 4 is the pressure meter, middle mouse pings, motorbike lean on L Shift / L Ctrl, and aircraft fly on W S (pitch), A D (roll), Q E (yaw), L Shift / L Ctrl (throttle), J (vertical flight mode) and K (radio menu).",
        caution: Some("Built from the file's own documentation and checked for what it writes, but not tried in the game yet: try it and adjust."),
    },
    Preset {
        id: "no_numpad",
        label: "Keyboard without a numpad",
        description: "Everything on the numpad goes to I J K L: helicopters pitch on I / K and roll on J / L, planes pitch on I / K with the rudder on J / L, and vehicles lean on I / K. The aircraft target keys go to 7 / 8. Everything else is as truekeys ships it.",
        caution: None,
    },
    Preset {
        id: "hold_sprint",
        label: "Hold Shift to sprint",
        description: "Holding the sprint key taps it over and over, so you run at full speed while it is held and stop when you let go. Everything else is as truekeys ships it.",
        caution: Some("The timing is the one VODKA uses for its own sprint; not tried in the game with truekeys yet."),
    },
];

/// What applying a preset did.
pub struct Applied {
    pub doc: Doc,
    /// The steps that were made.
    pub steps: Vec<String>,
    /// Skipped steps, notes and things the result still flags.
    pub notes: Vec<String>,
}

/// A step's outcome: the new document and its notes, or why it was skipped.
type Step = Result<(Doc, Vec<String>), Skip>;

enum Skip {
    /// The file doesn't have what the step starts from.
    Missing(String),
    /// The edit failed.
    Failed(String),
}

impl From<String> for Skip {
    fn from(e: String) -> Self {
        Skip::Failed(e)
    }
}

struct Runner {
    doc: Doc,
    steps: Vec<String>,
    notes: Vec<String>,
}

impl Runner {
    fn step(&mut self, label: &str, f: impl FnOnce(&Doc) -> Step) {
        match f(&self.doc) {
            Ok((d, notes)) => {
                self.doc = d;
                self.notes.extend(notes.into_iter().map(|n| format!("{label}: {n}")));
                self.steps.push(label.to_string());
            }
            Err(Skip::Missing(why) | Skip::Failed(why)) => self.notes.push(format!("{label}: skipped ({why})")),
        }
    }

    /// Moves [native] actions from one key to another.
    fn move_words(&mut self, label: &str, from: &str, to: &str, words: &[&str]) {
        let words: Vec<String> = words.iter().map(|w| w.to_string()).collect();
        self.step(label, |d| {
            let m = Model::build(d);
            if !m.native.iter().any(|n| key_eq(&n.key, from) && n.words.iter().any(|w| words.iter().any(|x| x.eq_ignore_ascii_case(w)))) {
                return Err(Skip::Missing(format!("{from} has no {} line in this file", words.join(" / "))));
            }
            let (d, notes, _) = move_native_words(d, from, to, &words)?;
            Ok((d, notes))
        });
    }
}

/// Whether a section exists, as a step's precondition.
fn need_section(d: &Doc, name: &str) -> Result<(), Skip> {
    if Model::build(d).section(name).is_some() { Ok(()) } else { Err(Skip::Missing(format!("no [{name}] section"))) }
}

/// What `key` does in `section` (or the first of its parents that binds it).
fn effective_words(d: &Doc, section: &str, key: &str) -> Option<Vec<String>> {
    let m = Model::build(d);
    m.chain_of(section).iter().find_map(|s| m.section(s)?.binds.iter().rev().find(|b| b.key == key).map(|b| b.words.clone()))
}

fn apply_gta(doc: &Doc) -> Applied {
    let mut r = Runner { doc: doc.clone(), steps: Vec::new(), notes: Vec::new() };
    r.step("Pressure meter on Mouse 4", |d| Ok(set_option(d, "options", "pressure_key", "Mouse4")?));
    r.move_words("Switch character on L Alt", "Q", "LAlt", &["SWITCH_CHARACTER"]);
    r.move_words("Ping on middle mouse", "B", "Mouse3", &["PING"]);
    r.step("Look behind stays on C only (middle mouse no longer acts as C)", |d| {
        let m = Model::build(d);
        let has = m.section("foot").is_some_and(|s| s.binds.iter().any(|b| b.key == "Mouse3" && b.words.join(" ").eq_ignore_ascii_case("key:C")));
        if !has {
            return Err(Skip::Missing("no \"Mouse3 = key:C\" line in [foot]".into()));
        }
        Ok(remove_bind(d, "foot", "Mouse3")?)
    });
    r.step("Motorbike lean on L Shift (forward) / L Ctrl (back)", |d| {
        need_section(d, "motorbike")?;
        let (Some(fwd), Some(back)) = (effective_words(d, "motorbike", "Num8"), effective_words(d, "motorbike", "Num5")) else {
            return Err(Skip::Missing("no Num8 / Num5 lean lines for the motorbike".into()));
        };
        if fwd.is_empty() || back.is_empty() {
            return Err(Skip::Missing("Num8 / Num5 don't lean on the motorbike".into()));
        }
        let (x, _) = set_bind(d, "motorbike", "LShift", &fwd.join(" "))?;
        let (x, _) = set_bind(&x, "motorbike", "LCtrl", &back.join(" "))?;
        // the numpad lean is replaced, only for the motorbike
        let (x, _) = unbind(&x, "motorbike", "Num8")?;
        let (x, _) = unbind(&x, "motorbike", "Num5")?;
        Ok((x, Vec::new()))
    });
    r.move_words("Aircraft throttle up on L Shift", "W", "LShift", &["VEH_FLY_THROTTLE_UP", "VEH_PLANE_THROTTLE_UP"]);
    r.move_words("Aircraft throttle down on L Ctrl", "S", "LCtrl", &["VEH_FLY_THROTTLE_DOWN", "VEH_PLANE_THROTTLE_DOWN"]);
    // Files before 0.7 have the yaw in [native] (one line for both aircraft); since then it is in
    // [heli] and [plane], where A / D differ.
    let native_yaw = Model::build(&r.doc).native.iter().any(|n| key_eq(&n.key, "A") && n.words.iter().any(|w| w.eq_ignore_ascii_case("VEH_FLY_YAW_LEFT")));
    if native_yaw {
        r.move_words("Aircraft yaw left on Q", "A", "Q", &["VEH_FLY_YAW_LEFT", "VEH_PLANE_YAW_LEFT"]);
        r.move_words("Aircraft yaw right on E", "D", "E", &["VEH_FLY_YAW_RIGHT", "VEH_PLANE_YAW_RIGHT"]);
    }
    r.move_words("Vertical flight mode on J", "E", "J", &["VEH_FLY_VERTICAL_FLIGHT_MODE"]);
    for sec in ["heli", "plane"] {
        r.step(&format!("[{sec}] pitch on W / S"), |d| {
            need_section(d, sec)?;
            let (x, _) = set_bind(d, sec, "W", "@PITCH_DOWN")?;
            Ok(set_bind(&x, sec, "S", "@PITCH_UP")?)
        });
        r.step(&format!("[{sec}] roll on A / D"), |d| {
            need_section(d, sec)?;
            let (x, _) = set_bind(d, sec, "A", "@ROLL_LEFT")?;
            Ok(set_bind(&x, sec, "D", "@ROLL_RIGHT")?)
        });
        r.step(&format!("[{sec}] numpad pitch and roll removed"), |d| {
            let mut x = d.clone();
            for k in ["Num8", "Num5", "Num4", "Num6"] {
                x = unbind(&x, sec, k)?.0;
            }
            Ok((x, Vec::new()))
        });
        r.step(&format!("[{sec}] radio menu on K (Q is yaw there)"), |d| {
            need_section(d, sec)?;
            let (x, _) = set_bind(d, sec, "K", "toggle:key:F15 toggle:layer:radio")?;
            Ok(set_bind(&x, sec, "Q", if native_yaw { "" } else { "VEH_FLY_YAW_LEFT VEH_PLANE_YAW_LEFT" })?)
        });
        if !native_yaw {
            r.step(&format!("[{sec}] yaw right on E"), |d| {
                need_section(d, sec)?;
                let mut words = effective_words(d, sec, "E").unwrap_or_default();
                words.retain(|w| !w.to_ascii_uppercase().contains("_YAW_"));
                words.extend(["VEH_FLY_YAW_RIGHT".to_string(), "VEH_PLANE_YAW_RIGHT".to_string()]);
                Ok(set_bind(d, sec, "E", &words.join(" "))?)
            });
        }
    }
    // what the result still flags (the preset doesn't hide it; the person decides)
    for w in warnings(&Model::build(&r.doc)) {
        if w.kind == WarnKind::Conflict {
            r.notes.push(format!("Heads-up: {}", w.text));
        }
    }
    Applied { doc: r.doc, steps: r.steps, notes: r.notes }
}

/// Moves what `from` does in `section` itself to `to`.
fn move_bind(d: &Doc, section: &str, from: &str, to: &str) -> Step {
    let m = Model::build(d);
    let binds = |k: &str| m.section(section).and_then(|s| s.binds.iter().rev().find(|b| b.key == k)).map(|b| b.words.clone()).filter(|w| !w.is_empty());
    let Some(words) = binds(from) else { return Err(Skip::Missing(format!("no {from} line in [{section}]"))) };
    if let Some(there) = binds(to) {
        return Err(Skip::Missing(format!("{to} already has {} in [{section}]", there.join(" "))));
    }
    let (x, _) = set_bind(d, section, to, &words.join(" "))?;
    Ok((remove_bind(&x, section, from)?.0, Vec::new()))
}

fn apply_no_numpad(doc: &Doc) -> Applied {
    let mut r = Runner { doc: doc.clone(), steps: Vec::new(), notes: Vec::new() };
    for (sec, keys) in [
        ("vehicle", &[("Num8", "I"), ("Num5", "K")][..]),
        ("car", &[("Num8", "I"), ("Num5", "K")]),
        ("heli", &[("Num8", "I"), ("Num5", "K"), ("Num4", "J"), ("Num6", "L")]),
        ("plane", &[("Num8", "I"), ("Num5", "K"), ("Num4", "J"), ("Num6", "L")]),
    ] {
        for (from, to) in keys {
            r.step(&format!("[{sec}] {from} on {to}"), |d| move_bind(d, sec, from, to));
        }
    }
    r.move_words("Previous aircraft target on 7", "Num7", "7", &["VEH_FLY_SELECT_TARGET_LEFT"]);
    r.move_words("Next aircraft target on 8", "Num9", "8", &["VEH_FLY_SELECT_TARGET_RIGHT"]);
    Applied { doc: r.doc, steps: r.steps, notes: r.notes }
}

fn apply_hold_sprint(doc: &Doc) -> Applied {
    let mut r = Runner { doc: doc.clone(), steps: Vec::new(), notes: Vec::new() };
    let sprint = |d: &Doc| Model::build(d).native.iter().find(|n| n.words.iter().any(|w| w.eq_ignore_ascii_case("SPRINT"))).map(|n| n.key.clone());
    let Some(key) = sprint(doc) else {
        return Applied { doc: r.doc, steps: r.steps, notes: vec!["Hold to sprint: skipped (no SPRINT line in this file)".into()] };
    };
    if key_eq(&key, "F24") {
        return Applied { doc: r.doc, steps: r.steps, notes: vec!["Hold to sprint: skipped (already set up)".into()] };
    }
    let words = effective_words(doc, "foot", &key).filter(|w| !w.is_empty());
    if let Some(words) = words {
        return Applied { doc: r.doc, steps: r.steps, notes: vec![format!("Hold to sprint: skipped ({key} also does {} on foot)", words.join(" "))] };
    }
    r.move_words("Sprint on a spare key (F24)", &key, "F24", &["SPRINT"]);
    r.step(&format!("{key} taps it while held"), |d| Ok(set_bind(d, "foot", &key, "repeat(70-90):key:F24")?));
    Applied { doc: r.doc, steps: r.steps, notes: r.notes }
}

/// Applies preset `id` to `doc` (`default`: the shipped file, for the "Upstream default" preset).
pub fn apply(id: &str, doc: &Doc, default: &Doc) -> Result<Applied, String> {
    match id {
        "default" => Ok(Applied { doc: default.clone(), steps: vec!["Loaded the upstream default".into()], notes: Vec::new() }),
        "gta" => Ok(apply_gta(doc)),
        "no_numpad" => Ok(apply_no_numpad(doc)),
        "hold_sprint" => Ok(apply_hold_sprint(doc)),
        _ => Err(format!("no preset {id}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::ops::key_function;

    fn applied(id: &str) -> Applied {
        let d = Doc::parse(crate::editor::default_ini());
        let a = apply(id, &d, &d).unwrap();
        assert!(a.notes.is_empty(), "{:?}", a.notes);
        assert!(warnings(&Model::build(&a.doc)).iter().all(|w| w.kind != WarnKind::Syntax));
        a
    }

    #[test]
    fn no_numpad_preset_leaves_nothing_there() {
        let a = applied("no_numpad");
        let m = Model::build(&a.doc);
        let numpad = |k: &str| k.len() == 4 && k.starts_with("Num");
        assert!(!m.sections.iter().any(|s| s.binds.iter().any(|b| numpad(&b.key))) && !m.native.iter().any(|n| numpad(&n.key)));
        let words = |s: &str, k: &str| effective_words(&a.doc, s, k).unwrap().join(" ");
        assert_eq!((words("heli", "I").as_str(), words("heli", "J").as_str()), ("@PITCH_DOWN", "@ROLL_LEFT"));
        assert_eq!((words("plane", "K").as_str(), words("plane", "L").as_str()), ("@PITCH_UP", "VEH_PLANE_YAW_RIGHT VEH_FLY_YAW_RIGHT"));
        // The lean lines moved; none were added.
        let pads = |t: &str| t.matches("pad:").count();
        assert_eq!(pads(&a.doc.text()), pads(crate::editor::default_ini()));
        // A second time there is nothing to move.
        let again = apply("no_numpad", &a.doc, &a.doc).unwrap();
        assert!(again.steps.is_empty() && again.doc.text() == a.doc.text());
    }

    #[test]
    fn hold_sprint_preset() {
        let a = applied("hold_sprint");
        assert_eq!(effective_words(&a.doc, "foot", "LShift").unwrap(), ["repeat(70-90):key:F24"]);
        let m = Model::build(&a.doc);
        let on: Vec<&str> = m.native.iter().filter(|n| n.words.iter().any(|w| w == "SPRINT")).map(|n| n.key.as_str()).collect();
        assert_eq!(on, ["F24"]);
        let again = apply("hold_sprint", &a.doc, &a.doc).unwrap();
        assert_eq!(again.doc.text(), a.doc.text());
    }

    #[test]
    fn gta_preset_on_the_default() {
        let d = Doc::parse(crate::editor::default_ini());
        let a = apply("gta", &d, &d).unwrap();
        let skipped: Vec<&String> = a.notes.iter().filter(|n| n.contains("skipped")).collect();
        assert!(skipped.is_empty(), "{skipped:?}");
        assert_eq!(a.steps.len(), 18, "{:?}", a.steps);
        let m = Model::build(&a.doc);
        assert_eq!(m.option("pressure_key"), Some("Mouse4"));
        assert_eq!(key_function(&a.doc, "foot", "Mouse3").as_deref(), Some("Ping"));
        assert_eq!(key_function(&a.doc, "heli", "W").as_deref(), Some("Aircraft pitch down"));
        // Q / E are the rudder, and A / D aren't any more, in both aircraft.
        for sec in ["heli", "plane"] {
            let words = |k: &str| effective_words(&a.doc, sec, k).unwrap().join(" ");
            assert_eq!(words("Q"), "VEH_FLY_YAW_LEFT VEH_PLANE_YAW_LEFT");
            assert_eq!(words("E"), "key:F22 VEH_FLY_YAW_RIGHT VEH_PLANE_YAW_RIGHT");
            assert_eq!((words("A").as_str(), words("D").as_str()), ("@ROLL_LEFT", "@ROLL_RIGHT"));
        }
        assert_eq!(key_function(&a.doc, "heli", "J").as_deref(), Some("Fly vertical flight mode"));
        assert_eq!(key_function(&a.doc, "motorbike", "LShift").as_deref(), Some("Lean forward (stick up)"));
        // no syntax problems, and no new pad: lines beyond the file's own lean
        assert!(warnings(&m).iter().all(|w| w.kind != WarnKind::Syntax));
        let pads = |t: &str| t.matches("pad:").count();
        assert_eq!(pads(&a.doc.text()) - pads(crate::editor::default_ini()), 2);
        // the default preset is the default
        assert_eq!(apply("default", &a.doc, &d).unwrap().doc.text(), d.text());
    }
}
