//! The Settings tab's cards that edit truekeys.ini itself ([mouse] and [options]): sliders, switches,
//! choices and special keys, each with what it does and a way back to the default. Saved with Save.

use super::*;

enum Kind {
    /// lowest, highest, step, decimals, unit
    Slider(f64, f64, f64, usize, &'static str),
    /// The words for on and off.
    Switch(&'static str, &'static str),
    /// (value, label)
    Choice(&'static [(&'static str, &'static str)]),
    /// A key; clicking it waits for the new one.
    Key,
}

struct Opt {
    section: &'static str,
    key: &'static str,
    label: &'static str,
    note: &'static str,
    kind: Kind,
}

const fn o(section: &'static str, key: &'static str, label: &'static str, note: &'static str, kind: Kind) -> Opt {
    Opt { section, key, label, note, kind }
}

const ON_OFF: Kind = Kind::Switch("on", "off");
const TRUE_FALSE: Kind = Kind::Switch("true", "false");
const SPEED: Kind = Kind::Slider(0.1, 4.0, 0.05, 2, "x");
const AIM_SPEED: Kind = Kind::Slider(0.1, 2.0, 0.05, 2, "x");

/// (title, what the card is about, its options, in the left column)
static CARDS: &[(&str, &str, &[Opt], bool)] = &[
    ("Mouse", "How fast the camera turns. Change a little, save and try it with the game open.", &[
        o("mouse", "sensitivity", "Camera speed", "The general speed. The ones below multiply it.", SPEED),
        o("mouse", "aim_sensitivity", "While aiming", "Lower gives a steadier aim.", AIM_SPEED),
        o("mouse", "vehicle_sensitivity", "In vehicles", "", AIM_SPEED),
        o("mouse", "vertical_sensitivity", "Up and down", "Below 1, the camera goes up and down slower than sideways.", AIM_SPEED),
        o("mouse", "wheel_sensitivity", "Weapon wheel and minigames", "How far the mouse moves the pointer there.", AIM_SPEED),
        o("mouse", "invert_y", "Invert up and down", "Mouse up looks down.", TRUE_FALSE),
        o("mouse", "zoom_scale", "Slower with a scope", "The more zoom, the slower the mouse, so far targets are easier.", TRUE_FALSE),
    ], true),
    ("Vehicles and aircraft", "Who controls what when you drive or fly.", &[
        o("mouse", "plane_steer", "Fly planes with the mouse", "The mouse raises and lowers the nose and turns. Off: only the keys.", ON_OFF),
        o("mouse", "heli_steer", "Fly helicopters with the mouse", "The mouse tilts the helicopter. Off: only the keys.", ON_OFF),
        o("mouse", "plane_sensitivity", "Mouse speed when flying", "", AIM_SPEED),
        o("mouse", "drone_sensitivity", "Drone turning speed", "How fast the mouse turns a mission's drone.", Kind::Slider(0.5, 10.0, 0.1, 1, "x")),
        o("options", "plane_look_key", "Look around while flying", "Hold it and the mouse moves only the camera.", Kind::Key),
        o("mouse", "vehicle_auto_center", "Camera behind the vehicle", "Whether it goes back there on its own.", Kind::Choice(&[("off", "Stays where I leave it"), ("auto", "Goes back after a moment"), ("on", "Always goes back")])),
    ], false),
    ("Tap, hold and double tap", "The times that tell them apart. Test them on the Help tab.", &[
        o("options", "hold_ms", "Becomes a hold after", "Too many holds by accident? Raise it. Holds feel slow? Lower it.", Kind::Slider(100.0, 600.0, 10.0, 0, "ms")),
        o("options", "double_ms", "Time for the double tap", "How long the second press may take. Longer is easier, but a single tap on those keys answers later.", Kind::Slider(120.0, 600.0, 10.0, 0, "ms")),
        o("options", "tap_ms", "Length of a tap", "How long the game sees a tap. Raise it if some taps are missed.", Kind::Slider(40.0, 400.0, 10.0, 0, "ms")),
    ], false),
    ("Special keys", "Keys of truekeys itself. Click one, then press the new key.", &[
        o("options", "pressure_key", "Pressure meter", "Sets with the mouse how hard the triggers are pressed: slow driving and some minigames.", Kind::Key),
        o("options", "right_stick_key", "Mouse as the right stick", "For the few places where the mouse should move something else, such as the pressure washer.", Kind::Key),
        o("options", "overlay_key", "Free the cursor", "For using the window of another mod over the game.", Kind::Key),
        o("options", "pressure_note", "Remind me of the meter's key", "A short note each time the game loads.", ON_OFF),
    ], true),
    ("Menus and map", "", &[
        o("mouse", "menu_hover", "Choose items with the mouse", "The item under the pointer is highlighted.", TRUE_FALSE),
        o("mouse", "menu_scroll", "Wheel scrolls long pages", "", ON_OFF),
        o("mouse", "confine_cursor", "Keep the cursor in the game", "It doesn't escape to another monitor. Alt+Tab lets it go.", TRUE_FALSE),
        o("options", "map_pan_speed", "Map speed on the keys", "", Kind::Slider(100.0, 1500.0, 50.0, 0, "")),
        o("options", "map_drag_invert", "Invert dragging the map", "", ON_OFF),
        o("options", "map_wheel_invert", "Invert the map's zoom", "", ON_OFF),
    ], false),
    ("Controller and log", "", &[
        o("options", "host_pad", "Controller", "Automatic: whichever you are using, the keys or the controller, has the game.", Kind::Choice(&[("auto", "Automatic"), ("ignore", "Always ignore it"), ("keep", "Always let it through")])),
        o("options", "log", "Write a log while playing", "Only for finding a problem. Turn it off afterwards: it costs a little performance.", ON_OFF),
    ], true),
];

impl BindingsTab {
    /// The cards of one column.
    pub fn option_cards(&mut self, ui: &mut egui::Ui, shared: &mut Shared, left: bool) {
        for (title, note, opts, _) in CARDS.iter().filter(|c| c.3 == left) {
            theme::card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                theme::title(ui, title, (!note.is_empty()).then_some(*note));
                for (i, opt) in opts.iter().enumerate() {
                    if i > 0 {
                        theme::divider(ui);
                    }
                    self.option_row(ui, shared, opt);
                }
            });
            ui.add_space(12.0);
        }
        if !left {
            self.files_card(ui, shared);
        }
    }

    fn option_row(&mut self, ui: &mut egui::Ui, shared: &mut Shared, opt: &Opt) {
        let Some(ed) = self.ed.as_mut() else { return };
        let read = |m: &Model| if opt.section == "mouse" { m.mouse_option(opt.key) } else { m.option(opt.key) }.map(str::to_string);
        let default = read(&ed.default_model).unwrap_or_default();
        let current = read(&ed.model).unwrap_or_else(|| default.clone());
        let same = |a: &str, b: &str| a.eq_ignore_ascii_case(b) || matches!((a.parse::<f64>(), b.parse::<f64>()), (Ok(x), Ok(y)) if (x - y).abs() < 1e-6);
        let mut set: Option<String> = None;
        theme::row(ui, opt.label, (!opt.note.is_empty()).then_some(opt.note), |ui| {
            match &opt.kind {
                Kind::Switch(on, off) => {
                    let mut v = ["on", "true", "1", "yes"].iter().any(|x| current.eq_ignore_ascii_case(x));
                    if theme::toggle(ui, &mut v).changed() {
                        set = Some(if v { on } else { off }.to_string());
                    }
                }
                Kind::Choice(list) => {
                    let name = list.iter().find(|(v, _)| same(v, &current)).map_or(current.as_str(), |(_, l)| tr(l));
                    egui::ComboBox::from_id_salt(opt.key).width(190.0).selected_text(name).show_ui(ui, |ui| {
                        for (v, l) in *list {
                            if ui.selectable_label(same(v, &current), tr(l)).clicked() {
                                set = Some(v.to_string());
                            }
                        }
                    });
                }
                Kind::Slider(lo, hi, step, decimals, unit) => set = slider(ui, opt.key, &current, (*lo, *hi, *step), *decimals, unit),
                Kind::Key => {
                    if !current.trim().is_empty() && ui.add(theme::ghost(RichText::new(tr("None")).size(12.0).color(theme::MUTED))).on_hover_text(tr("Leave it without a key")).clicked() {
                        set = Some(String::new());
                    }
                    set = key_field(ui, opt.key, &current).or(set.take());
                }
            }
            if !same(&current, &default) && !matches!(opt.kind, Kind::Switch(..)) {
                let shown = if default.is_empty() { tr("None").to_string() } else if matches!(opt.kind, Kind::Key) { key_label(&default) } else { default.clone() };
                if ui.add(theme::ghost(RichText::new(tr("Default")).size(12.0).color(theme::ACCENT))).on_hover_text(tf("Back to the default: {}", &[&shown])).clicked() {
                    set = Some(default.clone());
                }
            }
        });
        if let Some(v) = set {
            ed.edit(shared, |d| ops::set_option(d, opt.section, opt.key, &v));
        }
    }

    fn files_card(&mut self, ui: &mut egui::Ui, shared: &mut Shared) {
        let Some(ed) = self.ed.as_mut() else { return };
        theme::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::title(ui, "Files", Some("Everything on this app ends up in one file, truekeys.ini, in the game folder."));
            theme::row(ui, "A truekeys.ini file", Some("Open one from elsewhere, or save a copy of yours."), |ui| {
                if ui.button(tr("Save a copy…")).clicked() {
                    if let Some(path) = rfd::FileDialog::new().set_file_name("truekeys.ini").save_file() {
                        match std::fs::write(&path, &ed.text) {
                            Ok(()) => shared.toast(tf("Saved a copy in {}.", &[&path.display()]), true),
                            Err(e) => shared.toast(tf("Couldn't save: {}", &[&e]), false),
                        }
                    }
                }
                if ui.button(tr("Open…")).clicked() {
                    if let Some(path) = rfd::FileDialog::new().add_filter("truekeys.ini", &["ini", "txt"]).pick_file() {
                        match crate::app::files::read_text(&path) {
                            Some(t) => {
                                ed.set_text(t);
                                shared.toast(tr("Opened. Look it over on the Controls tab, then Save."), true);
                            }
                            None => shared.toast(tr("Couldn't read that file."), false),
                        }
                    }
                }
            });
        });
    }

    /// The times of the file being edited: (hold, double), for the Help tab's tester.
    pub fn press_times(&self) -> (u64, u64) {
        let get = |k: &str, d: u64| self.ed.as_ref().and_then(|e| e.model.option(k)?.trim().parse().ok()).unwrap_or(d);
        (get("hold_ms", 220), get("double_ms", 250))
    }

    /// Whether the file being edited writes a log, and switching it.
    pub fn log_on(&self) -> Option<bool> {
        Some(self.ed.as_ref()?.model.option("log").is_some_and(|v| v.eq_ignore_ascii_case("on")))
    }

    pub fn set_log(&mut self, on: bool, shared: &mut Shared) {
        if let Some(ed) = self.ed.as_mut() {
            ed.edit(shared, |d| ops::set_option(d, "options", "log", if on { "on" } else { "off" }));
        }
        self.save(shared);
    }
}

/// A slider and its number. While it is dragged or typed in, the value waits here; letting go sets it
/// (one undo step). A value outside the slider's range, set in the file by hand, is kept until moved.
fn slider(ui: &mut egui::Ui, key: &str, current: &str, (lo, hi, step): (f64, f64, f64), decimals: usize, unit: &str) -> Option<String> {
    let id = egui::Id::new(("option-slider", key));
    let start: f64 = current.trim().parse().unwrap_or(lo);
    let mut v: f64 = ui.memory(|m| m.data.get_temp(id)).unwrap_or(start);
    let range = lo.min(start)..=hi.max(start);
    let unit = if unit.is_empty() { String::new() } else { format!(" {unit}") };
    ui.spacing_mut().slider_width = 130.0;
    let r = ui.add(egui::Slider::new(&mut v, range).step_by(step).fixed_decimals(decimals).suffix(unit).trailing_fill(true));
    if r.changed() {
        ui.memory_mut(|m| m.data.insert_temp(id, v));
    }
    let editing = r.dragged() || r.has_focus() || ui.memory(|m| m.focused().is_some()) || ui.input(|i| i.pointer.any_down());
    if editing || ui.memory(|m| m.data.get_temp::<f64>(id)).is_none() {
        return None;
    }
    ui.memory_mut(|m| m.data.remove::<f64>(id));
    if (v - start).abs() < 1e-9 {
        return None;
    }
    let text = format!("{v:.decimals$}");
    Some(if decimals == 0 { text } else { let t = text.trim_end_matches('0'); if t.ends_with('.') { format!("{t}0") } else { t.to_string() } })
}

/// A key box: shows the key; click it, then press the new one (Esc cancels).
fn key_field(ui: &mut egui::Ui, id: &str, current: &str) -> Option<String> {
    let mem = egui::Id::new(("option-key", id));
    let waiting = ui.memory(|m| m.data.get_temp::<bool>(mem)).unwrap_or(false);
    let text = if waiting {
        RichText::new(tr("Press a key…")).color(theme::ACCENT)
    } else if current.trim().is_empty() {
        RichText::new(tr("No key")).color(theme::FAINT)
    } else {
        RichText::new(key_label(&keys::canon_key(current).unwrap_or_else(|| current.to_string()))).color(theme::TEXT)
    };
    let stroke = Stroke::new(1.0_f32, if waiting { theme::ACCENT } else { theme::CAP_EDGE });
    let r = ui.add(egui::Button::new(text).min_size(egui::vec2(130.0, 30.0)).stroke(stroke));
    if !waiting {
        if r.clicked() {
            ui.memory_mut(|m| m.data.insert_temp(mem, true));
        }
        return None;
    }
    ui.ctx().request_repaint();
    let (key, mods, cancel) = ui.input(|i| {
        let mut key = None;
        let mut cancel = false;
        for e in &i.events {
            match e {
                egui::Event::Key { key: egui::Key::Escape, pressed: true, .. } => cancel = true,
                egui::Event::Key { key: k, pressed: true, .. } => key = key.or(keys::key_from_egui(*k)),
                egui::Event::PointerButton { button, pressed: true, .. } => key = key.or(keys::key_from_pointer(*button)),
                _ => {}
            }
        }
        (key, i.modifiers, cancel)
    });
    // A modifier alone counts once it is let go.
    let held = mem.with("mods");
    let before: egui::Modifiers = ui.memory(|m| m.data.get_temp(held)).unwrap_or(egui::Modifiers::NONE);
    let key = key.map(str::to_string).or_else(|| if !mods.any() && before.any() { keys::modifier_keys(before).first().map(|s| s.to_string()) } else { None });
    ui.memory_mut(|m| m.data.insert_temp(held, if key.is_some() || cancel { egui::Modifiers::NONE } else { before | mods }));
    if key.is_some() || cancel {
        ui.memory_mut(|m| m.data.insert_temp(mem, false));
    }
    if cancel { None } else { key }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every option shown is one the default truekeys.ini has, with a value its control can show, and
    /// translated.
    #[test]
    fn the_cards_match_the_file() {
        let m = Model::build(&Doc::parse(crate::editor::default_ini()));
        crate::i18n::TEST_PT.with(|t| t.set(true));
        let mut missing: Vec<&str> = Vec::new();
        for (title, note, opts, _) in CARDS {
            for t in [title, note] {
                missing.extend((!t.is_empty() && tr(t) == *t && *t != "Mouse").then_some(*t));
            }
            for opt in *opts {
                let v = if opt.section == "mouse" { m.mouse_option(opt.key) } else { m.option(opt.key) };
                let v = v.unwrap_or_else(|| panic!("not in the default: {}", opt.key));
                for t in [opt.label, opt.note] {
                    missing.extend((!t.is_empty() && tr(t) == t).then_some(t));
                }
                match &opt.kind {
                    Kind::Slider(lo, hi, ..) => assert!((*lo..=*hi).contains(&v.parse::<f64>().unwrap()), "{}", opt.key),
                    Kind::Switch(on, off) => assert!(v == *on || v == *off, "{} = {v}", opt.key),
                    Kind::Choice(list) => {
                        assert!(list.iter().any(|(x, _)| *x == v), "{} = {v}", opt.key);
                        missing.extend(list.iter().map(|(_, l)| *l).filter(|l| tr(l) == *l));
                    }
                    Kind::Key => assert!(v.is_empty() || keys::canon_key(v).is_some(), "{} = {v}", opt.key),
                }
            }
        }
        crate::i18n::TEST_PT.with(|t| t.set(false));
        assert!(missing.is_empty(), "not translated: {missing:#?}");
    }
}
