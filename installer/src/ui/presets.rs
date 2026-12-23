//! The Presets tab: ready-made sets of keys with what each one changes, and the person's own, with
//! their hotkeys.

use std::collections::BTreeMap;

use crate::i18n::{tf, tr, trn};
use eframe::egui::{self, Color32, RichText};

use super::bindings::BindingsTab;
use super::settings::hotkey_field;
use super::{theme, Shared};
use crate::app::profiles::COLORS;
use crate::editor::doc::Doc;
use crate::editor::keys::key_label;
use crate::editor::model::{self, Model, STATES};
use crate::editor::presets::PRESETS;

/// One key a preset changes: (key, what it does as truekeys ships it, what it does in the preset).
type Change = (String, String, String);

#[derive(Default)]
pub struct PresetsTab {
    /// The profile being renamed, and the name so far.
    renaming: Option<(String, String)>,
    /// The profile waiting for a confirmed delete.
    deleting: Option<String>,
    /// The ready-made preset whose changes are shown.
    open: Option<&'static str>,
    /// Those changes, by situation, once made (and the language they were made in).
    changes: BTreeMap<(&'static str, bool), Vec<(&'static str, Vec<Change>)>>,
}

impl PresetsTab {
    pub fn ui(&mut self, ui: &mut egui::Ui, shared: &mut Shared, bindings: &mut BindingsTab) {
        // Debug builds, for snapshots: TRUEKEYS_SNAPSHOT_PRESET=<id> shows its changes.
        #[cfg(debug_assertions)]
        if let Some(p) = std::env::var("TRUEKEYS_SNAPSHOT_PRESET").ok().and_then(|id| PRESETS.iter().find(|p| p.id == id)) {
            self.open = Some(p.id);
        }
        super::page(ui, 1000.0, |ui| {
            ui.label(RichText::new(tr("Presets")).size(22.0).strong());
            ui.label(theme::muted("A preset is a whole set of keys. Pick one to start from, then change what you like on the Controls tab. Your mouse speed and other settings stay as they are."));
            ui.add_space(12.0);
            self.own(ui, shared, bindings);
            ui.add_space(20.0);
            ui.label(RichText::new(tr("Ready-made")).size(17.0).strong());
            ui.add_space(4.0);
            for p in PRESETS {
                self.ready_made(ui, shared, bindings, p);
                ui.add_space(10.0);
            }
        });
    }

    fn ready_made(&mut self, ui: &mut egui::Ui, shared: &mut Shared, bindings: &mut BindingsTab, p: &'static crate::editor::presets::Preset) {
        let id = format!("builtin:{}", p.id);
        let active = shared.settings.active_profile == id;
        theme::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr(p.label)).size(16.0).strong().color(theme::TEXT));
                if active {
                    theme::pill(ui, "In use", theme::ACCENT);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let b = if active { egui::Button::new(tr("Use again")) } else { theme::primary("Use") };
                    if ui.add_enabled(!shared.busy() && shared.settings.ini_path().is_some(), b).on_hover_text(tr("Put this preset in the game")).clicked() {
                        bindings.ask_switch(id.clone(), shared);
                    }
                    if p.id != "default" {
                        let open = self.open == Some(p.id);
                        if ui.button(tr(if open { "Hide the changes" } else { "See what changes" })).clicked() {
                            self.open = if open { None } else { Some(p.id) };
                        }
                    }
                });
            });
            ui.add(egui::Label::new(RichText::new(tr(p.description)).color(theme::MUTED)).wrap());
            if let Some(c) = p.caution {
                ui.add(egui::Label::new(RichText::new(tr(c)).color(theme::WARN).size(12.5)).wrap());
            }
            if self.open == Some(p.id) {
                ui.add_space(6.0);
                let changes = self.changes.entry((p.id, crate::i18n::pt())).or_insert_with(|| changes(p.id));
                egui::Frame::new().fill(theme::CAP_OFF).corner_radius(8).inner_margin(12).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = 4.0;
                    for (state, keys) in changes.iter() {
                        ui.label(RichText::new(tr(state)).strong().color(theme::TEXT));
                        for (key, before, after) in keys {
                            ui.horizontal(|ui| {
                                ui.allocate_ui_with_layout(egui::vec2(120.0, 24.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                    ui.set_min_width(120.0);
                                    theme::keycap(ui, &key_label(key), 12.0);
                                });
                                ui.label(RichText::new(after).color(theme::TEXT).size(13.5));
                                ui.label(RichText::new(tf("(before: {})", &[before])).color(theme::FAINT).size(12.5));
                            });
                        }
                        ui.add_space(6.0);
                    }
                });
            }
        });
    }

    fn own(&mut self, ui: &mut egui::Ui, shared: &mut Shared, bindings: &mut BindingsTab) {
        theme::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| theme::title(ui, "Your presets", Some("Save the keys you have now under a name, to switch between sets whenever you like, even while you play.")));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                    if ui.button(tr("Import…")).on_hover_text(tr("Add shared presets (.ini files), brought up to this version's defaults")).clicked() {
                        if let Some(files) = rfd::FileDialog::new().add_filter("truekeys preset", &["ini", "txt"]).pick_files() {
                            let (mut n, mut skipped) = (0, Vec::new());
                            for f in files {
                                let stem = f.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                                match crate::app::files::read_text(&f).ok_or_else(|| "unreadable".to_string()).and_then(|t| crate::app::share::read(&stem, &t)) {
                                    Ok(i) if shared.profiles.create(&i.name, &i.text).is_ok() => n += 1,
                                    _ => skipped.push(stem),
                                }
                            }
                            shared.register_hotkeys();
                            let mut msg = trn(n, "Imported 1 preset.", "Imported {} presets.");
                            if !skipped.is_empty() {
                                msg.push(' ');
                                msg.push_str(&tf("Not a truekeys preset: {}.", &[&skipped.join(", ")]));
                            }
                            shared.toast(msg, n > 0);
                        }
                    }
                    if ui.add(theme::primary("Save my keys as a preset")).clicked() {
                        bindings.ask_save_as();
                    }
                });
            });
            ui.add_space(4.0);
            if shared.profiles.list.is_empty() {
                egui::Frame::new().fill(theme::CAP_OFF).corner_radius(8).inner_margin(14).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(theme::muted("None yet. Set up your keys on the Controls tab, then save them here."));
                });
            }
            let ids: Vec<String> = shared.profiles.list.iter().map(|p| p.id.clone()).collect();
            for (i, id) in ids.iter().enumerate() {
                if i > 0 {
                    theme::divider(ui);
                }
                self.profile_row(ui, shared, bindings, id, i, ids.len());
            }
            ui.add_space(10.0);
            theme::divider(ui);
            let cycle = shared.settings.cycle_hotkey.clone();
            theme::row(ui, "Next preset", Some("Switches to the preset after the one in use."), |ui| {
                if let Some(v) = hotkey_field(ui, "cycle", &cycle, shared.hotkey_problem(&cycle).is_some()) {
                    shared.settings.cycle_hotkey = v;
                    shared.save_settings();
                    shared.register_hotkeys();
                }
            });
            if let Some(p) = shared.hotkey_problem(&cycle) {
                ui.label(RichText::new(p).color(theme::WARN).size(12.0));
            }
            let panic = shared.settings.panic_hotkey.clone();
            theme::row(ui, "Undo the last change", Some("Puts back the file as it was before the last save."), |ui| {
                if let Some(v) = hotkey_field(ui, "panic", &panic, shared.hotkey_problem(&panic).is_some()) {
                    shared.settings.panic_hotkey = v;
                    shared.save_settings();
                    shared.register_hotkeys();
                }
            });
            if let Some(p) = shared.hotkey_problem(&panic) {
                ui.label(RichText::new(p).color(theme::WARN).size(12.0));
            }
        });
    }

    fn profile_row(&mut self, ui: &mut egui::Ui, shared: &mut Shared, bindings: &mut BindingsTab, id: &str, i: usize, n: usize) {
        let Some(p) = shared.profiles.get(id).cloned() else { return };
        let active = shared.settings.active_profile == p.id;
        let color = Color32::from_rgb(p.color[0], p.color[1], p.color[2]);
        ui.horizontal(|ui| {
            // Colour: click for the next one.
            let (r, resp) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::click());
            ui.painter().circle_filled(r.center(), 6.0, color);
            if resp.on_hover_text(tr("Change the colour")).clicked() {
                let next = COLORS[(COLORS.iter().position(|c| *c == p.color).unwrap_or(0) + 1) % COLORS.len()];
                let _ = shared.profiles.set_color(&p.id, next);
            }
            match &mut self.renaming {
                Some((rid, name)) if *rid == p.id => {
                    let edit = ui.add(egui::TextEdit::singleline(name).desired_width(220.0));
                    edit.request_focus();
                    if edit.lost_focus() || ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        let name = name.clone();
                        let _ = shared.profiles.rename(&p.id, &name);
                        self.renaming = None;
                    }
                }
                _ => {
                    ui.label(RichText::new(&p.name).color(theme::TEXT).size(15.0));
                    if active {
                        theme::pill(ui, "In use", theme::ACCENT);
                    }
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.menu_button(RichText::new("•••").size(11.0).color(theme::MUTED), |ui| {
                    if ui.button(tr("Rename")).clicked() {
                        self.renaming = Some((p.id.clone(), p.name.clone()));
                        ui.close_menu();
                    }
                    if ui.add_enabled(i > 0, egui::Button::new(tr("Move up"))).clicked() {
                        let _ = shared.profiles.shift(&p.id, -1);
                        ui.close_menu();
                    }
                    if ui.add_enabled(i + 1 < n, egui::Button::new(tr("Move down"))).clicked() {
                        let _ = shared.profiles.shift(&p.id, 1);
                        ui.close_menu();
                    }
                    if ui.button(tr("Export to share…")).clicked() {
                        ui.close_menu();
                        let text = shared.profiles.text(&p.id);
                        super::bindings::export_dialog(shared, &p.name, text.as_deref());
                    }
                    ui.separator();
                    if ui.add(theme::danger("Delete")).clicked() {
                        self.deleting = Some(p.id.clone());
                        ui.close_menu();
                    }
                });
                if self.deleting.as_deref() == Some(p.id.as_str()) {
                    if ui.add(theme::danger("Delete for good")).clicked() {
                        let _ = shared.profiles.remove(&p.id);
                        shared.register_hotkeys();
                        self.deleting = None;
                    }
                    if ui.button(tr("Keep")).clicked() {
                        self.deleting = None;
                    }
                    return;
                }
                if ui.add_enabled(!shared.busy(), egui::Button::new(tr("Use"))).on_hover_text(tr("Put this preset in the game")).clicked() {
                    bindings.ask_switch(p.id.clone(), shared);
                }
                if let Some(v) = hotkey_field(ui, &p.id, &p.hotkey, shared.hotkey_problem(&p.hotkey).is_some()) {
                    let _ = shared.profiles.set_hotkey(&p.id, &v);
                    shared.register_hotkeys();
                }
                if let Some(problem) = shared.hotkey_problem(&p.hotkey) {
                    ui.label(RichText::new(problem).color(theme::WARN).size(12.0));
                }
            });
        });
    }
}

/// The keys a ready-made preset changes, by situation. A situation that only repeats "On foot" isn't
/// listed again for the same change.
fn changes(id: &str) -> Vec<(&'static str, Vec<Change>)> {
    let default = Doc::parse(crate::editor::default_ini());
    let Some((_, text)) = super::builtin_preset(&format!("builtin:{id}")) else { return Vec::new() };
    let (a, b) = (Model::build(&default), Model::build(&Doc::parse(&text)));
    let what = |m: &Model, v: &model::View, k: &str| -> String {
        let rows = v.keys.get(k).map(|s| model::split_extras(v.state, k, model::key_rows(m, s)).0).unwrap_or_default();
        let names: Vec<String> = rows
            .iter()
            .filter(|r| r.kind != model::RowKind::Blocked)
            .map(|r| {
                let l = super::bindings::panel::row_label(r);
                if !r.when.is_empty() { format!("{l} ({})", r.when) } else if r.press == model::Press::Down { l } else { format!("{l} ({})", r.press.name().to_lowercase()) }
            })
            .collect();
        match names.len() {
            0 => tr("nothing").to_string(),
            1..=3 => names.join(", "),
            n => format!("{} +{}", names[..3].join(", "), n - 3),
        }
    };
    let mut out: Vec<(&'static str, Vec<Change>)> = Vec::new();
    for st in STATES {
        let (va, vb) = (model::state_view(&a, st), model::state_view(&b, st));
        let mut keys: Vec<&String> = va.keys.keys().chain(vb.keys.keys()).filter(|k| !crate::editor::keys::is_internal_key(k)).collect();
        keys.sort();
        keys.dedup();
        let list: Vec<Change> = keys
            .into_iter()
            .map(|k| (k.clone(), what(&a, &va, k), what(&b, &vb, k)))
            .filter(|c| c.1 != c.2 && !out.iter().any(|(_, l)| l.contains(c)))
            .collect();
        if !list.is_empty() {
            out.push((st.label, list));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_preset_says_what_it_changes() {
        for p in PRESETS {
            assert_eq!(changes(p.id).is_empty(), p.id == "default", "{}", p.id);
        }
    }
}
