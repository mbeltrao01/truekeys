//! Presets: sequences of the same edits a person makes by hand, so they work on any file. A step
//! whose starting line isn't there is skipped with a note, never guessed.
//!
//! Ported from ClearW0lf's truekeys editor (GPL-3.0-or-later, used here under GPL-3.0). One change:
//! the motorbike lean moves the file's own lean lines to the new keys instead of writing `pad:`
//! targets itself (truekeys' rule: no new controller input).

use super::doc::Doc;
use super::keys::key_eq;
use super::model::{warnings, Model, WarnKind};
use super::ops::{move_native_words, move_words_only, remove_bind, set_bind, set_option, unbind};

pub struct Preset {
    pub id: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    /// Shown before it is applied.
    pub caution: Option<&'static str>,
}

/// mbeltrao01's own file (config/presets), which can also be imported as it is. A whole file rather
/// than steps: it is a player's layout, brought up to this version's defaults like any shared one.
static MBELTRAO01: &str = include_str!("../../../config/presets/mbeltrao01.ini");

pub static PRESETS: &[Preset] = &[
    Preset { id: "default", label: "Upstream default", description: "The bindings truekeys ships with.", caution: None },
    Preset {
        id: "gta",
        label: "GTA V / FPS style",
        description: "L Alt switches character, Mouse 4 is the pressure meter, middle mouse pings, motorbike lean on L Shift / L Ctrl, and aircraft fly on W S (pitch), A D (roll), Q E (yaw), L Shift / L Ctrl (throttle), J (vertical flight mode) and K (radio menu).",
        caution: Some("Built from the file's own documentation and checked for what it writes, but not tried in the game yet: try it and adjust."),
    },
    Preset {
        id: "near",
        label: "Close to WASD (RDR2 / GTA 5)",
        description: "No arrows or numpad in play. L Alt held opens the character menu (Q confirms), tapped uses the quick item. Middle mouse is the phone. V: camera; aiming, held, scope / weapon special. X: holster; in the weapon wheel (Tab held), drops the weapon. B: ping, held the second option. L Ctrl tapped crouches, held rests. In vehicles H held is the roof, 1 / 3 the indicators, L Shift / L Ctrl lean, Caps Lock sprints on a bicycle. Aircraft fly on the mouse; hold L Ctrl to look around. Mouse 4 is the pressure meter. Everything else is as truekeys ships it.",
        caution: Some("Not tried in the game yet. It uses the spare keys F25 to F32, which are new: if one of these keys does nothing, go back to the default and report it."),
    },
    Preset {
        id: "mbeltrao01",
        label: "mbeltrao01's keys",
        description: "The keys of the player who keeps this fork, as played. R strikes (in vehicles too), T reloads, L Ctrl tapped crouches, held rests. L Alt held opens the character menu (Q confirms). Mouse 4 pauses, Mouse 5 is the map, the middle mouse button is the phone. B: ping, held the second option. X: holster; in the weapon wheel, drops the weapon. In vehicles the wheel changes the radio station, E held talks with the mouse buttons, H held is the roof and L Shift / L Ctrl lean. Aircraft fly on the mouse.",
        caution: Some("It needs a mouse with two side buttons. The pressure meter has no key here: for gym reps, the safe drill or slow driving, give it one in Settings."),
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

/// `target` (a built-in preset's text) with the person's own settings from `current`: the values in
/// [options] and [mouse] they changed and the preset doesn't. A preset is about keys, so the keys
/// there (`..._key`) are the preset's; speeds, times, the log and VODKA's switch stay.
pub fn keep_personal(target: &str, current: &str) -> String {
    let (t, c) = (Doc::parse(target), Doc::parse(current));
    let (tm, cm, dm) = (Model::build(&t), Model::build(&c), Model::build(&Doc::parse(crate::editor::default_ini())));
    let mut out = t;
    for (section, cur, tgt, def) in [("options", &cm.options, &tm.options, &dm.options), ("mouse", &cm.mouse, &tm.mouse, &dm.mouse)] {
        for (k, v) in cur.iter().filter(|(k, _)| !k.ends_with("_key")) {
            let untouched = matches!((tgt.get(k), def.get(k)), (Some(a), Some(b)) if a.value == b.value);
            if untouched && tgt[k].value != v.value {
                if let Ok((d, _)) = set_option(&out, section, k, &v.value) {
                    out = d;
                }
            }
        }
    }
    out.text()
}

/// `target` (one of the person's presets) with how the game runs taken from `current`: under VODKA or
/// not is about the computer, not the preset.
pub fn keep_host(target: &str, current: &str) -> String {
    let d = Doc::parse(target);
    let (t, c) = (Model::build(&d), Model::build(&Doc::parse(current)));
    match (t.option("vodka"), c.option("vodka")) {
        (a, Some(b)) if a != Some(b) => set_option(&d, "options", "vodka", b).map_or_else(|_| target.to_string(), |r| r.0.text()),
        _ => target.to_string(),
    }
}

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

impl Runner {
    /// Moves some of a key's [native] actions; its `key:` aliases stay for the others.
    fn split_words(&mut self, label: &str, from: &str, to: &str, words: &[&str]) {
        let words: Vec<String> = words.iter().map(|w| w.to_string()).collect();
        self.step(label, |d| match move_words_only(d, from, to, &words)? {
            (_, 0) => Err(Skip::Missing(format!("{from} has no {} line in this file", words.join(" / ")))),
            (d, _) => Ok((d, Vec::new())),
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

/// Everything reached for in play within reach of W A S D and the mouse, as RDR2 and GTA 5 have it on
/// PC. A function that shares a key by the length of the press sits on a spare key (F25-F32) and the
/// key presses that: what a key does in [native] goes out at once, whatever [foot] says.
fn apply_near(doc: &Doc) -> Applied {
    let mut r = Runner { doc: doc.clone(), steps: Vec::new(), notes: Vec::new() };
    let set = |r: &mut Runner, label: &str, sec: &'static str, key: &str, words: &str| {
        r.step(label, |d| {
            need_section(d, sec)?;
            Ok(set_bind(d, sec, key, words)?)
        });
    };
    r.step("Pressure meter on Mouse 4", |d| {
        // Off, or on a key of the player's own: it isn't in the way.
        if !Model::build(d).option("pressure_key").is_some_and(|k| key_eq(k, "LAlt")) {
            return Ok((d.clone(), Vec::new()));
        }
        Ok(set_option(d, "options", "pressure_key", "Mouse4")?)
    });
    // A player's own lines that pressed what moves away here would hide the new ones.
    for (key, old) in [("LAlt", "key:right"), ("Mouse3", "key:n")] {
        r.step(&format!("Older {key} lines"), |d| {
            let mut out = d.clone();
            for sec in ["common", "foot", "vehicle"] {
                let hides = |d: &Doc| Model::build(d).section(sec).is_some_and(|s| s.binds.iter().any(|b| b.key == key && b.words.iter().any(|w| w.eq_ignore_ascii_case(old))));
                if hides(&out) {
                    out = remove_bind(&out, sec, key)?.0;
                }
            }
            Ok((out, Vec::new()))
        });
    }
    // What this preset did up to 0.10.1 and didn't work in the game.
    r.step("Lines of an earlier version of this preset", |d| {
        let mut out = move_words_only(d, "F26", "Q", &["SWITCH_CHARACTER".into()])?.0;
        out = move_words_only(&out, "F28", "Down", &["DROP_WEAPON".into()])?.0;
        for (key, was, now) in [("V", "short:key:F20 hold:key:F27", ""), ("X", "short:key:Tab hold:key:F28", "tap:key:Tab")] {
            if effective_words(&out, "foot", key).is_some_and(|w| w.join(" ") == was) {
                out = if now.is_empty() { remove_bind(&out, "foot", key)?.0 } else { set_bind(&out, "foot", key, now)?.0 };
            }
        }
        Ok((out, Vec::new()))
    });
    r.split_words("Character menu, quick item, fire mode off the right arrow", "Right", "F25", &[
        "SHOW_SWITCH_CHARACTER", "TAG_TARGET", "QUICK_USE_ITEM", "SWITCH_FIRING_MODE", "WEAPON_SPECIAL_TWO", "OPEN_POCKET_MENU", "OPEN_PHOTO_MODE", "SPORTS_DETAIL_SIGHT_ALT_POS", "ACTIVITY_SHOW_SCOREBOARD",
    ]);
    set(&mut r, "L Alt: those; held, the character menu (Q confirms)", "common", "LAlt", "key:F25");
    r.step("In a vehicle too, without the radio", |d| {
        need_section(d, "switch")?;
        let (x, _) = set_bind(d, "vehicle", "LAlt", "key:F25 layer:switch")?;
        let right = effective_words(&x, "vehicle", "Right").is_some_and(|w| w == ["layer:switch"]);
        if right { Ok(remove_bind(&x, "vehicle", "Right")?) } else { Ok((x, Vec::new())) }
    });
    r.split_words("Phone on the middle mouse button", "N", "Mouse3", &["PHONE"]);
    r.split_words("Answering it too", "Up", "Mouse3", &["PHONE_RESPOND", "PHONE_CAMERA_TAP"]);
    r.step("Look behind stays on C only", |d| {
        let look = effective_words(d, "foot", "Mouse3").is_some_and(|w| w.join(" ").eq_ignore_ascii_case("key:C"));
        if !look {
            return Err(Skip::Missing("no \"Mouse3 = key:C\" line in [foot]".into()));
        }
        Ok(remove_bind(d, "foot", "Mouse3")?)
    });
    r.split_words("Scope and weapon special off the up arrow", "Up", "F27", &["TOGGLE_WEAPON_SCOPE", "WEAPON_SPECIAL", "SPORTS_DETAIL_SIGHT"]);
    set(&mut r, "V aiming: down the sight; held, scope or weapon special", "aim", "V", "short:key:F19 hold:key:F27");
    r.split_words("Drop in the weapon wheel on X", "LCtrl", "X", &["HUD_QUICK_SELECT_DROP_TARGET", "HUD_QUICK_SELECT_DROP_TARGET_LOOT"]);
    r.step("X in the weapon wheel doesn't holster too", |d| {
        need_section(d, "wheel")?;
        Ok(set_bind(d, "wheel", "X", "")?)
    });
    r.split_words("Second option, other hand, player menu off the left arrow", "Left", "F29", &[
        "CONTEXT_SECONDARY", "ITEM_HAND_SWAP", "PLAYER_MENU", "QUICK_USE_ITEM_ALT", "WEAPON_SPECIAL_THREE", "WEAPON_HOMING_NEW_TARGET", "SCOPED_DETONATE",
    ]);
    r.split_words("Ping by the length of the press", "B", "F30", &["PING"]);
    set(&mut r, "B: ping", "common", "B", "key:F30");
    set(&mut r, "B on foot: ping; held, second option", "foot", "B", "short:key:F30 hold:key:F29");
    r.split_words("Rest off Backspace", "Backspace", "F31", &["DYNAMIC_REST_SCENARIO"]);
    // Not a double press: crouching is native, so the first one crouched before the rest.
    r.split_words("Crouch by the length of the press", "LCtrl", "F26", &["DUCK"]);
    set(&mut r, "L Ctrl: crouch; held, rest", "foot", "LCtrl", "short:key:F26 hold:key:F31");
    r.split_words("Roof and hook off the right arrow", "Right", "F32", &["VEH_ROOF", "VEH_GRAPPLING_HOOK", "VEH_TOGGLE_HOOK_ATTACH", "VEH_TRAIN_DECOUPLE"]);
    r.step("H in a vehicle: lights; held, roof", |d| {
        let mut words = effective_words(d, "vehicle", "H").unwrap_or_else(|| vec!["key:H".into()]);
        words.retain(|w| !w.starts_with("hold:"));
        words.push("hold:key:F32".into());
        Ok(set_bind(d, "vehicle", "H", &words.join(" "))?)
    });
    r.split_words("Indicator left on 1", "Left", "1", &["VEH_INDICATOR_LEFT"]);
    r.split_words("Indicator right on 3", "Right", "3", &["VEH_INDICATOR_RIGHT"]);
    r.split_words("Previous aircraft target on 1", "Num7", "1", &["VEH_FLY_SELECT_TARGET_LEFT"]);
    r.split_words("Next aircraft target on 3", "Num9", "3", &["VEH_FLY_SELECT_TARGET_RIGHT"]);
    r.split_words("Bicycle sprint on Caps Lock", "LShift", "CapsLock", &["VEH_PUSHBIKE_SPRINT_ALT"]);
    for sec in ["vehicle", "car"] {
        for (from, to) in [("Num8", "LShift"), ("Num5", "LCtrl")] {
            r.step(&format!("[{sec}] {from} on {to}"), |d| move_bind(d, sec, from, to));
        }
    }
    for (option, label) in [("plane_steer", "Planes on the mouse"), ("heli_steer", "Helicopters on the mouse")] {
        r.step(label, |d| Ok(set_option(d, "mouse", option, "on")?));
    }
    r.step("Look around in an aircraft: hold L Ctrl", |d| Ok(set_option(d, "options", "plane_look_key", "LCtrl")?));
    Applied { doc: r.doc, steps: r.steps, notes: r.notes }
}

fn apply_hold_sprint(doc: &Doc) -> Applied {
    let mut r = Runner { doc: doc.clone(), steps: Vec::new(), notes: Vec::new() };
    let sprint = |d: &Doc| Model::build(d).native.iter().find(|n| n.words.iter().any(|w| w.eq_ignore_ascii_case("SPRINT"))).map(|n| n.key.clone());
    let Some(key) = sprint(doc) else {
        return Applied { doc: r.doc, steps: r.steps, notes: vec!["Hold to sprint: skipped (no SPRINT line in this file)".into()] };
    };
    if super::keys::is_internal_key(&key) {
        return Applied { doc: r.doc, steps: r.steps, notes: vec!["Hold to sprint: skipped (already set up)".into()] };
    }
    let words = effective_words(doc, "foot", &key).filter(|w| !w.is_empty());
    if let Some(words) = words {
        return Applied { doc: r.doc, steps: r.steps, notes: vec![format!("Hold to sprint: skipped ({key} also does {} on foot)", words.join(" "))] };
    }
    // F24 is the last choice: the plug-in uses it for the grate in chapter 5 when it is free.
    let model = Model::build(doc);
    let used = |k: &str| model.native.iter().any(|n| key_eq(&n.key, k)) || model.sections.iter().any(|s| s.binds.iter().any(|b| b.words.iter().any(|w| super::model::alias_target(w).as_deref() == Some(k))));
    let slot = (25..=32).rev().map(|n| format!("F{n}")).find(|k| !used(k)).unwrap_or("F24".into());
    r.move_words(&format!("Sprint on a spare key ({slot})"), &key, &slot, &["SPRINT"]);
    r.step(&format!("{key} taps it while held"), |d| Ok(set_bind(d, "foot", &key, &format!("repeat(70-90):key:{slot}"))?));
    Applied { doc: r.doc, steps: r.steps, notes: r.notes }
}

/// Applies preset `id` to `doc` (`default`: the shipped file, for the "Upstream default" preset).
pub fn apply(id: &str, doc: &Doc, default: &Doc) -> Result<Applied, String> {
    match id {
        "default" => Ok(Applied { doc: default.clone(), steps: vec!["Loaded the upstream default".into()], notes: Vec::new() }),
        "gta" => Ok(apply_gta(doc)),
        "near" => Ok(apply_near(doc)),
        "mbeltrao01" => {
            let shared = crate::app::share::read("mbeltrao01", MBELTRAO01)?;
            Ok(Applied { doc: Doc::parse(&shared.text), steps: vec!["Loaded mbeltrao01's keys".into()], notes: shared.problems })
        }
        "no_numpad" => Ok(apply_no_numpad(doc)),
        "hold_sprint" => Ok(apply_hold_sprint(doc)),
        _ => Err(format!("no preset {id}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_preset_keeps_the_persons_own_settings() {
        let def = Doc::parse(crate::editor::default_ini());
        let near = apply("near", &def, &def).unwrap().doc.text();
        let mut mine = def.clone();
        for (s, k, v) in [("options", "vodka", "on"), ("options", "log", "on"), ("options", "hold_ms", "300"), ("options", "pressure_key", "F9"), ("mouse", "sensitivity", "1.5"), ("mouse", "heli_steer", "off")] {
            mine = set_option(&mine, s, k, v).unwrap().0;
        }
        let m = Model::build(&Doc::parse(&keep_personal(&near, &mine.text())));
        let n = Model::build(&Doc::parse(&near));
        assert_eq!((m.option("vodka"), m.option("log"), m.option("hold_ms"), m.mouse_option("sensitivity")), (Some("on"), Some("on"), Some("300"), Some("1.5")));
        // The preset's own: its keys, and what it sets itself.
        assert_eq!((m.option("pressure_key"), m.mouse_option("heli_steer")), (n.option("pressure_key"), n.mouse_option("heli_steer")));
        assert_eq!(keep_personal(&near, crate::editor::default_ini()), near);
        assert!(keep_host(crate::editor::default_ini(), &mine.text()).contains("vodka = on"));
        assert_eq!(keep_host(&mine.text(), &mine.text()), mine.text());
    }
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
    fn near_preset_moves_everything_once() {
        let a = applied("near");
        let (was, m) = (Model::build(&Doc::parse(crate::editor::default_ini())), Model::build(&a.doc));
        // No action is lost, and none is on two keys that had one.
        let native = |m: &Model| {
            let mut v: Vec<String> = m.native.iter().flat_map(|n| n.words.iter().cloned()).collect();
            v.sort();
            v
        };
        assert_eq!(native(&was), native(&m));
        // Every spare key that does something is pressed by a key a player has.
        for n in m.native.iter().filter(|n| (25..=32).any(|i| n.key == format!("F{i}"))) {
            let by = m.sections.iter().any(|s| s.binds.iter().any(|b| b.words.iter().any(|w| crate::editor::model::alias_target(w).as_ref() == Some(&n.key))));
            assert!(by, "{}", n.key);
        }
        let words = |s: &str, k: &str| effective_words(&a.doc, s, k).unwrap_or_default().join(" ");
        assert_eq!((words("foot", "LAlt").as_str(), words("car", "LAlt").as_str()), ("key:F25", "key:F25 layer:switch"));
        assert!(m.native.iter().any(|n| n.key == "Q" && n.words.iter().any(|w| w == "SWITCH_CHARACTER")), "the menu's confirm is a key of its own");
        assert_eq!(words("foot", "LCtrl"), "short:key:F26 hold:key:F31");
        assert_eq!((words("foot", "V").as_str(), words("foot", "X").as_str()), ("key:F20", "tap:key:Tab"));
        assert!(m.native.iter().any(|n| n.key == "X" && n.words.iter().any(|w| w == "HUD_QUICK_SELECT_DROP_TARGET")));
        assert_eq!(effective_words(&a.doc, "wheel", "X"), Some(Vec::new()), "the wheel's X only drops");
        assert_eq!((words("motorbike", "LShift").as_str(), words("heli", "LShift").as_str()), ("pad:LS_UP", ""), "only what leaned leans");
        let pads = |t: &str| t.matches("pad:").count();
        assert_eq!(pads(&a.doc.text()), pads(crate::editor::default_ini()));
        assert_eq!(apply("near", &a.doc, &a.doc).unwrap().doc.text(), a.doc.text(), "a second time changes nothing");
        // With the sprint preset on top they don't take each other's spare key.
        let both = apply("hold_sprint", &a.doc, &a.doc).unwrap();
        assert_eq!(effective_words(&both.doc, "foot", "LShift").unwrap(), ["repeat(70-90):key:F28"]);
    }

    #[test]
    fn mbeltrao01s_keys() {
        let a = applied("mbeltrao01");
        let shared = crate::app::share::read("x", MBELTRAO01).unwrap();
        assert_eq!((shared.name.as_str(), shared.from.as_deref()), ("mbeltrao01's keys", None));
        assert!(crate::ini::same_bindings_text(&a.doc.text(), MBELTRAO01), "nothing of it is changed on the way");
        // Only keys: how the game runs and the mouse's speed stay as shipped, so as the player has them.
        let (m, def) = (Model::build(&a.doc), Model::build(&Doc::parse(crate::editor::default_ini())));
        for k in ["vodka", "log", "hold_ms", "tap_ms"] {
            assert_eq!(m.option(k), def.option(k), "{k}");
        }
        for k in ["sensitivity", "aim_sensitivity", "vehicle_sensitivity", "drone_sensitivity"] {
            assert_eq!(m.mouse_option(k), def.mouse_option(k), "{k}");
        }
        // No action of the default is gone, and there is no controller input it doesn't have.
        let native = |m: &Model| m.native.iter().flat_map(|n| n.words.iter().cloned()).collect::<std::collections::BTreeSet<_>>();
        let everywhere: Vec<String> = m.sections.iter().flat_map(|s| s.binds.iter().flat_map(|b| b.words.iter().cloned())).collect();
        let lost: Vec<String> = native(&def).difference(&native(&m)).filter(|w| !everywhere.iter().any(|x| x.ends_with(w.as_str()))).cloned().collect();
        assert!(lost.is_empty(), "{lost:?}");
        let pads = |t: &str| t.matches("= pad:").count();
        assert_eq!(pads(&a.doc.text()), pads(crate::editor::default_ini()));
        let words = |s: &str, k: &str| effective_words(&a.doc, s, k).unwrap_or_default().join(" ");
        // R sends the strikes themselves, as this player's file always had them: through F23 he couldn't
        // break doors in during robberies.
        assert!(words("foot", "R").starts_with("MELEE_ATTACK ") && !words("foot", "R").contains("key:"));
        for sec in ["motorbike", "bicycle"] {
            assert_eq!((words(sec, "LShift").as_str(), words(sec, "LCtrl").as_str()), ("pad:LS_UP", "pad:LS_DOWN"), "{sec}");
        }
    }

    #[test]
    fn near_preset_over_its_earlier_version() {
        let mut d = applied("near").doc;
        for (from, to, w) in [("Q", "F26", "SWITCH_CHARACTER"), ("Down", "F28", "DROP_WEAPON"), ("F26", "LCtrl", "DUCK")] {
            d = move_words_only(&d, from, to, &[w.into()]).unwrap().0;
        }
        for (sec, key, words) in [("common", "LAlt", "key:F25 hold:key:F26"), ("foot", "V", "short:key:F20 hold:key:F27"), ("foot", "X", "short:key:Tab hold:key:F28"), ("foot", "LCtrl", "double:key:F31")] {
            d = set_bind(&d, sec, key, words).unwrap().0;
        }
        let (again, new) = (apply("near", &d, &d).unwrap().doc, applied("near").doc);
        let on = |d: &Doc, w: &str| Model::build(d).native.iter().find(|n| n.words.iter().any(|x| x == w)).map(|n| n.key.clone());
        for w in ["SWITCH_CHARACTER", "DROP_WEAPON", "DUCK", "DIVE"] {
            assert_eq!(on(&again, w), on(&new, w), "{w}");
        }
        for (sec, key) in [("common", "LAlt"), ("foot", "V"), ("foot", "X"), ("foot", "LCtrl")] {
            assert_eq!(effective_words(&again, sec, key), effective_words(&new, sec, key), "{key}");
        }
    }

    #[test]
    fn near_preset_on_a_changed_file() {
        let mut d = Doc::parse(crate::editor::default_ini());
        d = set_option(&d, "options", "pressure_key", "").unwrap().0;
        for (sec, key, words) in [("foot", "LAlt", "key:Right hold:SWITCH_CHARACTER"), ("vehicle", "LAlt", "key:Right hold:SWITCH_CHARACTER"), ("common", "Mouse3", "key:N"), ("bicycle", "LAlt", "JUMP")] {
            d = set_bind(&d, sec, key, words).unwrap().0;
        }
        let a = apply("near", &d, &d).unwrap();
        assert_eq!(Model::build(&a.doc).option("pressure_key").unwrap_or(""), "", "off stays off");
        for sec in ["foot", "car"] {
            assert_eq!(effective_words(&a.doc, sec, "LAlt").unwrap()[0], "key:F25", "{sec}");
            assert!(effective_words(&a.doc, sec, "Mouse3").is_none(), "{sec}: the phone is native");
        }
        assert_eq!(effective_words(&a.doc, "bicycle", "LAlt").unwrap(), ["JUMP"], "another use is the player's");
    }

    #[test]
    fn hold_sprint_preset() {
        let a = applied("hold_sprint");
        assert_eq!(effective_words(&a.doc, "foot", "LShift").unwrap(), ["repeat(70-90):key:F32"]);
        let m = Model::build(&a.doc);
        let on: Vec<&str> = m.native.iter().filter(|n| n.words.iter().any(|w| w == "SPRINT")).map(|n| n.key.as_str()).collect();
        assert_eq!(on, ["F32"]);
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
