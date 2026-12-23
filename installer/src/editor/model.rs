//! What a truekeys.ini means: sections and their parents, what each key does in each player state,
//! readable labels, conflicts and missing functions. Read-only: the edits are in `ops`.
//!
//! Ported from ClearW0lf's truekeys editor (GPL-3.0-or-later, used here under GPL-3.0), updated for
//! the current default truekeys.ini and the parser's full word syntax (short:, hold:).

use std::collections::{BTreeMap, BTreeSet};

use super::doc::{Doc, Info, Parent};
use super::keys::{canon_key, is_internal_key, key_label};
use crate::i18n::{tf, tr};
use super::labels::{class_of_word, control_by_id, control_of_word, group_label, prettify, Category, CONTROLS};

/// A player state the editor shows.
#[derive(Debug)]
pub struct State {
    pub id: &'static str,
    pub label: &'static str,
    /// The sidebar group: "On foot", "Vehicles" or "Menus".
    pub group: &'static str,
    /// The sections asked first to last (each followed by its parents).
    pub sections: &'static [&'static str],
    /// Which kinds of [native] actions count as this state.
    pub classes: &'static [&'static str],
    pub note: Option<&'static str>,
    /// Menus keep the usual PC extras: no "one function, one key" warnings there.
    pub exempt: bool,
}

const fn st(
    id: &'static str,
    label: &'static str,
    group: &'static str,
    sections: &'static [&'static str],
    classes: &'static [&'static str],
    note: Option<&'static str>,
    exempt: bool,
) -> State {
    State { id, label, group, sections, classes, note, exempt }
}

pub const GROUPS: [&str; 3] = ["On foot", "Vehicles", "Menus"];

pub static STATES: &[State] = &[
    st("foot", "On foot", "On foot", &["foot"], &["foot"], Some("The base layer for aiming and parachuting too."), false),
    st("aim", "Aiming", "On foot", &["aim", "foot"], &["foot"], Some("While the aim key (right mouse) is held on foot. Keys not set here act as on foot."), false),
    st("melee", "No gun in hand", "On foot", &["melee", "foot"], &["foot"], Some("On foot while no firearm is in hand (unarmed, a melee weapon, a throwable): left click punches or swings. With a gun out it only shoots. Keys not set here act as on foot."), false),
    st("wheel", "Weapon wheel", "On foot", &["wheel"], &["wheel"], Some("While the weapon wheel key is held."), false),
    st("parachute", "Parachute", "On foot", &["foot"], &["parachute"], Some("Movement comes from the on-foot section; the parachute actions are native keys."), false),
    st("lockpick", "Lockpicking", "On foot", &["foot"], &["lockpick"], Some("Minigames: W A S D is the left stick and the mouse the right one."), false),
    st("pool_cue", "Pool: aiming the cue", "On foot", &["pool_cue", "foot"], &["foot"], Some("At the pool table while adjusting the cue: the mouse moves the point it hits."), false),
    st("pool_ball", "Pool: placing the ball", "On foot", &["pool_ball", "foot"], &["foot"], Some("At the pool table while placing the cue ball: W A S D move it."), false),
    st("fly", "As a fly", "On foot", &["fly", "foot"], &["foot"], Some("In the mission that turns you into a fly: the mouse turns it, these keys are its speed and height."), false),
    st("phone_camera", "Phone camera", "On foot", &["phone_camera", "foot"], &["foot"], Some("While the phone's camera is open. The wheel zooms, with what it has in Menus."), false),
    st("car", "Car", "Vehicles", &["car"], &["vehicle"], None, false),
    st("motorbike", "Motorbike", "Vehicles", &["motorbike"], &["vehicle"], None, false),
    st("bicycle", "Bicycle", "Vehicles", &["bicycle"], &["vehicle", "bicycle"], None, false),
    st("boat", "Boat", "Vehicles", &["boat"], &["vehicle", "boat"], None, false),
    st("heli", "Helicopter", "Vehicles", &["heli"], &["vehicle", "air"], None, false),
    st("drone", "Drone", "Vehicles", &["drone", "heli"], &["vehicle", "air"], Some("While you fly a mission's drone: the mouse turns it, these keys are its speed and height."), false),
    st("plane", "Plane", "Vehicles", &["plane"], &["vehicle", "air"], None, false),
    st("passenger", "Passenger", "Vehicles", &["passenger"], &["vehicle"], None, false),
    st("radio", "Radio menu", "Vehicles", &["radio"], &["wheel"], Some("While the vehicle / radio menu is open; keys not set here keep driving."), false),
    st("radio_tabs", "Radio rail", "Vehicles", &["radio_tabs", "radio"], &["wheel"], Some("In the radio menu with right mouse held: the wheel moves the left rail."), false),
    st("radio_episodes", "Radio episodes", "Vehicles", &["radio_episodes", "radio"], &["wheel"], Some("The radio's On Demand episode list."), false),
    st("talk", "Talking", "Vehicles", &["talk", "car"], &["vehicle"], Some("While Y is held in a vehicle next to someone: greet or taunt them."), false),
    st("switch", "Switching character", "Vehicles", &["switch", "car"], &["vehicle"], Some("While the character menu's key is held in a vehicle. Q confirms; keys not set here act as in the car."), false),
    st("menu", "Menus", "Menus", &["menu"], &["menu"], Some("Pause menu, cutscenes, shops. These keep the usual PC extras (Esc, Backspace, right click = back)."), true),
    st("map", "Map", "Menus", &["map", "menu"], &["menu"], Some("While the world map is open; keys not set here fall through to the menus."), true),
];

pub fn state(id: &str) -> Option<&'static State> {
    STATES.iter().find(|s| s.id == id)
}

/// The kind a section's own lines count as, when their actions don't say.
fn section_default_class(name: &str, chain: &[String]) -> &'static str {
    if name == "common" {
        "*"
    } else if chain.iter().any(|c| c == "vehicle") || name == "vehicle" {
        "vehicle"
    } else if name == "menu" || name == "map" {
        "menu"
    } else if matches!(name, "wheel" | "radio" | "radio_episodes" | "radio_tabs" | "talk") {
        "wheel"
    } else {
        "foot"
    }
}

// ---------- words ----------

/// A word without its timing / toggle prefixes (`toggle:`, `tap:`, `tap(a-b):`, `short:`,
/// `short(a-b):`, `hold:`, `double:`, `repeat(a-b):`).
pub fn strip_timing(word: &str) -> &str {
    let mut w = word;
    loop {
        if let Some(r) = w.strip_prefix("toggle:").or_else(|| w.strip_prefix("tap:")).or_else(|| w.strip_prefix("short:")).or_else(|| w.strip_prefix("hold:")).or_else(|| w.strip_prefix("double:")) {
            w = r;
        } else if let Some(r) = w.strip_prefix("tap(").or_else(|| w.strip_prefix("short(")).or_else(|| w.strip_prefix("repeat(")).and_then(|r| r.split_once("):").map(|x| x.1)) {
            w = r;
        } else {
            return w;
        }
    }
}

/// The action of a word: no INPUT_, no *value, no prefix; None for key:, pad:, layer:, weapon:,
/// level: and @groups.
pub fn action_of(word: &str) -> Option<String> {
    let w = strip_timing(word);
    if ["key:", "pad:", "layer:", "weapon:", "level:", "@"].iter().any(|p| w.starts_with(p)) {
        return None;
    }
    let w = w.split('*').next().unwrap_or("");
    let w = w.strip_prefix("INPUT_").unwrap_or(w);
    Some(w.to_ascii_uppercase())
}

/// The key a `key:` word presses (canonical), if it is one.
pub fn alias_target(word: &str) -> Option<String> {
    strip_timing(word).strip_prefix("key:").and_then(canon_key)
}

const PAD: &[&str] = &[
    "A", "B", "X", "Y", "LB", "RB", "LS", "RS", "UP", "DOWN", "LEFT", "RIGHT", "MENU", "VIEW", "LT", "RT", "LS_UP", "LS_DOWN", "LS_LEFT", "LS_RIGHT", "RS_UP",
    "RS_DOWN", "RS_LEFT", "RS_RIGHT",
];

/// Why the game would skip this word (it skips just the word), as the parser in
/// crates/controls/src/config.rs words it; None when it is fine.
pub fn check_word(word: &str, groups: &BTreeMap<String, Group>) -> Option<String> {
    let combines = |w: &str| w.starts_with("tap") || w.starts_with("short") || w.starts_with("hold:") || w.starts_with("toggle:") || w.starts_with("repeat(") || w.starts_with("double:");
    if let Some(w) = word.strip_prefix("toggle:") {
        if combines(w) {
            return Some(tf("toggle: does not combine with tap:/short:/hold: ({})", &[&word]));
        }
        return check_word(w, groups);
    }
    if let Some(w) = word.strip_prefix("double:") {
        if combines(w) || ["pad:", "weapon:", "layer:", "level:"].iter().any(|p| w.starts_with(p)) {
            return Some(tf("double: takes plain actions and key: only ({})", &[&word]));
        }
        return check_word(w, groups);
    }
    if let Some(step) = word.strip_prefix("level:") {
        let ok = step.trim_start_matches('+').parse::<f32>().ok().is_some_and(|d| d.is_finite() && d != 0.0 && d.abs() <= 1.0);
        return (!ok).then(|| tf("bad level step in {} (level:+0.05 or level:-0.05)", &[&word]));
    }
    if let Some(w) = word.strip_prefix("weapon:") {
        let ok = matches!(w.to_ascii_lowercase().as_str(), "next" | "prev") || w.parse::<u8>().is_ok_and(|n| (1..=9).contains(&n));
        return (!ok).then(|| tf("bad weapon target {} (weapon:1 to weapon:9, weapon:next, weapon:prev)", &[&word]));
    }
    if let Some(name) = word.strip_prefix("layer:") {
        let ok = !name.is_empty() && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-');
        return (!ok).then(|| tf("bad layer name in {}", &[&word]));
    }
    if let Some((times, w)) = word.strip_prefix("repeat(").and_then(|r| r.split_once("):")) {
        let ms = |t: &str| t.trim().parse::<u32>().is_ok_and(|t| (1..=10_000).contains(&t));
        if !times.split_once('-').is_some_and(|(a, b)| ms(a) && ms(b)) {
            return Some(tf("bad repeat times in {} (repeat(on-off): in ms, both above 0)", &[&word]));
        }
        if combines(w) {
            return Some(tf("repeat: does not combine with tap:/short:/hold:/toggle: ({})", &[&word]));
        }
        if ["pad:", "weapon:", "layer:", "level:"].iter().any(|p| w.starts_with(p)) {
            return Some(tf("repeat: takes actions and key: only ({})", &[&word]));
        }
        return check_word(w, groups);
    }
    let window = |times: &str, kind: &str| -> Option<String> {
        let bad = || Some(tf("bad {} times in {} ({}(from-to): in ms, from < to)", &[&kind, &word, &kind]));
        let Some((a, b)) = times.split_once('-') else { return bad() };
        match (a.trim().parse::<u32>(), b.trim().parse::<u32>()) {
            (Ok(a), Ok(b)) if a < b => None,
            _ => bad(),
        }
    };
    let w = if let Some(w) = word.strip_prefix("tap:").or_else(|| word.strip_prefix("short:")) {
        w
    } else if let Some((t, w)) = word.strip_prefix("tap(").and_then(|r| r.split_once("):")) {
        if let Some(e) = window(t, "tap") {
            return Some(e);
        }
        w
    } else if let Some((t, w)) = word.strip_prefix("short(").and_then(|r| r.split_once("):")) {
        if let Some(e) = window(t, "short") {
            return Some(e);
        }
        w
    } else if let Some(w) = word.strip_prefix("hold:") {
        if combines(w) {
            return Some(tf("hold: does not combine with tap:/short:/toggle: ({})", &[&word]));
        }
        w
    } else {
        word
    };
    if let Some(g) = w.strip_prefix('@') {
        return (!groups.contains_key(&g.to_ascii_uppercase())).then(|| tf("unknown group @{}", &[&g]));
    }
    if let Some(k) = w.strip_prefix("key:") {
        return canon_key(k).is_none().then(|| tf("unknown key {}", &[&k]));
    }
    if let Some(p) = w.strip_prefix("pad:") {
        return (!PAD.iter().any(|x| x.eq_ignore_ascii_case(p))).then(|| tf("unknown pad input {}", &[&p]));
    }
    let name = match w.split_once('*') {
        Some((n, "level")) => n,
        Some((n, v)) => {
            if v.parse::<f32>().is_err() {
                return Some(tf("bad value in {}", &[&word]));
            }
            n
        }
        None => w,
    };
    let name = name.strip_prefix("INPUT_").unwrap_or(name);
    if name.is_empty() || !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') {
        return Some(tf("bad action name {}", &[&word]));
    }
    unknown_action(name).then(|| tf("unknown action {}", &[&name]))
}

/// A name the game's action table doesn't have (`ID_<hex>` is any index).
fn unknown_action(name: &str) -> bool {
    let name = name.strip_prefix("INPUT_").unwrap_or(name);
    let by_index = name.get(..3).is_some_and(|p| p.eq_ignore_ascii_case("ID_")) && name.get(3..).is_some_and(|h| u16::from_str_radix(h, 16).is_ok());
    !by_index && super::actions::find(name).is_none()
}

// ---------- the model ----------

/// A `[groups]` line.
#[derive(Clone, Debug)]
pub struct Group {
    pub idx: usize,
    pub words: Vec<String>,
}

/// A binding line in a section.
#[derive(Clone, Debug)]
pub struct SectionBind {
    pub idx: usize,
    pub key: String,
    pub words: Vec<String>,
    pub value: String,
    pub comment: String,
}

/// A section (its lines from every place it appears in the file).
#[derive(Clone, Debug)]
pub struct Section {
    pub name: String,
    pub parent: Parent,
    pub binds: Vec<SectionBind>,
    pub header: usize,
}

/// A `[native]` line.
#[derive(Clone, Debug)]
pub struct NativeBind {
    pub idx: usize,
    pub key: String,
    pub words: Vec<String>,
    /// The kind its plain actions count as (from the heading comment above it).
    pub ctx: &'static str,
    /// Inside the `>>> generated` block: the button's other actions, not a function of its own.
    pub generated: bool,
    pub comment: String,
}

/// An `[options]` or `[mouse]` value.
#[derive(Clone, Debug)]
pub struct OptionLine {
    pub idx: usize,
    pub value: String,
}

#[derive(Clone, Debug)]
pub struct Model {
    pub sections: Vec<Section>,
    pub native: Vec<NativeBind>,
    pub options: BTreeMap<String, OptionLine>,
    pub mouse: BTreeMap<String, OptionLine>,
    /// By upper-case name without the `@`.
    pub groups: BTreeMap<String, Group>,
    /// (line, readable problem).
    pub issues: Vec<(usize, String)>,
    pub keys_seen: BTreeSet<String>,
}

/// A heading comment in [native]: the kind the lines below it are for.
fn native_heading(text: &str) -> Option<&'static str> {
    let t = text.trim_start_matches('#').trim().to_ascii_lowercase();
    match t.as_str() {
        "on foot" | "foot" => return Some("foot"),
        "in vehicles" | "vehicle" => return Some("vehicle"),
        "menu" => return Some("menu"),
        "wheel" => return Some("wheel"),
        _ => {}
    }
    let after = t.strip_prefix("menus").or_else(|| t.strip_prefix("menu"))?;
    (after.starts_with(',') || after.starts_with(" and")).then_some("menu")
}

impl Model {
    pub fn build(doc: &Doc) -> Model {
        let mut m = Model {
            sections: Vec::new(),
            native: Vec::new(),
            options: BTreeMap::new(),
            mouse: BTreeMap::new(),
            groups: BTreeMap::new(),
            issues: Vec::new(),
            keys_seen: BTreeSet::new(),
        };
        let secs = doc.sections();
        // groups first: they may be used above their definition
        for s in secs.iter().filter(|s| s.name == "groups") {
            for i in s.start..s.end {
                if let Info::Bind(b) = &doc.lines[i].info {
                    m.groups.insert(b.key.trim_start_matches('@').to_ascii_uppercase(), Group { idx: i, words: b.words.clone() });
                }
            }
        }
        let first = secs.first().map_or(doc.lines.len(), |s| s.header);
        for (i, l) in doc.lines[..first].iter().enumerate() {
            if matches!(l.info, Info::Bind(_) | Info::Other(_)) {
                m.issues.push((i, tf("line {}: binding outside a section (the game skips this line)", &[&(i + 1)])));
            }
        }
        let mut generated = false;
        for s in &secs {
            if s.name == "groups" {
                for i in s.start..s.end {
                    if let Info::Bind(b) = &doc.lines[i].info {
                        for w in &b.words {
                            if let Some(e) = check_word(w, &m.groups) {
                                m.issues.push((i, tf("line {}: {} (the game skips this word)", &[&(i + 1), &e])));
                            }
                        }
                    }
                }
                continue;
            }
            let mut ctx = "foot";
            let mut prev_comment = false;
            for i in s.start..s.end {
                let info = &doc.lines[i].info;
                if let Info::Comment(text) = info {
                    if s.name == "native" {
                        let low = text.to_ascii_lowercase();
                        if low.contains(">>>") && low.contains("generated") {
                            generated = true;
                        } else if low.contains("<<<") && low.contains("generated") {
                            generated = false;
                        } else if let Some(h) = native_heading(text) {
                            ctx = h;
                        } else if !prev_comment {
                            // a new note after some lines (F16, F21, ...): back to on foot
                            ctx = "foot";
                        }
                    }
                    prev_comment = true;
                    continue;
                }
                prev_comment = false;
                let b = match info {
                    Info::Other(_) => {
                        m.issues.push((i, tf("line {}: not a “key = action” line (the game skips it)", &[&(i + 1)])));
                        continue;
                    }
                    Info::Bind(b) => b,
                    _ => continue,
                };
                if s.name == "options" {
                    m.options.insert(b.key.clone(), OptionLine { idx: i, value: b.value.clone() });
                    continue;
                }
                if s.name == "mouse" {
                    m.mouse.insert(b.key.clone(), OptionLine { idx: i, value: b.value.clone() });
                    continue;
                }
                let Some(key) = canon_key(&b.key) else {
                    m.issues.push((i, tf("line {}: unknown key “{}” (the game skips this line)", &[&(i + 1), &b.key])));
                    continue;
                };
                m.keys_seen.insert(key.clone());
                if s.name == "native" {
                    // the parser takes any word here; an unknown one just isn't in the game's table
                    for w in &b.words {
                        if unknown_action(w) {
                            m.issues.push((i, tf("line {}: unknown action {} (the game skips this word)", &[&(i + 1), w])));
                        }
                    }
                    m.native.push(NativeBind { idx: i, key, words: b.words.clone(), ctx, generated, comment: b.comment.clone() });
                    continue;
                }
                for w in &b.words {
                    if let Some(e) = check_word(w, &m.groups) {
                        m.issues.push((i, tf("line {}: {} (the game skips this word)", &[&(i + 1), &e])));
                    }
                }
                let sec = m.section_mut_or_new(&s.name, &s.parent, s.header);
                sec.binds.push(SectionBind { idx: i, key, words: b.words.clone(), value: b.value.clone(), comment: b.comment.clone() });
            }
            if !matches!(s.name.as_str(), "options" | "mouse" | "native") {
                m.section_mut_or_new(&s.name, &s.parent, s.header).parent = s.parent.clone();
            }
        }
        // a parent named explicitly must exist
        for s in &m.sections {
            if let Parent::Named(p) = &s.parent {
                if !m.sections.iter().any(|o| &o.name == p) {
                    m.issues.push((s.header, tf("line {}: [{}]: parent [{}] does not exist", &[&(s.header + 1), &s.name, p])));
                }
            }
        }
        m
    }

    fn section_mut_or_new(&mut self, name: &str, parent: &Parent, header: usize) -> &mut Section {
        if let Some(i) = self.sections.iter().position(|s| s.name == name) {
            return &mut self.sections[i];
        }
        self.sections.push(Section { name: name.to_string(), parent: parent.clone(), binds: Vec::new(), header });
        self.sections.last_mut().unwrap()
    }

    pub fn section(&self, name: &str) -> Option<&Section> {
        self.sections.iter().find(|s| s.name == name)
    }

    pub fn option(&self, key: &str) -> Option<&str> {
        self.options.get(key).map(|o| o.value.as_str())
    }

    pub fn mouse_option(&self, key: &str) -> Option<&str> {
        self.mouse.get(key).map(|o| o.value.as_str())
    }

    /// `[name, parent, grandparent, ...]`: no parent named means [common], `-` none.
    pub fn chain_of(&self, name: &str) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let mut cur = Some(name.to_string());
        while let Some(c) = cur {
            if out.contains(&c) || out.len() >= 12 {
                break;
            }
            out.push(c.clone());
            let Some(s) = self.section(&c) else { break };
            cur = match &s.parent {
                Parent::Default => (c != "common").then(|| "common".to_string()),
                Parent::None => None,
                Parent::Named(p) => Some(p.clone()),
            };
        }
        out
    }

    /// Whether a parent of `section` binds `key` (so removing the line would let it answer).
    pub fn parent_binds(&self, section: &str, key: &str) -> bool {
        self.chain_of(section).iter().skip(1).any(|p| self.section(p).is_some_and(|s| s.binds.iter().any(|b| b.key == key)))
    }

    /// @groups expanded (recursively) into plain words, to classify a line.
    pub fn expand_words(&self, words: &[String]) -> Vec<String> {
        let mut out = Vec::new();
        self.expand_into(words, 0, &mut out);
        out
    }

    fn expand_into(&self, words: &[String], depth: usize, out: &mut Vec<String>) {
        for w in words {
            let bare = strip_timing(w);
            if let (Some(g), true) = (bare.strip_prefix('@'), depth < 4) {
                if let Some(g) = self.groups.get(&g.to_ascii_uppercase()) {
                    self.expand_into(&g.words, depth + 1, out);
                }
            } else {
                out.push(w.clone());
            }
        }
    }
}

// ---------- what a key does ----------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Src {
    Native,
    Section,
    /// A key truekeys itself watches, from [options] (`aim_key`, `pressure_key`).
    Option,
}

/// The [options] keys truekeys watches itself: (option, label, what it does, a state it counts in).
pub static KEY_OPTIONS: &[(&str, &str, &str)] = &[
    ("aim_key", "Aim layer", "Held on foot, the Aiming keys come in front of the on-foot ones. Aiming itself is the game's AIM action (on right mouse by default)."),
    ("pressure_key", "Pressure meter", "Tap it to open the trigger pressure meter, then move the mouse up / down (the throttle in vehicles, how hard minigame triggers press); tap again to close. Or hold it to adjust only while held."),
];

/// Whether a key option counts in a state: the aim key on foot only, the meter everywhere but menus.
pub fn key_option_in(option: &str, state: &State) -> bool {
    match option {
        "aim_key" => state.classes.contains(&"foot"),
        _ => !state.classes.contains(&"menu"),
    }
}

/// One function a key has in a state.
#[derive(Clone, Debug)]
pub struct Control {
    /// `n:<control id>`, `n:line:<idx>` or `s:<section>:<words>`.
    pub id: String,
    pub label: String,
    pub cat: Category,
    pub src: Src,
    pub words: Vec<String>,
    /// The lines it comes from.
    pub lines: Vec<usize>,
    /// For a section line: its section.
    pub section: Option<String>,
    /// From a parent section, not the state's own.
    pub inherited: bool,
    /// `Key =`: nothing here (the parent isn't asked).
    pub blocked: bool,
    /// Only the button's other actions (the generated block).
    pub generated: bool,
    /// Every word is `key:`.
    pub alias: bool,
    /// Every word is `key:` to an internal key (F13-F32).
    pub internal_alias: bool,
    /// A named control from the table.
    pub curated: bool,
    pub comment: String,
}

/// A line of a later section that an earlier one hides.
#[derive(Clone, Debug)]
pub struct Override {
    pub section: String,
    pub line: usize,
    pub words: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct Slot {
    pub controls: Vec<Control>,
    pub overrides: Vec<Override>,
}

/// What every key does in a state.
#[derive(Clone, Debug)]
pub struct View {
    pub state: &'static State,
    pub keys: BTreeMap<String, Slot>,
    /// The sections asked, in order.
    pub order: Vec<String>,
}

fn class_in(word: &str, ctx: &'static str) -> &'static str {
    class_of_word(word).unwrap_or(ctx)
}

/// A [native] line's words split into controls: named ones by the words they claim, the rest as
/// one control for "the rest of this line". Only the words that count in `classes`.
fn native_parts(nb: &NativeBind, classes: &[&str]) -> Vec<(String, Option<&'static super::labels::ControlDef>, Vec<String>)> {
    let mut out: Vec<(String, Option<&'static super::labels::ControlDef>, Vec<String>)> = Vec::new();
    for w in &nb.words {
        let Some(name) = action_of(w) else { continue };
        if !classes.contains(&class_in(&name, nb.ctx)) {
            continue;
        }
        let def = control_of_word(&name);
        let id = def.map_or_else(|| format!("n:line:{}", nb.idx), |d| format!("n:{}", d.id));
        match out.iter_mut().find(|p| p.0 == id) {
            Some(p) => p.2.push(w.clone()),
            None => out.push((id, def, vec![w.clone()])),
        }
    }
    out
}

pub fn category_of_word(a: &str) -> Category {
    match class_of_word(a) {
        Some("menu" | "wheel") => return Category::Menu,
        Some(_) => return Category::Vehicle,
        None => {}
    }
    let has = |ps: &[&str]| ps.iter().any(|p| a.contains(p));
    if ["MOVE", "SPRINT", "JUMP", "DUCK", "DIVE", "CLIMB", "COVER"].iter().any(|p| a.starts_with(p)) {
        Category::Move
    } else if has(&["ATTACK", "AIM", "WEAPON", "RELOAD", "THROW", "MELEE", "FIRE"]) {
        Category::Combat
    } else if has(&["CAMERA", "LOOK", "RADAR", "HUD", "PING", "ZOOM"]) {
        Category::Camera
    } else {
        Category::Action
    }
}

/// The named control a key's [native] lines carry in a state (for an alias's label), if any.
fn native_control_on(model: &Model, key: &str, classes: &[&str]) -> Option<(String, Category)> {
    model.native.iter().filter(|n| n.key == key && !n.generated).flat_map(|n| native_parts(n, classes)).find_map(|p| p.1.map(|d| (d.label_for(&p.2), d.cat)))
}

/// A short readable label and category for `key`'s section line.
pub fn describe_section(model: &Model, key: &str, words: &[String], state: Option<&State>) -> (String, Category) {
    if words.is_empty() {
        return (tr("Unbound here").into(), Category::Other);
    }
    let first = strip_timing(&words[0]);
    if let Some((l, c)) = group_label(first) {
        return (l.into(), c);
    }
    // layers
    if let Some(layer) = words.iter().find_map(|w| strip_timing(w).strip_prefix("layer:")) {
        let label = match layer.to_ascii_lowercase().as_str() {
            "radio" => tr("Radio menu").to_string(),
            "talk" => tr("Talk to the person (hold)").to_string(),
            "radio_tabs" => tr("Radio rail (hold)").to_string(),
            "radio_episodes" => tr("Radio episodes").to_string(),
            "switch" => tr("Switch character (hold)").to_string(),
            l => tf("{} layer", &[&prettify(l)]),
        };
        return (label, Category::Vehicle);
    }
    // aliases: what the keys they press do
    let targets: Vec<String> = words.iter().filter_map(|w| alias_target(w)).collect();
    if state.is_some_and(|s| s.id == "phone_camera") && targets.iter().any(|t| t == "F13") {
        return (tr("Light on / off").into(), Category::Other);
    }
    if first.starts_with("key:") && !targets.is_empty() {
        let classes: &[&str] = state.map_or(&["foot", "vehicle", "menu", "wheel"], |s| s.classes);
        let mut labels: Vec<String> = Vec::new();
        let mut cat = Category::Other;
        for t in &targets {
            let mut def = native_control_on(model, t, classes);
            if def.is_none() && is_internal_key(t) {
                // A hidden key (F13-F32) is only a slot: say what it does, whatever kind it is.
                def = native_control_on(model, t, &["foot", "vehicle", "boat", "air", "bicycle", "menu", "wheel", "parachute", "lockpick"]);
            }
            let first_action = || {
                model
                    .native
                    .iter()
                    .filter(|n| n.key == *t)
                    .find_map(|n| n.words.iter().find_map(|w| action_of(w)))
                    // A hidden key with no [native] line holds a layer: the line's own actions say more.
                    .or_else(|| words.iter().find_map(|w| action_of(w)))
            };
            let label = match (&def, is_internal_key(t)) {
                (Some((l, _)), true) => l.clone(),
                // `G = key:G ...`: the key keeps its own job.
                (Some((l, _)), false) if t == key => l.clone(),
                (Some((l, _)), false) => tf("Acts as {} ({})", &[&key_label(t), l]),
                (None, true) => first_action().map_or_else(|| tf("Acts as {}", &[&key_label(t)]), |a| prettify(&a)),
                (None, false) => tf("Acts as {}", &[&key_label(t)]),
            };
            if let (Some(d), Category::Other) = (def, cat) {
                cat = d.1;
            }
            if !labels.contains(&label) {
                labels.push(label);
            }
        }
        return (labels.join(" / "), cat);
    }
    if let Some(p) = first.strip_prefix("pad:") {
        return (pad_label(p), Category::Vehicle);
    }
    if let Some(wp) = first.strip_prefix("weapon:") {
        let l = match wp {
            "next" => tr("Next weapon").to_string(),
            "prev" => tr("Previous weapon").to_string(),
            n => tf("Weapon slot {}", &[&n]),
        };
        return (l, Category::Combat);
    }
    let acts: Vec<String> = words.iter().filter_map(|w| action_of(w)).collect();
    let act = acts
        .iter()
        .find(|a| !["LOCKPICK_", "MINIGAME_", "SCRIPT_", "ID_"].iter().any(|p| a.starts_with(p)))
        .or_else(|| acts.first())
        .cloned();
    let Some(act) = act else { return (tr("Binding").into(), Category::Other) };
    let cat = category_of_word(&act);
    let cat = control_of_word(&act).map_or(cat, |d| d.cat);
    (prettify(&act), cat)
}

/// Where a row's action is written, which decides how it is removed or moved.
#[derive(Clone, Debug, PartialEq)]
pub enum RowSrc {
    /// The key's own [native] line.
    Native,
    /// Words of the key's line in `section` (several when the same action comes by two timings).
    Line { section: String, inherited: bool, words: Vec<String> },
    /// A hidden key's [native] line, which the key's line presses (`key:F22`).
    Hidden { key: String },
    /// An [options] key (`aim_key`, `pressure_key`).
    Option { name: String },
}

#[derive(Clone, Debug, PartialEq)]
pub enum RowKind {
    /// One game action (catalogue name).
    Action(String),
    /// A `@group`: its readable name and the game actions in it.
    Group { word: String, label: String, members: Vec<String> },
    /// The controller button's other actions on a [native] key (read only, shown folded).
    Also(Vec<String>),
    /// A truekeys word that is not a game action (a layer, a weapon step, another key).
    Note(String),
    /// `Key =`: nothing here, the parent sections aren't asked.
    Blocked,
}

/// One thing a key does in a state: a row of the key panel.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub kind: RowKind,
    pub src: RowSrc,
    /// When it fires: "", "short press (0-80 ms)", "hold", "tap or hold" ...
    pub when: String,
    /// Which way of pressing the key fires it.
    pub press: Press,
    pub cat: Category,
}

/// The four ways a key can be pressed, each with its own actions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Press {
    /// As soon as it goes down.
    Down,
    /// Let go before the hold time.
    Short,
    /// Held past the hold time.
    Hold,
    /// The second of two quick presses.
    Double,
}

impl Press {
    pub const ALL: [Press; 4] = [Press::Down, Press::Short, Press::Hold, Press::Double];

    pub fn of(word: &str) -> Press {
        if word.starts_with("short:") || word.starts_with("short(") {
            Press::Short
        } else if word.starts_with("hold:") {
            Press::Hold
        } else if word.starts_with("double:") {
            Press::Double
        } else {
            Press::Down
        }
    }

    /// What truekeys.ini writes before the action.
    pub fn prefix(self) -> &'static str {
        match self {
            Press::Down => "",
            Press::Short => "short:",
            Press::Hold => "hold:",
            Press::Double => "double:",
        }
    }

    pub fn name(self) -> &'static str {
        tr(match self {
            Press::Down => "On press",
            Press::Short => "Tap",
            Press::Hold => "Hold",
            Press::Double => "Double tap",
        })
    }

    /// One line on when it fires.
    pub fn about(self) -> &'static str {
        tr(match self {
            Press::Down => "At once, as soon as you press the key",
            Press::Short => "Press and let go quickly",
            Press::Hold => "Keep the key pressed for a moment",
            Press::Double => "Two quick presses, one after the other",
        })
    }
}

/// "short(0-80):key:F21" -> "short press (0-80 ms)".
fn timing_of(word: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut w = word;
    loop {
        let (name, rest) = if let Some(r) = w.strip_prefix("toggle:") {
            (tr("toggle").to_string(), r)
        } else if let Some(r) = w.strip_prefix("tap:") {
            (tr("tap").to_string(), r)
        } else if let Some(r) = w.strip_prefix("short:") {
            (tr("short press").to_string(), r)
        } else if let Some(r) = w.strip_prefix("hold:") {
            (tr("hold").to_string(), r)
        } else if let Some(r) = w.strip_prefix("double:") {
            (tr("double press").to_string(), r)
        } else if let Some((kind, r)) = w.strip_prefix("tap(").map(|r| ("tap", r)).or_else(|| w.strip_prefix("short(").map(|r| ("short press", r))).or_else(|| w.strip_prefix("repeat(").map(|r| ("repeated", r))) {
            match r.split_once("):") {
                Some((ms, rest)) => (format!("{} ({ms} ms)", tr(kind)), rest),
                None => break,
            }
        } else {
            break;
        };
        parts.push(name);
        w = rest;
    }
    parts.join(", ")
}

fn pad_label(p: &str) -> String {
    match p.to_ascii_uppercase().as_str() {
        "LS_UP" => tr("Lean forward (stick up)").to_string(),
        "LS_DOWN" => tr("Lean back (stick down)").to_string(),
        "LS_LEFT" => tr("Stick left").to_string(),
        "LS_RIGHT" => tr("Stick right").to_string(),
        _ => tf("Controller input {}", &[&p]),
    }
}

/// What a truekeys word that is not a game action does.
fn note_of(word: &str) -> Option<String> {
    let w = strip_timing(word);
    if let Some(l) = w.strip_prefix("layer:") {
        return Some(match l {
            "radio" => tr("Radio menu").to_string(),
            "talk" => tr("Talk to the person (hold)").to_string(),
            "radio_tabs" => tr("Radio rail (hold)").to_string(),
            "radio_episodes" => tr("Radio episodes").to_string(),
            "switch" => tr("Switch character (hold)").to_string(),
            _ => tf("{} layer", &[&prettify(l)]),
        });
    }
    if let Some(p) = w.strip_prefix("weapon:") {
        return Some(match p {
            "next" => tr("Next weapon").to_string(),
            "prev" => tr("Previous weapon").to_string(),
            n => tf("Weapon slot {}", &[&n]),
        });
    }
    if let Some(p) = w.strip_prefix("pad:") {
        return Some(pad_label(p));
    }
    if let Some(l) = w.strip_prefix("level:") {
        return Some(tf("Pressure level {}", &[&l]));
    }
    None
}

impl Row {
    /// It only presses another key.
    pub fn stands_in(&self) -> bool {
        matches!(&self.src, RowSrc::Line { words, .. } if matches!(self.kind, RowKind::Note(_)) && words.iter().any(|w| alias_target(w).is_some()))
    }
}

/// The one function a keycap names: what happens on press before taps and holds, a function before
/// "acts as another key", this situation's actions before those of others that share the line, the game's own key before the lines that share it.
pub fn headline<'a>(state: &State, rows: &'a [Row]) -> Option<&'a Row> {
    rows.iter().filter(|r| r.kind != RowKind::Blocked).min_by_key(|r| {
        let press = Press::ALL.iter().position(|p| *p == r.press);
        let src = match r.src {
            RowSrc::Native => 0,
            RowSrc::Line { .. } | RowSrc::Option { .. } => 1,
            RowSrc::Hidden { .. } => 2,
        };
        let elsewhere = matches!(&r.kind, RowKind::Action(a) if !state.classes.contains(&super::labels::class_of_word(a).unwrap_or("foot")));
        (press, r.stands_in(), elsewhere, src)
    })
}

/// Every action some key does in a view, whichever way it is pressed.
pub fn bound_actions(model: &Model, view: &View) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for slot in view.keys.iter().filter(|(k, _)| !is_internal_key(k)).map(|(_, s)| s) {
        for r in key_rows(model, slot) {
            match r.kind {
                RowKind::Action(a) => {
                    out.insert(a);
                }
                RowKind::Also(m) | RowKind::Group { members: m, .. } => out.extend(m),
                _ => {}
            }
        }
    }
    out
}

/// A key's rows in two: what it is for, and the extras. The game puts one button's actions for
/// minigames, missions and other vehicles on the same key; those are the extras, one row per action.
/// Every line of the person's own counts as what the key is for.
pub fn split_extras(state: &State, key: &str, rows: Vec<Row>) -> (Vec<Row>, Vec<Row>) {
    let native: Vec<String> = rows.iter().filter(|r| r.src == RowSrc::Native).filter_map(|r| if let RowKind::Action(a) = &r.kind { Some(a.clone()) } else { None }).collect();
    let here = |w: &str| super::labels::class_of_word(w).is_none_or(|c| state.classes.contains(&c));
    // Of the actions that make one control, the first that counts here stands for it.
    let stands = |a: &str| super::labels::control_of_word(a).is_some_and(|c| c.words.iter().find(|w| here(w) && native.iter().any(|n| n == *w)).is_some_and(|w| *w == a));
    let (mut main, mut extra): (Vec<Row>, Vec<Row>) = (Vec::new(), Vec::new());
    // A spare key (F13 up) whose actions are only a button's others was put here for one of them: the
    // quick item where it has it, else the first.
    let lead = |r: &Row, members: &[String]| {
        let own = rows.iter().any(|o| matches!(o.kind, RowKind::Action(_)) && o.src == r.src);
        (matches!(r.src, RowSrc::Hidden { .. }) && !own).then(|| members.iter().position(|a| a == "QUICK_USE_ITEM").unwrap_or(0))
    };
    for r in &rows {
        let r = r.clone();
        match &r.kind {
            RowKind::Also(members) => {
                let first = lead(&r, members);
                for (i, a) in members.iter().enumerate() {
                    let row = Row { kind: RowKind::Action(a.clone()), ..r.clone() };
                    if Some(i) == first { main.push(row) } else { extra.push(row) }
                }
            }
            // A menu's action outside the menus, on a key it shares.
            RowKind::Action(a) if matches!(r.src, RowSrc::Hidden { .. }) && super::labels::class_of_word(a) == Some("menu") && !here(a) => extra.push(r),
            RowKind::Action(a) if r.src == RowSrc::Native && !stands(a) => extra.push(r),
            // "H acts as H": the line lets the game's own H through. Nothing to say.
            RowKind::Note(_) if matches!(&r.src, RowSrc::Line { words, .. } if words.iter().all(|w| alias_target(w).as_deref() == Some(key))) => extra.push(r),
            _ => main.push(r),
        }
    }
    // A key with nothing but extras: its first action is what it is for.
    if main.is_empty() {
        if let Some(i) = extra.iter().position(|r| matches!(&r.kind, RowKind::Action(a) if here(a) && super::actions::find(a).is_none_or(|i| i.usable()))) {
            main.push(extra.remove(i));
        }
    }
    (main, extra)
}

/// Everything a key does in a state, one row per game action (a @group and the controller button's
/// other actions as one row each), in file order, the state's own lines first.
pub fn key_rows(model: &Model, slot: &Slot) -> Vec<Row> {
    let mut out: Vec<Row> = Vec::new();
    let cat_of = |a: &str| super::actions::find(a).map_or_else(|| category_of_word(a), |i| i.cat);
    // The same action by the same route twice (a short press and a hold of F22): one row.
    fn push(out: &mut Vec<Row>, r: Row) {
        if let Some(o) = out.iter_mut().find(|o| o.kind == r.kind && std::mem::discriminant(&o.src) == std::mem::discriminant(&r.src) && same_route(&o.src, &r.src)) {
            if o.press != r.press {
                o.press = Press::Down;
            }
            let or = format!(" {} ", tr("or"));
            if !r.when.is_empty() && !o.when.split(&or).any(|w| w == r.when) {
                o.when = if o.when.is_empty() { r.when } else { format!("{}{or}{}", o.when, r.when) };
            }
            if let (RowSrc::Line { words: a, .. }, RowSrc::Line { words: b, .. }) = (&mut o.src, r.src) {
                a.extend(b);
            }
            return;
        }
        out.push(r);
    }
    fn same_route(a: &RowSrc, b: &RowSrc) -> bool {
        match (a, b) {
            (RowSrc::Line { section: x, .. }, RowSrc::Line { section: y, .. }) => x == y,
            (RowSrc::Hidden { key: x }, RowSrc::Hidden { key: y }) => x == y,
            _ => true,
        }
    }
    for c in &slot.controls {
        if c.src == Src::Option {
            out.push(Row { kind: RowKind::Note(c.label.clone()), src: RowSrc::Option { name: c.words[0].clone() }, when: String::new(), press: Press::Down, cat: c.cat });
            continue;
        }
        if c.blocked {
            let section = c.section.clone().unwrap_or_default();
            out.push(Row { kind: RowKind::Blocked, src: RowSrc::Line { section, inherited: c.inherited, words: Vec::new() }, when: String::new(), press: Press::Down, cat: Category::Other });
            continue;
        }
        if c.src == Src::Native {
            let acts: Vec<String> = c.words.iter().filter_map(|w| action_of(w)).collect();
            if c.generated {
                if let Some(first) = acts.first() {
                    let cat = cat_of(first);
                    match out.iter_mut().find(|r| matches!(r.kind, RowKind::Also(_)) && r.src == RowSrc::Native) {
                        Some(Row { kind: RowKind::Also(v), .. }) => v.extend(acts),
                        _ => out.push(Row { kind: RowKind::Also(acts), src: RowSrc::Native, when: String::new(), press: Press::Down, cat }),
                    }
                }
                continue;
            }
            for a in acts {
                let cat = cat_of(&a);
                push(&mut out, Row { kind: RowKind::Action(a), src: RowSrc::Native, when: String::new(), press: Press::Down, cat });
            }
            continue;
        }
        let section = c.section.clone().unwrap_or_default();
        let line = |w: &String| RowSrc::Line { section: section.clone(), inherited: c.inherited, words: vec![w.clone()] };
        for w in &c.words {
            let (when, press) = (timing_of(w), Press::of(w));
            let bare = strip_timing(w);
            if let Some(k) = alias_target(w) {
                if !is_internal_key(&k) {
                    push(&mut out, Row { kind: RowKind::Note(tf("Acts as {}", &[&key_label(&k)])), src: line(w), when, press, cat: Category::Other });
                    continue;
                }
                let lines: Vec<&NativeBind> = model.native.iter().filter(|n| n.key == k).collect();
                let mut any = false;
                for n in lines.iter().filter(|n| !n.generated) {
                    for a in n.words.iter().filter_map(|w| action_of(w)) {
                        any = true;
                        let cat = cat_of(&a);
                        push(&mut out, Row { kind: RowKind::Action(a), src: RowSrc::Hidden { key: k.clone() }, when: when.clone(), press, cat });
                    }
                }
                let also: Vec<String> = lines.iter().filter(|n| n.generated).flat_map(|n| n.words.iter().filter_map(|w| action_of(w))).collect();
                if let Some(first) = also.first() {
                    any = true;
                    let cat = cat_of(first);
                    push(&mut out, Row { kind: RowKind::Also(also), src: RowSrc::Hidden { key: k.clone() }, when: when.clone(), press, cat });
                }
                if !any {
                    let text = if k == "F15" {
                        // crates/controls/src/lib.rs: the D-pad-left-only hidden mappings go to F15.
                        tr("Radio menu").to_string()
                    } else {
                        tf("Presses {}, which does nothing", &[&key_label(&k)])
                    };
                    push(&mut out, Row { kind: RowKind::Note(text), src: line(w), when, press, cat: Category::Vehicle });
                }
            } else if bare.starts_with('@') {
                let members: Vec<String> = model.expand_words(&[bare.to_string()]).iter().filter_map(|w| action_of(w)).collect();
                let (label, cat) = group_label(bare).map_or_else(|| (bare.to_string(), Category::Other), |(l, c)| (l.to_string(), c));
                push(&mut out, Row { kind: RowKind::Group { word: bare.to_ascii_uppercase(), label, members }, src: line(w), when, press, cat });
            } else if let Some(a) = action_of(w) {
                let cat = cat_of(&a);
                push(&mut out, Row { kind: RowKind::Action(a), src: line(w), when, press, cat });
            } else if let Some(n) = note_of(w) {
                push(&mut out, Row { kind: RowKind::Note(n), src: line(w), when, press, cat: if bare.starts_with("weapon:") { Category::Combat } else { Category::Vehicle } });
            }
        }
    }
    out
}

/// What every key does in `state`.
pub fn state_view(model: &Model, state: &'static State) -> View {
    let mut keys: BTreeMap<String, Slot> = BTreeMap::new();
    // [native]
    for nb in &model.native {
        for (id, def, words) in native_parts(nb, state.classes) {
            let slot = keys.entry(nb.key.clone()).or_default();
            if let Some(hit) = slot.controls.iter_mut().find(|c| c.id == id && c.src == Src::Native) {
                hit.words.extend(words);
                hit.lines.push(nb.idx);
                hit.generated = hit.generated && nb.generated;
                continue;
            }
            let first = action_of(&words[0]).unwrap_or_default();
            slot.controls.push(Control {
                id,
                label: def.map_or_else(|| prettify(&first), |d| d.label_for(&words)),
                cat: def.map_or_else(|| category_of_word(&first), |d| d.cat),
                src: Src::Native,
                words,
                lines: vec![nb.idx],
                section: None,
                inherited: false,
                blocked: false,
                generated: nb.generated,
                alias: false,
                internal_alias: false,
                curated: def.is_some(),
                comment: nb.comment.clone(),
            });
        }
    }
    // [options] keys
    for (name, label, about) in KEY_OPTIONS {
        if !key_option_in(name, state) {
            continue;
        }
        let Some((key, o)) = model.options.get(*name).and_then(|o| canon_key(&o.value).map(|k| (k, o))) else { continue };
        keys.entry(key).or_default().controls.push(Control {
            id: format!("o:{name}"),
            label: tr(label).to_string(),
            cat: if *name == "aim_key" { Category::Combat } else { Category::Action },
            src: Src::Option,
            words: vec![name.to_string()],
            lines: vec![o.idx],
            section: Some("options".into()),
            inherited: false,
            blocked: false,
            generated: false,
            alias: false,
            internal_alias: false,
            curated: true,
            comment: about.to_string(),
        });
    }
    // sections, front to back
    let mut order: Vec<String> = Vec::new();
    for name in state.sections {
        for n in model.chain_of(name) {
            if !order.contains(&n) {
                order.push(n);
            }
        }
    }
    let own = state.sections[0];
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for name in &order {
        let Some(sec) = model.section(name) else { continue };
        // the last line for a key wins
        let mut last: Vec<&SectionBind> = Vec::new();
        for b in &sec.binds {
            match last.iter().position(|x| x.key == b.key) {
                Some(i) => last[i] = b,
                None => last.push(b),
            }
        }
        let chain = model.chain_of(name);
        let def = section_default_class(name, &chain);
        for b in last {
            let expanded = model.expand_words(&b.words);
            let mut classes: BTreeSet<&str> = expanded.iter().filter_map(|w| action_of(w)).filter_map(|a| class_of_word(&a)).collect();
            let has_plain = expanded.iter().any(|w| action_of(w).is_none_or(|a| class_of_word(&a).is_none()));
            if b.words.is_empty() || has_plain || classes.is_empty() {
                classes.insert(def);
            }
            let applies = classes.contains("*") || def == "*" || state.classes.iter().any(|c| classes.contains(c));
            if !applies {
                continue;
            }
            let slot = keys.entry(b.key.clone()).or_default();
            if seen.contains(&b.key) {
                slot.overrides.push(Override { section: name.clone(), line: b.idx, words: b.words.clone() });
                continue;
            }
            seen.insert(b.key.clone());
            let alias = !b.words.is_empty() && b.words.iter().all(|w| alias_target(w).is_some());
            let internal = alias && b.words.iter().all(|w| alias_target(w).is_some_and(|k| is_internal_key(&k)));
            let (label, cat) = describe_section(model, &b.key, &b.words, Some(state));
            slot.controls.insert(
                0,
                Control {
                    id: format!("s:{name}:{}", b.words.join(" ")),
                    label,
                    cat,
                    src: Src::Section,
                    words: b.words.clone(),
                    lines: vec![b.idx],
                    section: Some(name.clone()),
                    inherited: name != own,
                    blocked: b.words.is_empty(),
                    generated: false,
                    alias,
                    internal_alias: internal,
                    curated: false,
                    comment: b.comment.clone(),
                },
            );
        }
    }
    View { state, keys, order }
}

/// The control to show on a keycap: the first that is a function of its own.
pub fn primary(slot: &Slot) -> Option<&Control> {
    slot.controls
        .iter()
        .find(|c| !c.generated && !c.internal_alias && !c.blocked)
        .or_else(|| slot.controls.iter().find(|c| !c.internal_alias && !c.blocked))
        .or_else(|| slot.controls.iter().find(|c| !c.blocked && c.alias))
}

/// How many more functions than the primary one a key has (for "+2" on the keycap).
pub fn extra_count(slot: &Slot) -> usize {
    slot.controls.iter().filter(|c| !c.generated && !c.internal_alias && !c.blocked).count().saturating_sub(1)
}

/// A key's bindings in a state, to compare with the default ("changed" dot).
pub fn slot_sig(slot: Option<&Slot>) -> String {
    let Some(s) = slot else { return String::new() };
    s.controls.iter().map(|c| format!("{}|{}|{}", c.section.as_deref().unwrap_or("native"), c.label, c.words.join(" "))).collect::<Vec<_>>().join("\n")
}

// ---------- warnings ----------

#[derive(Clone, Debug)]
pub enum Conflict {
    /// One key carries two functions.
    TwoFunctions { key: String, labels: Vec<String> },
    /// One function is on two keys.
    TwoKeys { keys: Vec<String>, label: String, action: String },
}

/// CONTRIBUTING rule 2 in a state: keys with more than one real function, and functions on more
/// than one key. Only named [native] functions on separate lines count: functions on one line are
/// one button by design, generated lines are that button's other actions, and aliases / section
/// lines aren't counted.
pub fn conflicts_of(view: &View) -> Vec<Conflict> {
    let mut out = Vec::new();
    if view.state.exempt {
        return out;
    }
    let real = |c: &&Control| c.src == Src::Native && c.curated && !c.generated;
    // By action, not by control: R for the grab and T for the reload are two functions, although the
    // game had both on one button.
    let mut by_action: Vec<(String, BTreeSet<String>)> = Vec::new();
    for (key, slot) in &view.keys {
        let cs: Vec<&Control> = slot.controls.iter().filter(real).collect();
        // controls that share a line are one button
        let mut groups: Vec<Vec<&Control>> = Vec::new();
        for c in &cs {
            let mut merged = vec![*c];
            let mut i = 0;
            while i < groups.len() {
                if groups[i].iter().any(|o| o.lines.iter().any(|l| c.lines.contains(l))) {
                    merged.extend(groups.remove(i));
                } else {
                    i += 1;
                }
            }
            groups.push(merged);
        }
        if groups.len() > 1 {
            out.push(Conflict::TwoFunctions { key: key.clone(), labels: groups.iter().map(|g| g[0].label.clone()).collect() });
        }
        if !is_internal_key(key) {
            for c in cs {
                for a in c.words.iter().filter_map(|w| action_of(w)) {
                    match by_action.iter_mut().find(|x| x.0 == a) {
                        Some(x) => {
                            x.1.insert(key.clone());
                        }
                        None => by_action.push((a, BTreeSet::from([key.clone()]))),
                    }
                }
            }
        }
    }
    // Several actions of one control on the same two keys: said once.
    let mut said: Vec<(String, BTreeSet<String>)> = Vec::new();
    for (action, keys) in by_action {
        let control = control_of_word(&action).map_or(action.clone(), |d| d.id.to_string());
        if keys.len() > 1 && !said.contains(&(control.clone(), keys.clone())) {
            said.push((control, keys.clone()));
            out.push(Conflict::TwoKeys { keys: keys.into_iter().collect(), label: prettify(&action), action });
        }
    }
    out
}

/// A function the game needs that no key carries.
#[derive(Clone, Debug)]
pub struct Missing {
    pub id: String,
    pub label: String,
    pub state: &'static str,
}

pub fn missing_requirements(model: &Model) -> Vec<Missing> {
    let mut views: BTreeMap<&str, View> = BTreeMap::new();
    let mut view = |id: &'static str| -> View { views.entry(id).or_insert_with(|| state_view(model, state(id).unwrap())).clone() };
    let has = |v: &View, pred: &dyn Fn(&Control) -> bool| v.keys.values().any(|s| s.controls.iter().any(pred));
    let mut out = Vec::new();
    for c in CONTROLS {
        let Some(req) = c.required else { continue };
        let v = view(state(req).unwrap().id);
        // By the action, however it comes: the game's own key, a line of the section, a hold.
        if !bound_actions(model, &v).contains(c.words[0]) {
            out.push(Missing { id: c.id.into(), label: c.label(), state: v.state.id });
        }
    }
    let foot = view("foot");
    for (g, label) in [("@LS_UP", "Move forward"), ("@LS_DOWN", "Move backward"), ("@LS_LEFT", "Move left"), ("@LS_RIGHT", "Move right")] {
        if !has(&foot, &|x| x.src == Src::Section && x.words.iter().any(|w| w.to_ascii_uppercase().contains(g))) {
            out.push(Missing { id: g.into(), label: tr(label).into(), state: "foot" });
        }
    }
    let car = view("car");
    for (g, label) in [("@STEER_LEFT", "Steer left"), ("@STEER_RIGHT", "Steer right")] {
        if !has(&car, &|x| x.src == Src::Section && x.words.iter().any(|w| w.to_ascii_uppercase().contains(g))) {
            out.push(Missing { id: g.into(), label: tr(label).into(), state: "car" });
        }
    }
    let acts = bound_actions(model, &car);
    if !acts.iter().any(|a| a.starts_with("VEH_ACCELERATE")) {
        out.push(Missing { id: "accelerate".into(), label: tr("Accelerate").into(), state: "car" });
    }
    if !acts.contains("VEH_BRAKE") && !acts.contains("VEH_CAR_BRAKE") {
        out.push(Missing { id: "brake".into(), label: tr("Brake").into(), state: "car" });
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WarnKind {
    /// A line or word the game skips.
    Syntax,
    /// "One function, one key" broken.
    Conflict,
    /// Nothing does something the game needs.
    Missing,
}

#[derive(Clone, Debug)]
pub struct Warning {
    pub kind: WarnKind,
    pub state: Option<&'static str>,
    pub key: Option<String>,
    pub line: Option<usize>,
    pub text: String,
    /// `text` without the state's name.
    pub what: String,
    /// The keys it is about, and the action nothing is bound to: what a fix needs.
    pub keys: Vec<String>,
    pub action: Option<String>,
}

/// The same problem in several states, once: (its text without the state, the states, the first one).
pub fn grouped(warnings: &[Warning]) -> Vec<(String, Vec<&'static str>, Warning)> {
    let mut out: Vec<(String, Vec<&'static str>, Warning)> = Vec::new();
    for w in warnings {
        let label = w.state.and_then(state).map(|s| s.label);
        match out.iter_mut().find(|o| o.0 == w.what && o.2.kind == w.kind) {
            Some(o) => o.1.extend(label),
            None => out.push((w.what.clone(), label.into_iter().collect(), w.clone())),
        }
    }
    out
}

/// Everything wrong with a file, as short readable lines.
pub fn warnings(model: &Model) -> Vec<Warning> {
    let mut out: Vec<Warning> = model.issues.iter().map(|(l, t)| Warning { kind: WarnKind::Syntax, state: None, key: None, line: Some(*l), text: t.clone(), what: t.clone(), keys: Vec::new(), action: None }).collect();
    for s in STATES {
        for c in conflicts_of(&state_view(model, s)) {
            let and = format!(" {} ", tr("and"));
            let (key, what, keys, action) = match c {
                Conflict::TwoFunctions { key, labels } => (Some(key.clone()), tf("{} does two things at once: {}", &[&key_label(&key), &labels.join(&and)]), vec![key], None),
                Conflict::TwoKeys { keys, label, action } => {
                    (None, tf("{} is on more than one key: {}", &[&label, &keys.iter().map(|k| key_label(k)).collect::<Vec<_>>().join(&and)]), keys, Some(action))
                }
            };
            out.push(Warning { kind: WarnKind::Conflict, state: Some(s.id), key, line: None, text: format!("{}: {what}", tr(s.label)), what, keys, action });
        }
    }
    for m in missing_requirements(model) {
        let label = state(m.state).map_or(m.state, |s| s.label);
        let what = tf("No key does this: {}", &[&m.label]);
        let action = control_by_id(&m.id).map(|c| c.words[0].to_string());
        out.push(Warning { kind: WarnKind::Missing, state: Some(m.state), key: None, line: None, text: format!("{}: {what}", tr(label)), what, keys: Vec::new(), action });
    }
    out
}

/// Every key the parser knows that does nothing in this state (for pickers).
pub fn free_keys(view: &View) -> Vec<String> {
    super::keys::all_keys().iter().filter(|k| view.keys.get(*k).is_none_or(|s| s.controls.is_empty())).cloned().collect()
}

/// A named control's definition, by a view control's id (`n:jump` -> jump).
pub fn control_def(c: &Control) -> Option<&'static super::labels::ControlDef> {
    c.id.strip_prefix("n:").and_then(control_by_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn default_model() -> Model {
        Model::build(&Doc::parse(crate::editor::default_ini()))
    }

    #[test]
    fn the_default_is_clean() {
        let m = default_model();
        let w = warnings(&m);
        assert!(w.is_empty(), "{:#?}", w.iter().map(|w| &w.text).collect::<Vec<_>>());
        assert_eq!(m.option("log"), Some("off"));
    }

    #[test]
    fn the_default_reads_well() {
        let m = default_model();
        let foot = state_view(&m, state("foot").unwrap());
        let label = |v: &View, k: &str| primary(&v.keys[k]).map(|c| c.label.clone()).unwrap();
        assert_eq!(label(&foot, "Space"), "Jump");
        assert_eq!(label(&foot, "W"), "Move forward");
        assert_eq!(label(&foot, "E"), "Context / Pickup");
        assert_eq!(label(&foot, "CapsLock"), "Special ability");
        assert_eq!(label(&foot, "V"), "Next camera");
        assert_eq!(label(&foot, "1"), "Weapon slot 1");
        assert_eq!(label(&foot, "Tab"), "Open wheel menu");
        let aim = state_view(&m, state("aim").unwrap());
        assert_eq!(label(&aim, "X"), "Switch shoulder");
        assert_eq!(label(&aim, "V"), "Accurate aim");
        let car = state_view(&m, state("car").unwrap());
        assert_eq!(label(&car, "A"), "Steer left");
        assert_eq!(label(&car, "Q"), "Radio menu");
        assert_eq!(label(&car, "G"), "Vehicle horn");
        let radio = state_view(&m, state("radio").unwrap());
        assert_eq!(label(&radio, "Mouse2"), "Radio rail (hold)");
        let menu = state_view(&m, state("menu").unwrap());
        assert_eq!(label(&menu, "Space"), "Menu accept");
        // the F-keys the plug-in uses itself are internal, never on the board
        assert!(foot.keys.get("F22").is_some_and(|s| s.controls.iter().any(|c| c.label == "Context")));
        // what E really sends: one row per game action, with how it gets there
        let rows = key_rows(&m, &foot.keys["E"]);
        let pick = rows.iter().find(|r| r.kind == RowKind::Action("PICKUP".into())).unwrap();
        assert_eq!((pick.when.as_str(), &pick.src), ("short press (115-195 ms)", &RowSrc::Hidden { key: "F21".into() }));
        let loot = rows.iter().find(|r| r.kind == RowKind::Action("LOOT".into())).unwrap();
        assert_eq!(loot.when, "short press (0-80 ms) or hold");
        assert_eq!(rows.iter().filter(|r| r.kind == RowKind::Action("LOOT".into())).count(), 1);
        assert!(rows.iter().any(|r| matches!(r.kind, RowKind::Also(_))));
        let w = key_rows(&m, &foot.keys["W"]);
        assert!(matches!(&w[0].kind, RowKind::Group { word, .. } if word == "@LS_UP"));
    }

    #[test]
    fn words_are_checked_as_the_parser_does() {
        let g = default_model().groups;
        for ok in ["double:key:F32", "double:@ls_up", "repeat(70-90):key:F24", "short(0-80):key:F21", "hold:key:F22", "tap(350-470):HUD_QUICK_SELECT_STICK_UP", "toggle:layer:radio", "VEH_ACCELERATE*level", "ID_302*-0.35", "@ls_up", "weapon:9", "level:+0.05", "pad:LS_UP"] {
            assert_eq!(check_word(ok, &g), None, "{ok}");
        }
        for bad in ["double:tap:X", "hold:double:X", "double:layer:a", "key:F33", "repeat(0-5):X", "repeat(5-5):tap:X", "repeat(5-5):pad:A", "toggle:tap:X", "hold:short:X", "tap(5-1):X", "@NOPE", "key:Win", "pad:ZZ", "A*x", "weapon:0", "layer:", "bad-name"] {
            assert!(check_word(bad, &g).is_some(), "{bad}");
        }
    }

    #[test]
    fn a_function_on_a_hold_is_not_missing_and_no_key_for_it_is() {
        let d = Doc::parse(crate::editor::default_ini());
        let missing = |d: &Doc| missing_requirements(&Model::build(d)).into_iter().map(|m| m.id).collect::<Vec<_>>();
        assert!(missing(&d).is_empty(), "{:?}", missing(&d));
        let sprint = Model::build(&d).native.iter().find(|n| n.words.iter().any(|w| w == "SPRINT")).unwrap().key.clone();
        let none = super::super::ops::clear_native_words(&d, &sprint, &["SPRINT".into()]).unwrap().0;
        assert_eq!(missing(&none), ["sprint"]);
        let held = super::super::ops::place_action(&none, "foot", "Z", "SPRINT", Press::Hold, true).unwrap().0;
        assert!(missing(&held).is_empty(), "{:?}", missing(&held));
        for p in super::super::presets::PRESETS {
            let text = crate::ui::builtin_preset(&format!("builtin:{}", p.id)).unwrap().1;
            assert!(missing(&Doc::parse(&text)).is_empty(), "{}: {:?}", p.id, missing(&Doc::parse(&text)));
        }
    }

    #[test]
    fn what_a_key_is_for_comes_before_the_extras() {
        let m = Model::build(&Doc::parse(crate::editor::default_ini()));
        for st in STATES {
            for (key, slot) in &state_view(&m, st).keys {
                let rows = key_rows(&m, slot);
                let count: usize = rows.iter().map(|r| if let RowKind::Also(a) = &r.kind { a.len() } else { 1 }).sum();
                let (main, extra) = split_extras(st, key, rows);
                assert_eq!(main.len() + extra.len(), count, "{} {key}", st.id);
            }
        }
        let view = state_view(&m, state("foot").unwrap());
        let (main, _) = split_extras(state("foot").unwrap(), "Space", key_rows(&m, &view.keys["Space"]));
        assert_eq!(main.iter().map(|r| r.kind.clone()).collect::<Vec<_>>(), [RowKind::Action("JUMP".into())]);
        // The one a keycap names.
        let cap = |st: &str, key: &str| {
            let st = state(st).unwrap();
            let (main, _) = split_extras(st, key, key_rows(&m, &state_view(&m, st).keys[key]));
            match &headline(st, &main).unwrap().kind {
                RowKind::Action(a) => a.clone(),
                k => format!("{k:?}"),
            }
        };
        assert_eq!([cap("foot", "Mouse2"), cap("foot", "R"), cap("car", "H")], ["AIM", "RELOAD", "VEH_HEADLIGHT_NEXT"]);
        assert!(cap("car", "W").contains("ACCELERATE"), "{}", cap("car", "W"));
    }

    #[test]
    fn splitting_a_button_is_not_a_conflict() {
        // The grab on R and the reload on T: two functions on two keys, each named for what it does.
        let one = Model::build(&Doc::parse("[foot]\n[native]\nR = MELEE_GRAPPLE\nT = RELOAD\n"));
        let v = state_view(&one, state("foot").unwrap());
        assert!(conflicts_of(&v).is_empty(), "{:?}", conflicts_of(&v));
        assert_eq!(primary(&v.keys["R"]).unwrap().label, "Melee grapple");
        // The same action on both is one, said once for all the states it shows in.
        let two = Model::build(&Doc::parse("[foot]\n[native]\nR = RELOAD MELEE_FIRE\nT = RELOAD MELEE_FIRE\n"));
        assert_eq!(conflicts_of(&state_view(&two, state("foot").unwrap())).len(), 1);
        let all = warnings(&two);
        let n = grouped(&all).iter().filter(|g| g.0.contains("Reload")).map(|g| g.1.len()).collect::<Vec<_>>();
        assert!(n.len() == 1 && n[0] > 1, "{n:?}");
    }

    #[test]
    fn syntax_problems_are_found() {
        let m = Model::build(&Doc::parse("x = y\n[foot]\nNope = JUMP\nW = @NOPE\njunk\n[a : nothere]\n"));
        let w: Vec<String> = warnings(&m).into_iter().filter(|w| w.kind == WarnKind::Syntax).map(|w| w.text).collect();
        assert_eq!(w.len(), 5, "{w:?}");
    }
}
