//! The Controls tab: the game's situations in a sidebar, the keyboard and mouse in the middle (each
//! key shows what it does in the chosen one) or the same as a list of functions, and a drawer at the
//! bottom with the selected key (panel.rs), the file's problems and its changes. "Add" opens the
//! dialog in picker.rs; drag a key onto another to swap them. Save writes the game's truekeys.ini (safely, see
//! app::engine).

mod list;
mod options;
pub mod panel;
mod picker;

use crate::i18n::{fold, tf, tr, trn};
use std::collections::BTreeMap;
use std::time::SystemTime;

use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, RichText, Sense, Stroke, Vec2};

use super::{theme, Shared};
use crate::editor::doc::{self, Doc};
use crate::editor::keys::{self, key_label};
use crate::editor::labels::Category;
use crate::editor::model::{self, Model, State, View, WarnKind, Warning, STATES};
use crate::editor::ops::AddTo;
use crate::app::share;
use crate::editor::{actions, layout, ops, presets};

/// The file being edited and its history.
struct Editor {
    doc: Doc,
    text: String,
    model: Model,
    warnings: Vec<Warning>,
    /// The game's truekeys.ini as last read or saved (unsaved changes are the difference).
    base: String,
    /// When the game's file was last read, to notice changes made outside the app.
    stamp: Option<SystemTime>,
    undo: Vec<String>,
    redo: Vec<String>,
    default_model: Model,
    /// The language the labels above were made in.
    pt: bool,
    /// Cached views: (state id) -> (view of this file, view of the default).
    views: BTreeMap<&'static str, (View, View)>,
}

impl Editor {
    fn new(text: String, stamp: Option<SystemTime>) -> Editor {
        let doc = Doc::parse(&text);
        let model = Model::build(&doc);
        let warnings = model::warnings(&model);
        let default_model = Model::build(&Doc::parse(crate::editor::default_ini()));
        Editor { doc, model, warnings, base: text.clone(), text, stamp, undo: Vec::new(), redo: Vec::new(), default_model, pt: crate::i18n::pt(), views: BTreeMap::new() }
    }

    fn dirty(&self) -> bool {
        self.text != self.base
    }

    /// Replaces the text (one undo step).
    fn set_text(&mut self, text: String) {
        if text == self.text {
            return;
        }
        self.undo.push(std::mem::replace(&mut self.text, text));
        if self.undo.len() > 200 {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.rebuild();
    }

    fn rebuild(&mut self) {
        self.doc = Doc::parse(&self.text);
        self.model = Model::build(&self.doc);
        self.warnings = model::warnings(&self.model);
        self.views.clear();
    }

    fn undo(&mut self) {
        if let Some(t) = self.undo.pop() {
            self.redo.push(std::mem::replace(&mut self.text, t));
            self.rebuild();
        }
    }

    fn redo(&mut self) {
        if let Some(t) = self.redo.pop() {
            self.undo.push(std::mem::replace(&mut self.text, t));
            self.rebuild();
        }
    }

    fn views(&mut self, state: &'static State) -> &(View, View) {
        if !self.views.contains_key(state.id) {
            let v = model::state_view(&self.model, state);
            let d = model::state_view(&self.default_model, state);
            self.views.insert(state.id, (v, d));
        }
        &self.views[state.id]
    }

    /// Runs an edit; its notes become toasts.
    fn edit(&mut self, shared: &mut Shared, f: impl FnOnce(&Doc) -> Result<(Doc, Vec<String>), String>) {
        match f(&self.doc) {
            Ok((d, notes)) => {
                for n in notes {
                    shared.toast(n, true);
                }
                self.set_text(d.text());
            }
            Err(e) => shared.toast(e, false),
        }
    }
}

/// The dragged keycap's picture, drawn under the pointer while a key is dragged.
#[derive(Clone)]
struct Ghost {
    cap: String,
    label: String,
    color: Color32,
    size: Vec2,
    /// Where on the key it was grabbed.
    grab: Vec2,
}

#[derive(Clone, Copy, PartialEq)]
enum Drawer {
    Key,
    Issues,
    Changes,
}

/// Waiting for a key press.
#[derive(Clone)]
enum Capture {
    /// The new key for one thing `from` does (a row of the key panel).
    Row { row: model::Row, from: String },
    /// Everything `from` does here changes places with the new key.
    WholeKey { from: String },
    /// The key for an action that has none.
    Assign { action: String },
}

pub struct BindingsTab {
    ed: Option<Editor>,
    load_error: Option<String>,
    loaded_folder: String,
    loaded_generation: u64,
    state: &'static State,
    selected: Option<String>,
    search: String,
    /// The functions as a list instead of the keyboard.
    as_list: Option<bool>,
    drawer: Drawer,
    drawer_open: bool,
    capture: Option<Capture>,
    /// Modifiers held during a capture with no other key yet (a modifier alone is the key).
    capture_mods: egui::Modifiers,
    /// Rows of the key panel shown opened (a group's or the controller button's actions).
    expanded: std::collections::BTreeSet<String>,
    /// Key being dragged on the board, and its picture following the pointer.
    drag: Option<String>,
    ghost: Option<Ghost>,
    picker: Option<picker::Picker>,
    /// "Save as a new preset": the name so far.
    save_as: Option<String>,
    /// A preset to switch to once unsaved changes are dealt with.
    switch_to: Option<String>,
    /// A shared preset being imported: what it is, and the name it will get.
    import: Option<(share::Incoming, String)>,
    show_numpad: bool,
    /// The default file's text (for the Changes view).
    changes_vs_default: bool,
    /// The file changed outside the app while there were unsaved changes here.
    outside_change: bool,
}

impl BindingsTab {
    pub fn new() -> Self {
        #[allow(unused_mut)]
        let mut t = BindingsTab {
            ed: None,
            load_error: None,
            loaded_folder: String::new(),
            loaded_generation: u64::MAX,
            state: &STATES[0],
            selected: None,
            search: String::new(),
            as_list: None,
            drawer: Drawer::Key,
            drawer_open: true,
            capture: None,
            capture_mods: egui::Modifiers::NONE,
            expanded: Default::default(),
            drag: None,
            ghost: None,
            picker: None,
            save_as: None,
            switch_to: None,
            import: None,
            show_numpad: false,
            changes_vs_default: false,
            outside_change: false,
        };
        // Debug builds, for snapshots: TRUEKEYS_SNAPSHOT_STATE=<state id>, TRUEKEYS_SNAPSHOT_KEY=<key>.
        #[cfg(debug_assertions)]
        {
            if let Some(s) = std::env::var("TRUEKEYS_SNAPSHOT_STATE").ok().and_then(|s| model::state(&s)) {
                t.state = s;
            }
            t.selected = std::env::var("TRUEKEYS_SNAPSHOT_KEY").ok();
            match std::env::var("TRUEKEYS_SNAPSHOT_DRAWER").as_deref() {
                Ok("issues") => t.drawer = Drawer::Issues,
                Ok("changes") => t.drawer = Drawer::Changes,
                _ => {}
            }
            // TRUEKEYS_SNAPSHOT_OPEN=<row number>: that row of the key panel opened.
            if let (Ok(n), Some(k)) = (std::env::var("TRUEKEYS_SNAPSHOT_OPEN"), t.selected.clone()) {
                t.expanded.insert(format!("{}|{k}|{n}", t.state.id));
            }
            if let (Ok(q), Some(k)) = (std::env::var("TRUEKEYS_SNAPSHOT_PICKER"), t.selected.clone()) {
                t.open_picker(k, model::Press::Hold);
                if let Some(p) = t.picker.as_mut() {
                    p.query = q;
                }
            }
            t.as_list = std::env::var("TRUEKEYS_SNAPSHOT_LIST").is_ok().then_some(true);
            // TRUEKEYS_SNAPSHOT_IMPORT=<file>: the import dialog for that file.
            if let Some(i) = std::env::var("TRUEKEYS_SNAPSHOT_IMPORT").ok().and_then(|f| {
                let p = std::path::PathBuf::from(f);
                share::read(&p.file_stem()?.to_string_lossy(), &crate::app::files::read_text(&p)?).ok()
            }) {
                let name = i.name.clone();
                t.import = Some((i, name));
            }
            if std::env::var("TRUEKEYS_SNAPSHOT_SAVEAS").is_ok() {
                t.save_as = Some("Driving".into());
            }
            if let (Ok(_), Some(k)) = (std::env::var("TRUEKEYS_SNAPSHOT_CAPTURE"), t.selected.clone()) {
                t.capture = Some(Capture::WholeKey { from: k });
            }
        }
        t
    }

    pub fn dirty(&self) -> bool {
        self.ed.as_ref().is_some_and(Editor::dirty)
    }

    /// Keeps the editor in step with the game's truekeys.ini: loads it, reloads it after a save or
    /// a profile switch, and notices outside changes.
    pub fn sync(&mut self, shared: &mut Shared) {
        let folder = shared.settings.game_folder.trim().to_string();
        let Some(path) = shared.settings.ini_path() else {
            self.ed = None;
            self.load_error = None;
            return;
        };
        // Another language: the labels and problems are made again.
        if let Some(ed) = self.ed.as_mut().filter(|e| e.pt != crate::i18n::pt()) {
            ed.pt = crate::i18n::pt();
            ed.default_model = Model::build(&Doc::parse(crate::editor::default_ini()));
            ed.rebuild();
        }
        let stamp = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
        let reload = folder != self.loaded_folder || shared.ini_generation != self.loaded_generation || self.ed.is_none();
        if reload {
            let saved_ours = folder == self.loaded_folder && self.ed.is_some();
            self.loaded_folder = folder;
            self.loaded_generation = shared.ini_generation;
            match crate::app::files::read_text(&path) {
                Some(text) => {
                    // After our own save: keep the history, take the file as the new base.
                    if let (true, Some(ed)) = (saved_ours, self.ed.as_mut()) {
                        if !ed.dirty() || ed.text == text {
                            ed.base = text.clone();
                            if ed.text != text {
                                ed.text = text;
                                ed.rebuild();
                            }
                            ed.stamp = stamp;
                            self.load_error = None;
                            return;
                        }
                        ed.base = text;
                        ed.stamp = stamp;
                        return;
                    }
                    self.ed = Some(Editor::new(text, stamp));
                    self.load_error = None;
                    // Debug builds, for snapshots: TRUEKEYS_SNAPSHOT_SWAP=<a>,<b> swaps two keys on foot.
                    #[cfg(debug_assertions)]
                    if let Some((a, b)) = std::env::var("TRUEKEYS_SNAPSHOT_SWAP").ok().and_then(|v| v.split_once(',').map(|(a, b)| (a.to_string(), b.to_string()))) {
                        if let Some(ed) = self.ed.as_mut() {
                            ed.edit(shared, |d| ops::swap_keys(d, "foot", &a, &b));
                        }
                    }
                }
                None => {
                    self.ed = None;
                    self.load_error = Some(if path.parent().is_some_and(|p| p.is_dir()) {
                        tr("truekeys isn't installed in the game folder yet. Install it on the Home tab.").into()
                    } else {
                        tr("The game folder can't be read. Choose it again on the Home tab.").into()
                    });
                }
            }
            return;
        }
        // Changed outside the app (an editor, the game writing its default, another tool)?
        if let Some(ed) = self.ed.as_mut() {
            if stamp.is_some() && stamp != ed.stamp {
                ed.stamp = stamp;
                if let Some(text) = crate::app::files::read_text(&path) {
                    if text != ed.base {
                        if ed.dirty() {
                            ed.base = text;
                            self.outside_change = true;
                        } else {
                            ed.base = text.clone();
                            ed.set_text(text);
                            ed.undo.clear();
                            shared.toast(tr("truekeys.ini changed outside the app: loaded the new file."), true);
                        }
                    }
                }
            }
        }
    }

    /// Writes the bindings to the game, and to the preset in use when it is one of yours.
    pub fn save(&mut self, shared: &mut Shared) {
        let Some(ed) = &self.ed else { return };
        match shared.active_preset() {
            Some((id, name, false)) => {
                if let Err(e) = shared.profiles.write_text(&id, &ed.text) {
                    shared.toast(tf("Couldn't update the preset {}: {}", &[&name, &e]), false);
                }
                shared.apply(ed.text.clone(), &name, Some(id));
            }
            _ => shared.apply(ed.text.clone(), tr("Controls"), None),
        }
    }

    /// Opens "Save as a new preset".
    pub fn ask_save_as(&mut self) {
        self.save_as = Some(String::new());
    }

    /// The Preset menu: your presets, the built-in ones, save as new, manage.
    fn preset_menu(&mut self, ui: &mut egui::Ui, shared: &mut Shared) {
        let active = shared.active_preset();
        let dirty = self.dirty();
        let edited = |name: &str| if dirty { tf("{} (edited)", &[&name]) } else { name.to_string() };
        let shown = match &active {
            Some((_, name, _)) => edited(name.as_str()),
            None => tr("No preset").to_string(),
        };
        let active_id = active.as_ref().map(|a| a.0.clone()).unwrap_or_default();
        let mut pick: Option<String> = None;
        egui::ComboBox::from_id_salt("preset-menu").width(if ui.ctx().screen_rect().width() < 1240.0 { 150.0 } else { 230.0 }).truncate().height(420.0).selected_text(RichText::new(shown).color(theme::TEXT)).show_ui(ui, |ui| {
            ui.label(RichText::new(tr("YOUR PRESETS")).size(11.0).color(theme::FAINT));
            if shared.profiles.list.is_empty() {
                ui.label(theme::muted("None yet"));
            }
            for p in shared.profiles.list.clone() {
                let text = if p.hotkey.is_empty() { p.name.clone() } else { format!("{}    {}", p.name, p.hotkey) };
                if ui.selectable_label(active_id == p.id, text).clicked() {
                    pick = Some(p.id.clone());
                }
            }
            ui.separator();
            ui.label(RichText::new(tr("BUILT IN")).size(11.0).color(theme::FAINT));
            for p in presets::PRESETS {
                let id = format!("builtin:{}", p.id);
                let about = [Some(p.description), p.caution].into_iter().flatten().map(tr).collect::<Vec<_>>().join("\n\n");
                if ui.selectable_label(active_id == id, tr(p.label)).on_hover_text(about).clicked() {
                    pick = Some(id);
                }
            }
            ui.separator();
            if ui.selectable_label(false, tr("Save as a new preset…")).clicked() {
                self.save_as = Some(String::new());
            }
            ui.separator();
            if ui.selectable_label(false, tr("Import a preset…")).on_hover_text(tr("Add a preset someone shared (a .ini file). You can also drop the file on this window.")).clicked() {
                if let Some(path) = rfd::FileDialog::new().add_filter("truekeys preset", &["ini", "txt"]).pick_file() {
                    self.open_import(&path, shared);
                }
            }
            if ui.selectable_label(false, tr("Export to share…")).on_hover_text(tr("Save the bindings shown here as a file to share. Anyone can import it, on any truekeys version.")).clicked() {
                export_dialog(shared, active.as_ref().map_or(tr("My keys"), |a| a.1.as_str()), self.ed.as_ref().map(|e| e.text.as_str()));
            }
        });
        if let Some(id) = pick.filter(|id| *id != active_id || dirty) {
            self.ask_switch(id, shared);
        }
    }

    /// Puts a preset in the game; asks first when that would drop keys that are saved nowhere else.
    pub fn ask_switch(&mut self, id: String, shared: &mut Shared) {
        if self.unsaved_keys(shared) {
            self.switch_to = Some(id);
        } else {
            shared.apply_profile(&id);
        }
    }

    /// The keys here are in no preset: edited and not saved, or changed from the preset in use.
    fn unsaved_keys(&self, shared: &Shared) -> bool {
        let Some(ed) = &self.ed else { return false };
        if ed.dirty() {
            return true;
        }
        let text = match shared.active_preset() {
            Some((id, _, true)) => super::builtin_preset(&id).map(|p| presets::keep_personal(&p.1, &ed.text)),
            Some(_) => return false, // saving updates your own preset
            None => None,
        };
        !crate::ini::same_bindings_text(&text.unwrap_or_else(|| presets::keep_personal(crate::editor::default_ini(), &ed.text)), &ed.text)
    }

    /// The dialogs that any tab may open.
    pub fn dialogs(&mut self, ctx: &egui::Context, shared: &mut Shared) {
        self.preset_dialogs(ctx, shared);
        self.import_dialog(ctx, shared);
        // A preset file dropped on the window: import it.
        let dropped: Vec<std::path::PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect());
        if let Some(path) = dropped.first() {
            self.open_import(path, shared);
        }
    }

    /// Reads a shared preset file and opens the import dialog for it.
    pub fn open_import(&mut self, path: &std::path::Path, shared: &mut Shared) {
        let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let Some(raw) = crate::app::files::read_text(path) else {
            shared.toast(tf("Couldn't read {}.", &[&path.display()]), false);
            return;
        };
        match share::read(&stem, &raw) {
            Ok(i) => {
                let name = i.name.clone();
                self.import = Some((i, name));
            }
            Err(e) => shared.toast(e, false),
        }
    }

    /// The import dialog: what the shared preset is and changes, then add it (and use it).
    fn import_dialog(&mut self, ctx: &egui::Context, shared: &mut Shared) {
        let Some((inc, name)) = self.import.as_mut() else { return };
        let mut done: Option<bool> = None; // Some(use it)
        let mut cancel = false;
        let m = egui::Modal::new(egui::Id::new("import")).frame(dialog_frame()).show(ctx, |ui| {
            ui.set_width(540.0);
            ui.label(RichText::new(tr("Import a preset")).size(18.0).strong());
            let made = match (&inc.made_with, &inc.from) {
                (Some(v), _) if v == share::VERSION => tf("Made with truekeys {}, this version.", &[v]),
                (Some(v), _) => tf("Made with truekeys {}. Brought up to this version: its own changes stay, newer fixes come in.", &[v]),
                (None, Some(_)) => tr("Made with an earlier truekeys. Brought up to this version: its own changes stay, newer fixes come in.").to_string(),
                (None, None) => tr("Based on this version's defaults.").to_string(),
            };
            ui.label(theme::muted(made));
            ui.add_space(10.0);
            ui.label(RichText::new(tr("Name")).color(theme::MUTED).size(13.0));
            ui.add(egui::TextEdit::singleline(name).desired_width(f32::INFINITY).margin(egui::vec2(10.0, 8.0)));
            ui.add_space(10.0);
            let n = inc.changed_keys();
            ui.label(RichText::new(if n == 0 { tr("No changes: these are the default keys").to_string() } else { trn(n, "1 key differs from the default", "{} keys differ from the default") }).color(theme::TEXT).size(14.0));
            if n > 0 {
                egui::Frame::new().fill(theme::RAISED).corner_radius(8).inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 6.0;
                        for (section, keys) in &inc.changes {
                            let mut job = egui::text::LayoutJob::default();
                            let font = egui::FontId::proportional(13.0);
                            job.append(&section_label(section), 0.0, egui::TextFormat::simple(font.clone(), theme::MUTED));
                            let names: Vec<String> = keys.iter().map(|k| key_label(k)).collect();
                            job.append(&names.join(", "), 8.0, egui::TextFormat::simple(font, theme::TEXT));
                            job.wrap.max_width = ui.available_width();
                            ui.label(job);
                        }
                    });
                });
            }
            if !inc.problems.is_empty() {
                ui.add_space(8.0);
                ui.label(RichText::new(trn(inc.problems.len(), "truekeys will skip a line of it:", "truekeys will skip {} lines of it:")).color(theme::WARN).size(13.0));
                for p in inc.problems.iter().take(4) {
                    ui.label(RichText::new(p).color(theme::MUTED).size(12.5));
                }
            }
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                let ok = !name.trim().is_empty() && !shared.busy();
                if ui.add_enabled(ok, theme::primary("Add and use")).on_hover_text(tr("Add it to your presets and put it in the game")).clicked() {
                    done = Some(true);
                }
                if ui.add_enabled(!name.trim().is_empty(), egui::Button::new(tr("Add to my presets"))).clicked() {
                    done = Some(false);
                }
                if ui.button(tr("Cancel")).clicked() {
                    cancel = true;
                }
            });
        });
        if m.should_close() {
            cancel = true;
        }
        if cancel {
            self.import = None;
            return;
        }
        let Some(use_it) = done else { return };
        let (inc, name) = self.import.take().unwrap();
        match shared.profiles.create(name.trim(), &inc.text) {
            Ok(p) => {
                shared.register_hotkeys();
                if !use_it {
                    shared.toast(tf("Added {} to your presets.", &[&p.name]), true);
                } else {
                    self.ask_switch(p.id, shared);
                }
            }
            Err(e) => shared.toast(tf("Couldn't add the preset: {}", &[&e]), false),
        }
    }

    /// The dialogs of the Preset menu: a name for a new preset; switching with unsaved changes.
    fn preset_dialogs(&mut self, ctx: &egui::Context, shared: &mut Shared) {
        if let Some(name) = self.save_as.as_mut() {
            let mut done = None;
            let m = egui::Modal::new(egui::Id::new("save-as")).frame(dialog_frame()).show(ctx, |ui| {
                ui.set_width(400.0);
                ui.label(RichText::new(tr("Save as a new preset")).size(18.0).strong());
                ui.label(theme::muted("Your current bindings become a preset of your own. It's put in the game too."));
                ui.add_space(10.0);
                let r = ui.add(egui::TextEdit::singleline(name).hint_text(tr("Driving, Southpaw, My keys…")).desired_width(f32::INFINITY).margin(egui::vec2(10.0, 8.0)));
                r.request_focus();
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    let ok = !name.trim().is_empty();
                    if ui.add_enabled(ok, theme::primary("Save preset")).clicked() || (ok && ui.input(|i| i.key_pressed(egui::Key::Enter))) {
                        done = Some(true);
                    }
                    if ui.button(tr("Cancel")).clicked() {
                        done = Some(false);
                    }
                });
            });
            if m.should_close() {
                done = Some(false);
            }
            match done {
                Some(true) => {
                    let name = name.trim().to_string();
                    self.save_as = None;
                    if let Some(ed) = &self.ed {
                        match shared.profiles.create(&name, &ed.text) {
                            Ok(p) => {
                                shared.register_hotkeys();
                                shared.apply(ed.text.clone(), &p.name, Some(p.id));
                            }
                            Err(e) => shared.toast(tf("Couldn't save the preset: {}", &[&e]), false),
                        }
                    }
                }
                Some(false) => self.save_as = None,
                None => {}
            }
        }
        if let Some(id) = self.switch_to.clone() {
            let mut done = None;
            let m = egui::Modal::new(egui::Id::new("switch")).frame(dialog_frame()).show(ctx, |ui| {
                ui.set_width(520.0);
                ui.label(RichText::new(tr("Switch preset?")).size(18.0).strong());
                ui.label(theme::muted("The keys you have now aren't saved as a preset, and the new preset takes their place. Save them first if you may want them back. (A backup is taken either way.)"));
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if ui.add(theme::primary("Switch")).clicked() {
                        done = Some(true);
                    }
                    if ui.button(tr("Save mine first…")).clicked() {
                        done = Some(false);
                        self.save_as = Some(String::new());
                    }
                    if ui.button(tr("Cancel")).clicked() {
                        done = Some(false);
                    }
                });
            });
            if m.should_close() {
                done = Some(false);
            }
            match done {
                Some(true) => {
                    self.switch_to = None;
                    if let Some(ed) = self.ed.as_mut() {
                        let base = ed.base.clone();
                        ed.set_text(base);
                    }
                    shared.apply_profile(&id);
                }
                Some(false) => self.switch_to = None,
                None => {}
            }
        }
    }

    /// The top bar's part: undo, redo and save (on the other tabs only with something to save), and
    /// the preset menu here.
    pub fn top_bar(&mut self, ui: &mut egui::Ui, shared: &mut Shared, here: bool) {
        let Some(ed) = self.ed.as_mut() else { return };
        let dirty = ed.dirty();
        if !here && !dirty {
            return;
        }
        let save = ui.add_enabled(dirty && !shared.busy(), theme::primary(if shared.busy() { "Saving…" } else { "Save" })).on_hover_text(tr("Write truekeys.ini (Ctrl+S). A backup is taken first."));
        if ui.add_enabled(!ed.redo.is_empty(), egui::Button::new(tr("Redo"))).on_hover_text("Ctrl+Y").clicked() {
            ed.redo();
        }
        if ui.add_enabled(!ed.undo.is_empty(), egui::Button::new(tr("Undo"))).on_hover_text("Ctrl+Z").clicked() {
            ed.undo();
        }
        if dirty {
            ui.label(RichText::new(tr("Unsaved changes")).color(theme::WARN).size(13.0));
        }
        if save.clicked() {
            self.save(shared);
        }
        if !here {
            return;
        }
        ui.add_space(6.0);
        self.preset_menu(ui, shared);
        if ui.ctx().screen_rect().width() >= 1240.0 {
            ui.label(RichText::new(tr("Preset")).color(theme::FAINT).size(13.0));
        }
    }

    pub fn ui(&mut self, ctx: &egui::Context, shared: &mut Shared) {
        if self.ed.is_none() {
            egui::CentralPanel::default().frame(egui::Frame::new().fill(theme::BG)).show(ctx, |ui| {
                super::page(ui, 560.0, |ui| {
                    ui.add_space(ui.available_height() * 0.18);
                    theme::card().show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        theme::title(ui, "No bindings to edit yet", None);
                        ui.label(theme::muted(self.load_error.clone().unwrap_or_else(|| tr("Choose the game folder on the Home tab first. Your keys show up here once truekeys is installed.").into())));
                        ui.add_space(10.0);
                        if ui.add(theme::primary("Go to Home")).clicked() {
                            shared.go = Some(super::Tab::Home);
                        }
                    });
                });
            });
            return;
        }
        self.sidebar(ctx);
        self.drawer(ctx, shared);
        egui::CentralPanel::default().frame(egui::Frame::new().fill(theme::BG).inner_margin(egui::Margin::symmetric(24, 18))).show(ctx, |ui| {
            self.header(ui, shared);
            ui.add_space(10.0);
            let as_list = self.listed(ui.ctx());
            // The keyboard keeps its size; the list wraps to the width.
            egui::ScrollArea::new([!as_list, true]).auto_shrink([false, false]).show(ui, |ui| {
                if as_list {
                    ui.set_max_width(ui.available_width() - 12.0);
                    self.list(ui, shared.settings.advanced);
                } else {
                    self.board(ui, shared);
                    ui.add_space(10.0);
                    self.legend(ui);
                }
            });
        });
        self.capture_overlay(ctx, shared);
        self.picker_dialog(ctx, shared);
    }

    pub fn shortcuts(&mut self, ctx: &egui::Context, shared: &mut Shared) {
        if self.capture.is_some() || ctx.wants_keyboard_input() {
            return;
        }
        let (undo, redo, save) = ctx.input_mut(|i| {
            (
                i.consume_key(egui::Modifiers::COMMAND, egui::Key::Z),
                i.consume_key(egui::Modifiers::COMMAND, egui::Key::Y) || i.consume_key(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::Z),
                i.consume_key(egui::Modifiers::COMMAND, egui::Key::S),
            )
        });
        if let Some(ed) = self.ed.as_mut() {
            if undo {
                ed.undo();
            }
            if redo {
                ed.redo();
            }
            if save && ed.dirty() && !shared.busy() {
                self.save(shared);
            }
        }
    }

    fn sidebar(&mut self, ctx: &egui::Context) {
        let issues: BTreeMap<&str, usize> = self.ed.as_ref().map_or_else(BTreeMap::new, |ed| {
            let mut m = BTreeMap::new();
            // Each problem once, on the first situation it shows in.
            for (_, _, w) in model::grouped(&ed.warnings) {
                if let Some(s) = w.state {
                    *m.entry(s).or_insert(0) += 1;
                }
            }
            m
        });
        egui::SidePanel::left("states")
            .resizable(false)
            .exact_width(212.0)
            .frame(egui::Frame::new().fill(theme::PANEL).inner_margin(egui::Margin { left: 12, right: 12, top: 16, bottom: 12 }).stroke(Stroke::new(1.0_f32, theme::LINE)))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    ui.label(RichText::new(tr("When you are…")).size(15.0).strong().color(theme::TEXT));
                    ui.add(egui::Label::new(RichText::new(tr("Each situation has its own keys.")).size(12.0).color(theme::FAINT)).wrap());
                    ui.add_space(8.0);
                    for group in model::GROUPS {
                        ui.label(RichText::new(tr(group).to_uppercase()).size(11.0).color(theme::FAINT).extra_letter_spacing(0.8));
                        ui.add_space(2.0);
                        for s in STATES.iter().filter(|s| s.group == group) {
                            let selected = std::ptr::eq(self.state, s);
                            if side_item(ui, tr(s.label), selected, issues.get(s.id).copied().unwrap_or(0)).clicked() {
                                self.state = s;
                            }
                        }
                        ui.add_space(14.0);
                    }
                });
            });
    }

    /// The list or the keyboard: as picked, else the keyboard where its caps are readable.
    fn listed(&self, ctx: &egui::Context) -> bool {
        self.as_list.unwrap_or(ctx.screen_rect().width() < 1240.0)
    }

    fn header(&mut self, ui: &mut egui::Ui, shared: &mut Shared) {
        let as_list = self.listed(ui.ctx());
        let narrow = ui.available_width() < 900.0;
        let Some(ed) = self.ed.as_ref() else { return };
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(RichText::new(tr(self.state.label)).size(22.0).strong().color(theme::TEXT));
                if let Some(n) = self.state.note.filter(|_| !narrow) {
                    ui.label(RichText::new(tr(n)).color(theme::MUTED).size(13.0));
                }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let n = model::grouped(&ed.warnings).len();
                let (text, color) = if n == 0 { (tr("No problems").to_string(), theme::GOOD) } else { (trn(n, "1 problem", "{} problems"), theme::WARN) };
                if theme::pill(ui, &text, color).interact(Sense::click()).on_hover_text(tr("Show the problems")).clicked() {
                    self.drawer = Drawer::Issues;
                    self.drawer_open = true;
                }
                ui.add(egui::TextEdit::singleline(&mut self.search).hint_text(tr("Search a function or key")).desired_width(200.0).margin(egui::vec2(10.0, 6.0)));
                if theme::chip(ui, tr("List"), as_list).on_hover_text(tr("Every function and the key that does it")).clicked() {
                    self.as_list = Some(true);
                }
                if theme::chip(ui, tr("Keyboard"), !as_list).clicked() {
                    self.as_list = Some(false);
                }
            });
        });
        // Banners: what waits for the game to close; a change made outside the app.
        if let Some(text) = shared.pending() {
            let (added, removed) = crate::editor::swap::native_diff(&ed.base, &text);
            let n = added.len() + removed.len();
            ui.add_space(8.0);
            banner(ui, theme::ACCENT, &format!("{} {}", trn(n, "One saved change waits for the game to close:", "{} saved changes wait for the game to close:"), tr("the game only reads those keys when it opens.")), None);
        }
        if self.outside_change {
            ui.add_space(8.0);
            let mut reload = false;
            banner(ui, theme::WARN, tr("truekeys.ini was changed outside the app while you had unsaved changes here."), Some(&mut |ui: &mut egui::Ui| {
                if ui.button(tr("Keep mine")).clicked() {
                    self.outside_change = false;
                }
                if ui.button(tr("Load the file")).clicked() {
                    reload = true;
                }
            }));
            if reload {
                if let Some(ed) = self.ed.as_mut() {
                    let base = ed.base.clone();
                    ed.set_text(base);
                }
                self.outside_change = false;
            }
        }
    }

    fn legend(&self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 14.0;
            for c in Category::ALL {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    let (r, p) = ui.allocate_painter(egui::vec2(10.0, 10.0), Sense::hover());
                    p.rect_filled(r.rect, CornerRadius::same(3), cat_color(c));
                    ui.label(RichText::new(tr(c.name())).color(theme::MUTED).size(12.0));
                });
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                let (r, p) = ui.allocate_painter(egui::vec2(10.0, 10.0), Sense::hover());
                p.circle_filled(r.rect.center(), 3.5, theme::ACCENT);
                ui.label(RichText::new(tr("Changed from the default")).color(theme::MUTED).size(12.0));
            });
            for press in [model::Press::Short, model::Press::Hold, model::Press::Double] {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    let (r, p) = ui.allocate_painter(egui::vec2(16.0, 9.0), Sense::hover());
                    panel::press_mark(&p, r.rect, press, theme::MUTED);
                    ui.label(RichText::new(tf("Also has: {}", &[&press.name()])).color(theme::MUTED).size(12.0));
                });
            }
        });
    }

    /// The keyboard, the navigation block, the numpad (when shown) and the mouse.
    fn board(&mut self, ui: &mut egui::Ui, shared: &mut Shared) {
        let state = self.state;
        let search = fold(self.search.trim());
        let Some(ed) = self.ed.as_mut() else { return };
        let (view, def) = ed.views(state);
        let view = view.clone();
        let def = def.clone();
        let numpad_used = view.keys.iter().any(|(k, s)| k.starts_with("Num") && !s.controls.is_empty());
        let numpad = self.show_numpad || numpad_used;

        let avail = ui.available_width().max(700.0);
        // Units: main 15, gap, nav 3, gap, numpad 4, gap, mouse column (3 units).
        let units = 15.0 + 0.3 + 3.0 + if numpad { 0.3 + 4.0 } else { 0.0 } + 0.35 + 2.6;
        let u = (avail / units).clamp(40.0, 76.0);
        // Caps are a little taller than wide: two lines of label under the key's name.
        let h = (u * 1.12).max(50.0);
        let gap = (u * 0.07).max(3.0);
        let origin = ui.cursor().min;
        let mut max = origin;
        let mut cap = |ui: &mut egui::Ui, this: &mut BindingsTab, key: &str, text: &str, rect: Rect| {
            this.keycap(ui, shared, &view, &def, key, text, rect.shrink(gap / 2.0), &search);
        };
        let mut place = |ui: &mut egui::Ui, this: &mut BindingsTab, rows: &[layout::Row], x0: f32| -> Pos2 {
            let mut y = origin.y;
            let mut far = Pos2::new(x0, origin.y);
            for row in rows {
                match row {
                    layout::Row::Gap => y += u * 0.3,
                    layout::Row::Keys(keys) => {
                        let mut x = x0;
                        for k in keys.iter() {
                            let w = k.width * u;
                            if !k.key.is_empty() {
                                cap(ui, this, k.key, k.cap, Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, h)));
                            }
                            x += w;
                        }
                        far.x = far.x.max(x);
                        y += h;
                    }
                }
            }
            far.y = y;
            far
        };
        let a = place(ui, self, layout::MAIN, origin.x);
        let b = place(ui, self, layout::NAV, a.x + u * 0.3);
        let mut right = b.x;
        max.y = max.y.max(a.y).max(b.y);
        if numpad {
            let c = place(ui, self, layout::NUMPAD, b.x + u * 0.3);
            right = c.x;
            max.y = max.y.max(c.y);
        }
        // Mouse: a body outline with its buttons in a column beside it.
        let mx = right + u * 0.35;
        let col_w = u * 2.6;
        let body = Rect::from_min_size(Pos2::new(mx + col_w * 0.36, origin.y), Vec2::new(col_w * 0.28, h * 0.95));
        let p = ui.painter();
        p.rect(body, CornerRadius { nw: 60, ne: 60, sw: 40, se: 40 }, theme::CAP_OFF, Stroke::new(1.0_f32, theme::CAP_EDGE), egui::StrokeKind::Inside);
        p.line_segment([Pos2::new(body.center().x, body.top()), Pos2::new(body.center().x, body.top() + body.height() * 0.42)], Stroke::new(1.0_f32, theme::CAP_EDGE));
        let mut y = body.bottom() + u * 0.2;
        for (key, text) in layout::MOUSE {
            cap(ui, self, key, tr(text), Rect::from_min_size(Pos2::new(mx, y), Vec2::new(col_w, h * 0.72)));
            y += h * 0.72;
        }
        max.y = max.y.max(y);
        max.x = mx + col_w;
        ui.allocate_rect(Rect::from_min_max(origin, max), Sense::hover());
        self.drag_ghost(ui);
        if !numpad_used {
            ui.add_space(6.0);
            ui.checkbox(&mut self.show_numpad, RichText::new(tr("Show the numpad")).color(theme::MUTED).size(12.0));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn keycap(&mut self, ui: &mut egui::Ui, shared: &mut Shared, view: &View, def: &View, key: &str, cap: &str, rect: Rect, search: &str) {
        let slot = view.keys.get(key);
        let rows = match (&self.ed, slot) {
            (Some(ed), Some(s)) => model::key_rows(&ed.model, s),
            _ => Vec::new(),
        };
        let state = self.state;
        let (main, extra) = model::split_extras(state, key, rows.clone());
        let primary = model::headline(state, &main);
        let changed = model::slot_sig(slot) != model::slot_sig(def.keys.get(key));
        let selected = self.selected.as_deref() == Some(key);
        let cap = if key == "Space" { tr("Space") } else { cap };
        let id = ui.id().with(("cap", key));
        let resp = ui.interact(rect, id, Sense::click_and_drag());
        let matches = search.is_empty()
            || fold(key).contains(search)
            || fold(&key_label(key)).contains(search)
            || rows.iter().any(|r| {
                let own = |a: &String| fold(&crate::editor::labels::prettify(a)).contains(search) || fold(a).contains(search);
                fold(&panel::row_label(r)).contains(search) || matches!(&r.kind, model::RowKind::Action(a) if own(a))
            });
        let dim = if matches { 1.0 } else { 0.25 };
        // While a key is dragged, egui reports no hover on the others: use the pointer itself.
        let pointer = ui.input(|i| i.pointer.latest_pos());
        let under_pointer = pointer.is_some_and(|p| rect.contains(p));
        let drop_target = self.drag.as_deref().is_some_and(|d| d != key) && under_pointer;
        let dragged_here = self.drag.as_deref() == Some(key);
        let dim = if dragged_here { dim * 0.35 } else { dim };

        let p = ui.painter();
        let bound = primary.is_some();
        let fill = match (bound, resp.hovered() || drop_target) {
            (true, true) => Color32::from_rgb(0x2f, 0x36, 0x46),
            (true, false) => theme::CAP,
            (false, true) => Color32::from_rgb(0x24, 0x29, 0x35),
            (false, false) => theme::CAP_OFF,
        };
        let edge = if selected && !drop_target { theme::ACCENT } else if bound { theme::CAP_EDGE } else { theme::LINE };
        let r = CornerRadius::same(7);
        p.rect(rect, r, fill.gamma_multiply(dim), Stroke::new(if selected && !drop_target { 2.0_f32 } else { 1.0_f32 }, edge.gamma_multiply(dim)), egui::StrokeKind::Inside);
        if drop_target {
            // Where it lands: a dashed accent outline, as the web editor had.
            let q = rect.shrink(1.5);
            let pts = [q.left_top(), q.right_top(), q.right_bottom(), q.left_bottom(), q.left_top()];
            p.extend(egui::Shape::dashed_line(&pts, Stroke::new(2.5_f32, theme::ACCENT), 6.0, 4.0));
        }
        let pad = 5.0;
        if let Some(c) = primary {
            // Category bar on the left.
            let bar = Rect::from_min_size(rect.min + Vec2::new(3.0, 5.0), Vec2::new(3.0, rect.height() - 10.0));
            p.rect_filled(bar, CornerRadius::same(2), cat_color(c.cat).gamma_multiply(dim));
        }
        let text_x = rect.left() + if bound { 10.0 } else { 7.0 };
        let name_color = if bound { theme::MUTED } else { theme::CAP_OFF_TEXT };
        let label = primary.map(|c| {
            // Dimmer: it only stands in for another key.
            let color = if c.stands_in() { theme::MUTED } else { theme::TEXT };
            (cap_label(&panel::row_label(c)), color)
        });
        let wrap_w = rect.right() - 4.0 - text_x;
        if rect.height() < 40.0 {
            // A short row (the mouse's buttons): name, then the label on the same line.
            let name = ui.painter().layout_no_wrap(cap.to_string(), egui::FontId::proportional(11.0), name_color.gamma_multiply(dim));
            let name_w = name.size().x;
            p.galley(Pos2::new(text_x, rect.center().y - name.size().y / 2.0), name, name_color);
            if let Some((text, color)) = label {
                let g = one_line(ui, text, 12.0, color.gamma_multiply(dim), wrap_w - name_w - 8.0, 1);
                p.galley(Pos2::new(text_x + name_w + 8.0, rect.center().y - g.size().y / 2.0), g, color);
            }
        } else {
            let name_y = rect.top() + pad - 1.0;
            match cap {
                // The arrow keys: drawn, since not every font has the arrows.
                "↑" | "↓" | "←" | "→" => {
                    let c = Pos2::new(text_x + 5.0, name_y + 6.0);
                    let (dx, dy) = match cap { "↑" => (0.0, -1.0), "↓" => (0.0, 1.0), "←" => (-1.0, 0.0), _ => (1.0, 0.0) };
                    let tip = c + Vec2::new(dx, dy) * 4.5;
                    let side = Vec2::new(-dy, dx) * 4.0;
                    let back = c - Vec2::new(dx, dy) * 3.5;
                    p.add(egui::Shape::convex_polygon(vec![tip, back + side, back - side], name_color.gamma_multiply(dim), Stroke::NONE));
                }
                _ => {
                    p.text(Pos2::new(text_x, name_y), egui::Align2::LEFT_TOP, cap, egui::FontId::proportional(10.5), name_color.gamma_multiply(dim));
                }
            }
            if let Some((text, color)) = label {
                // As many rows as the keycap has room for (up to three).
                let room = rect.bottom() - (rect.top() + pad + 14.0) - 3.0;
                let rows = ((room / 13.5).floor() as usize).clamp(1, 3);
                let g = fitted(ui, text, 11.0, color.gamma_multiply(dim), wrap_w, rows);
                p.galley(Pos2::new(text_x, rect.top() + pad + 14.0), g, color);
            }
        }
        // Its other ways of pressing, as little marks along the bottom.
        let mut x = rect.right() - 5.0;
        for press in [model::Press::Double, model::Press::Hold, model::Press::Short] {
            if main.iter().any(|r| r.press == press) {
                let mark = Rect::from_min_size(Pos2::new(x - 15.0, rect.bottom() - 12.0), Vec2::new(15.0, 8.0));
                panel::press_mark(p, mark, press, theme::MUTED.gamma_multiply(dim));
                x -= 19.0;
            }
        }
        if changed {
            p.circle_filled(Pos2::new(rect.right() - pad - 1.0, rect.top() + pad + 3.0), 3.0, theme::ACCENT.gamma_multiply(dim));
        }
        // Hover: everything the key does.
        let resp = if !rows.is_empty() {
            resp.on_hover_ui(|ui| {
                ui.label(RichText::new(format!("{} · {}", key_label(key), tr(self.state.label))).strong());
                for r in &main {
                    ui.horizontal(|ui| {
                        panel::press_icon(ui, r.press, cat_color(r.cat));
                        ui.label(panel::row_label(r));
                        if r.press != model::Press::Down {
                            ui.label(RichText::new(r.press.name()).color(theme::FAINT).size(12.0));
                        }
                    });
                }
                if !extra.is_empty() {
                    ui.label(RichText::new(trn(extra.len(), "1 extra function of the game", "{} extra functions of the game")).color(theme::FAINT).size(12.0));
                }
                ui.label(RichText::new(tr("Click to change. Drag onto another key to swap them.")).color(theme::FAINT).size(12.0));
            })
        } else {
            resp
        };
        if resp.clicked() {
            self.selected = Some(key.to_string());
            self.drawer = Drawer::Key;
            self.drawer_open = true;
        }
        if resp.drag_started() && bound {
            self.drag = Some(key.to_string());
            self.ghost = Some(Ghost {
                cap: cap.to_string(),
                label: primary.map(|c| cap_label(&panel::row_label(c))).unwrap_or_default(),
                color: primary.map_or(theme::CAP_EDGE, |c| cat_color(c.cat)),
                // A long key (the space bar) is shown at a key-ish size under the pointer.
                size: Vec2::new(rect.width().min(rect.height() * 2.4), rect.height()),
                grab: pointer.map_or(Vec2::ZERO, |p| (p - rect.min).min(Vec2::new(rect.height() * 2.4 - 12.0, rect.height()))),
            });
        }
        // Drop: swap the dragged key with this one.
        if let Some(from) = self.drag.clone() {
            if ui.input(|i| i.pointer.any_released()) && under_pointer && from != key {
                let state = self.state.id;
                let to = key.to_string();
                if let Some(ed) = self.ed.as_mut() {
                    // A swap's notes (which section a key falls back to) are noise here.
                    ed.edit(shared, |d| ops::swap_keys(d, state, &from, &to).map(|(d, _)| (d, Vec::new())));
                }
                self.selected = Some(to);
                self.drag = None;
                self.ghost = None;
            }
        }
    }

    /// The dragged key's picture under the pointer, above everything; let go anywhere else and
    /// nothing changes.
    fn drag_ghost(&mut self, ui: &mut egui::Ui) {
        if self.drag.is_none() {
            return;
        }
        if ui.input(|i| i.pointer.any_released() || !i.pointer.any_down()) {
            self.drag = None;
            self.ghost = None;
            return;
        }
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        ui.ctx().request_repaint();
        let (Some(g), Some(pos)) = (self.ghost.clone(), ui.input(|i| i.pointer.latest_pos())) else { return };
        let rect = Rect::from_min_size(pos - g.grab, g.size);
        let p = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::new("drag-ghost")));
        p.add(egui::epaint::RectShape::filled(rect.translate(Vec2::new(0.0, 6.0)), CornerRadius::same(8), Color32::from_black_alpha(70)).with_blur_width(14.0));
        p.rect(rect, CornerRadius::same(7), theme::CAP.gamma_multiply(0.92), Stroke::new(1.5_f32, theme::ACCENT), egui::StrokeKind::Inside);
        p.rect_filled(Rect::from_min_size(rect.min + Vec2::new(3.0, 5.0), Vec2::new(3.0, rect.height() - 10.0)), CornerRadius::same(2), g.color);
        p.text(rect.min + Vec2::new(10.0, 4.0), egui::Align2::LEFT_TOP, &g.cap, egui::FontId::proportional(10.5), theme::MUTED);
        let galley = fitted(ui, g.label.clone(), 11.0, theme::TEXT, rect.width() - 14.0, 2);
        p.galley(rect.min + Vec2::new(10.0, 19.0), galley, theme::TEXT);
    }

    fn drawer(&mut self, ctx: &egui::Context, shared: &mut Shared) {
        let n_issues = self.ed.as_ref().map_or(0, |e| model::grouped(&e.warnings).len());
        let n_changes = self.ed.as_ref().map_or(0, |e| doc::diff_hunks(&e.base, &e.text, 0).iter().map(|h| h.iter().filter(|l| l.kind != ' ').count()).sum());
        egui::TopBottomPanel::bottom("drawer")
            .resizable(self.drawer_open)
            .min_height(if self.drawer_open { 180.0 } else { 0.0 })
            .default_height(262.0)
            .max_height(520.0)
            .frame(egui::Frame::new().fill(theme::PANEL).stroke(Stroke::new(1.0_f32, theme::LINE)).inner_margin(egui::Margin { left: 20, right: 20, top: 8, bottom: 12 }))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    for (d, name) in [(Drawer::Key, tr("Selected key").to_string()), (Drawer::Issues, count_label(tr("Problems"), n_issues)), (Drawer::Changes, count_label(tr("Unsaved changes"), n_changes))] {
                        if super::tab_button(ui, &name, self.drawer == d && self.drawer_open).clicked() {
                            if self.drawer == d {
                                self.drawer_open = !self.drawer_open;
                            } else {
                                self.drawer = d;
                                self.drawer_open = true;
                            }
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(theme::ghost(RichText::new(tr(if self.drawer_open { "Hide" } else { "Show" })).color(theme::MUTED))).clicked() {
                            self.drawer_open = !self.drawer_open;
                        }
                    });
                });
                if !self.drawer_open {
                    return;
                }
                ui.add_space(6.0);
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| match self.drawer {
                    Drawer::Key => self.key_panel(ui, shared),
                    Drawer::Issues => self.issues_panel(ui, shared),
                    Drawer::Changes => self.changes_panel(ui),
                });
            });
    }

    fn changes_panel(&mut self, ui: &mut egui::Ui) {
        let Some(ed) = self.ed.as_ref() else { return };
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.changes_vs_default, false, tr("Unsaved changes"));
            ui.selectable_value(&mut self.changes_vs_default, true, tr("Everything changed from the default"));
        });
        ui.add_space(6.0);
        let (a, b) = if self.changes_vs_default { (crate::editor::default_ini(), ed.text.as_str()) } else { (ed.base.as_str(), ed.text.as_str()) };
        let hunks = doc::diff_hunks(a, b, 1);
        if hunks.is_empty() {
            ui.label(theme::muted(if self.changes_vs_default { "Your file is the default." } else { "Nothing unsaved." }));
            return;
        }
        egui::Frame::new().fill(theme::CAP_OFF).corner_radius(8).inner_margin(10).show(ui, |ui| {
            ui.set_width(ui.available_width());
            for (i, h) in hunks.iter().enumerate() {
                if i > 0 {
                    ui.label(RichText::new("…").color(theme::FAINT));
                }
                for l in h {
                    let (prefix, color) = match l.kind {
                        '+' => ("+ ", theme::GOOD),
                        '-' => ("− ", theme::BAD),
                        _ => ("  ", theme::FAINT),
                    };
                    ui.label(RichText::new(format!("{prefix}{}", l.text)).monospace().size(12.0).color(color));
                }
            }
        });
    }

}

/// Saves bindings as a file to share (a save dialog for `<name>.ini`).
pub fn export_dialog(shared: &mut Shared, name: &str, text: Option<&str>) {
    let Some(text) = text else { return };
    let file: String = name.chars().map(|c| if r#"\/:*?"<>|"#.contains(c) || c.is_control() { '_' } else { c }).collect();
    if let Some(path) = rfd::FileDialog::new().add_filter("truekeys preset", &["ini"]).set_file_name(format!("{}.ini", file.trim())).save_file() {
        match std::fs::write(&path, share::export_text(name, text)) {
            Ok(()) => shared.toast(tf("Saved in {}. Anyone can import it.", &[&path.display()]), true),
            Err(e) => shared.toast(tf("Couldn't save: {}", &[&e]), false),
        }
    }
}

/// A truekeys.ini section in plain words (the state it is, or its name).
fn section_label(section: &str) -> String {
    match section {
        "native" => tr("The game's own keys").into(),
        "options" => tr("Options").into(),
        "mouse" => "Mouse".into(),
        "groups" => tr("Groups").into(),
        "common" => tr("Every situation").into(),
        "vehicle" => tr("Vehicles").into(),
        s => STATES.iter().find(|st| st.sections[0] == s).map_or_else(|| format!("[{s}]"), |st| tr(st.label).to_string()),
    }
}

/// The frame of every dialog.
fn dialog_frame() -> egui::Frame {
    egui::Frame::new().fill(theme::PANEL).stroke(Stroke::new(1.0_f32, theme::LINE)).corner_radius(14).inner_margin(20)
}

/// A label short enough for a keycap: without the group in front ("Boat: aim" as "Aim": the situation
/// says it), without "(…)", "Weapon slot 3" as "Slot 3", "Acts as C (…)" as
/// "As C". The drawer and the hover show the whole label.
fn cap_label(label: &str) -> String {
    let capital = |s: &str| {
        let mut ch = s.chars();
        ch.next().map(|f| f.to_uppercase().chain(ch).collect::<String>()).unwrap_or_default()
    };
    let mut s = label.to_string();
    if let Some(i) = s.find(" (") {
        s.truncate(i);
    }
    if let Some((_, r)) = s.split_once(": ") {
        s = capital(r);
    }
    for p in if crate::i18n::pt() { &[][..] } else { &["Vehicle ", "Game menu ", "Menu ", "Minigame ", "Wheel "][..] } {
        if let Some(r) = s.strip_prefix(*p).filter(|r| !r.is_empty()) {
            s = capital(r);
            break;
        }
    }
    for (long, short) in [("Weapon slot ", "Slot "), ("Acts as ", "As "), ("Espaço de arma ", "Arma "), ("Igual a ", "Como ")] {
        if let Some(rest) = s.strip_prefix(long) {
            return format!("{short}{rest}");
        }
    }
    s
}

fn count_label(name: &str, n: usize) -> String {
    if n == 0 { name.to_string() } else { format!("{name} ({n})") }
}

pub fn cat_color(c: Category) -> Color32 {
    let [r, g, b] = c.rgb();
    Color32::from_rgb(r, g, b)
}

/// Text wrapped to at most `rows` rows of `width`, ending in "…" when it doesn't fit.
fn one_line(ui: &egui::Ui, text: String, size: f32, color: Color32, width: f32, rows: usize) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple(text, egui::FontId::proportional(size), color, width.max(10.0));
    job.wrap.max_rows = rows;
    job.wrap.break_anywhere = false;
    job.wrap.overflow_character = Some('…');
    ui.fonts(|f| f.layout_job(job))
}

/// Like [`one_line`], but a word wider than `width` makes the text smaller
/// instead of breaking the word (down to 8.5 px).
fn fitted(ui: &egui::Ui, text: String, size: f32, color: Color32, width: f32, rows: usize) -> std::sync::Arc<egui::Galley> {
    // Each size measured (glyphs snap to pixels, so widths don't scale evenly at small sizes).
    let widest = |sz: f32| text.split_whitespace().map(|w| ui.fonts(|f| f.layout_no_wrap(w.to_string(), egui::FontId::proportional(sz), color).size().x)).fold(0.0_f32, f32::max);
    let mut sz = size;
    while sz > 8.5 && widest(sz) > width - 1.0 {
        sz -= 0.5;
    }
    one_line(ui, text, sz, color, width, rows)
}

/// A sidebar item: text, a count of issues, a filled background when selected.
fn side_item(ui: &mut egui::Ui, text: &str, selected: bool, issues: usize) -> egui::Response {
    let h = 32.0;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), h), Sense::click());
    let p = ui.painter();
    if selected {
        p.rect_filled(rect, CornerRadius::same(8), theme::CAP);
        p.rect_filled(Rect::from_min_size(rect.min + Vec2::new(0.0, 8.0), Vec2::new(3.0, h - 16.0)), CornerRadius::same(2), theme::ACCENT);
    } else if resp.hovered() {
        p.rect_filled(rect, CornerRadius::same(8), theme::RAISED);
    }
    p.text(rect.left_center() + Vec2::new(14.0, 0.0), egui::Align2::LEFT_CENTER, text, egui::FontId::proportional(14.0), if selected { theme::TEXT } else { theme::MUTED });
    if issues > 0 {
        let c = rect.right_center() - Vec2::new(16.0, 0.0);
        p.circle_filled(c, 9.0, theme::WARN.gamma_multiply(0.2));
        p.text(c, egui::Align2::CENTER_CENTER, issues.to_string(), egui::FontId::proportional(11.0), theme::WARN);
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A coloured strip with a message and optional buttons.
fn banner(ui: &mut egui::Ui, color: Color32, text: &str, buttons: Option<&mut dyn FnMut(&mut egui::Ui)>) {
    egui::Frame::new().fill(color.gamma_multiply(0.12)).stroke(Stroke::new(1.0_f32, color.gamma_multiply(0.4))).corner_radius(8).inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.add(egui::Label::new(RichText::new(text).color(theme::TEXT)).wrap());
            if let Some(b) = buttons {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| b(ui));
            }
        });
    });
}
