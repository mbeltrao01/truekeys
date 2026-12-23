//! Every game action the app can offer: the game's action table (data/actions.tsv: index, hash,
//! INPUT_ name, blank when unknown) and installer/src/editor/actions.tsv, which
//! tools/action_catalogue.py builds from it. A label is the game's name in plain words, nothing
//! added; a description is there only when truekeys itself uses the action (its default
//! truekeys.ini or its research), and `control` says whether the game has a control for it.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use super::labels::{prettify_raw, Category};
use crate::i18n::{fold, tf};

#[derive(Clone, Debug)]
pub struct ActionInfo {
    /// Index in the game's action table.
    pub index: u16,
    /// As truekeys.ini writes it: the INPUT_ name without INPUT_, or ID_<HEX> for unnamed ones.
    pub name: String,
    pub label: String,
    /// The Portuguese label and what it does (actions_pt.tsv); empty when there is none.
    label_pt: &'static str,
    about_pt: &'static str,
    pub cat: Category,
    /// Where it works ("foot", "vehicle", "menu", "minigame", ..., or "any").
    pub context: String,
    /// What it does (empty when nothing is known).
    pub purpose: String,
    /// The game's table has a name for it.
    pub named: bool,
    /// Whether the console control set has a control for it (from a static export of the game).
    pub control: GameControl,
}

impl ActionInfo {
    /// The label in the app's language.
    pub fn label(&self) -> String {
        if crate::i18n::pt() {
            if !self.label_pt.is_empty() {
                return self.label_pt.to_string();
            }
            if let Some(id) = self.label.strip_prefix("Unnamed ") {
                return tf("Unnamed action {}", &[&id]);
            }
        }
        self.label.clone()
    }

    /// What it does, in the app's language (empty when nothing is known).
    pub fn about(&self) -> &str {
        if crate::i18n::pt() { self.about_pt } else { &self.purpose }
    }

    /// Usable: it has a name, and the game has a control for it.
    pub fn usable(&self) -> bool {
        self.named && self.control != GameControl::None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameControl {
    /// A control with a controller button.
    Mapped,
    /// A control with no default button (truekeys can still give it a key).
    Unmapped,
    /// No control in this build: a key bound to it does nothing.
    None,
    Unknown,
}

static TABLE: &str = include_str!("../../../data/actions.tsv");
static LABELS: &str = include_str!("actions.tsv");
/// name, label, what it does (only where the label doesn't say it all).
static PORTUGUESE: &str = include_str!("actions_pt.tsv");

fn category(s: &str) -> Category {
    match s {
        "move" => Category::Move,
        "combat" => Category::Combat,
        "vehicle" => Category::Vehicle,
        "camera" => Category::Camera,
        "menu" => Category::Menu,
        "action" | "minigame" => Category::Action,
        _ => Category::Other,
    }
}

/// Every action: the named ones, then the unnamed ones that have a label.
pub fn all() -> &'static [ActionInfo] {
    static ALL: OnceLock<Vec<ActionInfo>> = OnceLock::new();
    ALL.get_or_init(|| {
        // index	name	label	category	context	purpose	source	control
        // By table index: a row written as ID_<hex> still belongs to the action once it has a name.
        let mut labels: BTreeMap<u16, (String, Category, String, String, GameControl)> = BTreeMap::new();
        for line in LABELS.lines().skip(1) {
            let f: Vec<&str> = line.split('\t').collect();
            let Some(index) = f.first().and_then(|i| u16::from_str_radix(i.trim_start_matches("0x"), 16).ok()) else { continue };
            if f.len() >= 6 && !f[1].is_empty() {
                let control = match f.get(7).map(|s| s.trim()) {
                    Some("mapped") => GameControl::Mapped,
                    Some("unmapped") => GameControl::Unmapped,
                    Some("none") => GameControl::None,
                    _ => GameControl::Unknown,
                };
                labels.insert(index, (f[2].to_string(), category(f[3]), f[4].to_string(), f[5].to_string(), control));
            }
        }
        let portuguese: BTreeMap<&str, (&str, &str)> = PORTUGUESE
            .lines()
            .filter_map(|l| {
                let mut f = l.split('\t');
                Some((f.next()?, (f.next()?, f.next().unwrap_or(""))))
            })
            .collect();
        let mut out = Vec::new();
        for line in TABLE.lines() {
            let f: Vec<&str> = line.split('\t').collect();
            let Some(index) = f.first().and_then(|i| u16::from_str_radix(i.trim_start_matches("0x"), 16).ok()) else { continue };
            let named = f.get(2).is_some_and(|n| !n.trim().is_empty());
            let name = if named { f[2].trim().trim_start_matches("INPUT_").to_string() } else { format!("ID_{index:X}") };
            let known = labels.get(&index).cloned();
            if !named && known.is_none() {
                continue;
            }
            let (label, cat, context, purpose, control) = known.unwrap_or_else(|| (prettify_raw(&name), Category::Other, "any".into(), String::new(), GameControl::Unknown));
            let (label_pt, about_pt) = portuguese.get(name.as_str()).copied().unwrap_or(("", ""));
            out.push(ActionInfo { index, name, label, label_pt, about_pt, cat, context, purpose, named, control });
        }
        out
    })
}

/// An action by the name truekeys.ini uses (with or without INPUT_, any case). `ID_<hex>` finds the
/// action at that index, by its name when it has one now.
pub fn find(name: &str) -> Option<&'static ActionInfo> {
    static BY_NAME: OnceLock<BTreeMap<String, usize>> = OnceLock::new();
    static BY_INDEX: OnceLock<BTreeMap<u16, usize>> = OnceLock::new();
    let map = BY_NAME.get_or_init(|| all().iter().enumerate().map(|(i, a)| (a.name.to_ascii_uppercase(), i)).collect());
    let key = name.trim().trim_start_matches("INPUT_").to_ascii_uppercase();
    if let Some(&i) = map.get(&key) {
        return Some(&all()[i]);
    }
    let index = key.strip_prefix("ID_").and_then(|h| u16::from_str_radix(h, 16).ok())?;
    let by_index = BY_INDEX.get_or_init(|| all().iter().enumerate().map(|(i, a)| (a.index, i)).collect());
    by_index.get(&index).map(|&i| &all()[i])
}

/// The readable label of an action word (`ATTACK`, `ID_2A6`), when the catalogue knows it.
pub fn label_of(name: &str) -> Option<String> {
    find(name).map(ActionInfo::label)
}

/// Actions matching `query` (label in either language, name or purpose; every word must match, accents
/// don't count), the ones that work
/// in one of `contexts` first.
pub fn search(query: &str, contexts: &[&str]) -> Vec<&'static ActionInfo> {
    let words: Vec<String> = query.split_whitespace().map(fold).collect();
    let mut hits: Vec<(u8, &ActionInfo)> = all()
        .iter()
        .filter(|a| {
            let hay = fold(&format!("{} {} {} {} {} {}", a.label, a.label_pt, a.about_pt, a.name, a.purpose, a.context));
            words.iter().all(|w| hay.contains(w.as_str()))
        })
        .map(|a| {
            let here = contexts.iter().any(|c| a.context.split([',', ' ', '/']).any(|x| x == *c)) || a.context == "any";
            (if here { 0 } else { 1 } + if a.named { 0 } else { 2 } + if a.control == GameControl::None { 4 } else { 0 }, a)
        })
        .collect();
    hits.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| fold(&a.1.label()).cmp(&fold(&b.1.label()))));
    hits.into_iter().map(|(_, a)| a).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_loads_and_finds_names() {
        assert!(all().len() >= 784);
        assert_eq!(find("INPUT_JUMP").unwrap().name, "JUMP");
        assert_eq!(find("jump").unwrap().index, find("JUMP").unwrap().index);
        assert!(find("NOT_AN_ACTION").is_none());
        assert_eq!(find("ID_132").unwrap().name, "VEH_ARTICULATED_ARM_MOVE_UD");
        // A label is the name in plain words: no invented names.
        assert_eq!(find("PICKUP").unwrap().label, "Pickup");
        assert_eq!(find("VEH_CAR_ACCELERATE").unwrap().label, "Car accelerate");
        assert_eq!(find("LOOK_UP_ONLY").unwrap().label, "Look up");
        assert_eq!(find("ID_34B").unwrap().label, "Unnamed 34B");
        for a in all().iter().filter(|a| a.named) {
            let plain: String = a.label.to_ascii_lowercase().chars().filter(char::is_ascii_alphanumeric).collect();
            let last = a.name.split('_').skip(1).filter(|w| *w != "ONLY" && w.len() > 2).last().unwrap_or("").to_ascii_lowercase();
            assert!(last.is_empty() || plain.contains(&last) || matches!(last.as_str(), "alternate" | "prev" | "rup" | "rdown" | "rleft" | "rright" | "cam" | "dpad" | "poi" | "cyclemarkerleft" | "cyclemarkerright" | "toggletime"), "{} -> {}", a.name, a.label);
        }
        // Descriptions only where truekeys uses the action; no default keys in them.
        assert!(all().iter().all(|a| !a.purpose.contains("LShift") && !a.purpose.contains("native F")), "a description names a default key");
        assert_eq!(find("SELECT_WEAPON_SHOTGUN").unwrap().control, GameControl::None);
        assert_eq!(find("JUMP").unwrap().control, GameControl::Mapped);
        // Portuguese: every action that can be picked has a label of its own; found without accents.
        for a in all().iter().filter(|a| a.usable()) {
            assert!(!a.label_pt.is_empty(), "no Portuguese label: {}", a.name);
            assert!(!a.label_pt.contains(['|', '\t']) && !a.about_pt.contains(['|', '\t']), "{}", a.name);
        }
        assert!(search("camera", &["foot"]).iter().any(|a| a.name == "NEXT_CAMERA"));
        assert!(search("recarregar", &["foot"]).iter().any(|a| a.name == "RELOAD"));
        crate::i18n::TEST_PT.with(|t| t.set(true));
        assert_eq!(find("RELOAD").unwrap().label(), "Recarregar");
        assert_eq!(find("ID_34B").unwrap().label(), "Ação sem nome 34B");
        crate::i18n::TEST_PT.with(|t| t.set(false));
        let s = search("accelerate", &["vehicle"]);
        assert!(s.iter().any(|a| a.name == "VEH_ACCELERATE"), "{:?}", s.iter().map(|a| &a.name).collect::<Vec<_>>());
    }
}
