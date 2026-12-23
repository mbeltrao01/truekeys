//! The Settings tab: the mouse, times, special keys and the rest of truekeys.ini's options (cards in
//! bindings/options.rs, since they edit the same file), the app's own settings, and backups.

use crate::i18n::{tf, tr, trn};
use eframe::egui::{self, RichText};

use super::bindings::BindingsTab;
use super::{theme, Shared};
use crate::app::{backups, hotkeys};

#[derive(Default)]
pub struct SettingsTab {
    show_backups: bool,
    /// Linux: whether truekeys is in the app menu (read once, again after a change).
    #[cfg(not(windows))]
    desktop: Option<crate::app::desktop::State>,
}

impl SettingsTab {
    pub fn ui(&mut self, ui: &mut egui::Ui, shared: &mut Shared, bindings: &mut BindingsTab) {
        super::page(ui, 1120.0, |ui| {
            ui.label(RichText::new(tr("Settings")).size(22.0).strong());
            ui.label(theme::muted("Change something and click Save at the top. With the game open it works right away."));
            ui.add_space(12.0);
            let two = ui.available_width() >= 860.0;
            ui.columns(if two { 2 } else { 1 }, |cols| {
                bindings.option_cards(&mut cols[0], shared, true);
                let right = if two { 1 } else { 0 };
                bindings.option_cards(&mut cols[right], shared, false);
                cols[right].add_space(12.0);
                self.app(&mut cols[0], shared);
                cols[0].add_space(12.0);
                self.backups(&mut cols[right], shared);
            });
            #[cfg(not(windows))]
            {
                ui.add_space(12.0);
                self.desktop(ui, shared);
            }
        });
    }

    /// Linux: the app menu entry, which also gives the window its taskbar icon on Wayland.
    #[cfg(not(windows))]
    fn desktop(&mut self, ui: &mut egui::Ui, shared: &mut Shared) {
        use crate::app::desktop::{self, State};
        let state = self.desktop.get_or_insert_with(desktop::state).clone();
        let mut done: Option<(Result<(), String>, &str)> = None;
        theme::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::title(ui, "This computer", None);
            let note = match state {
                State::Missing => "Puts truekeys in your app menu and its icon in the taskbar: a .desktop file and icon in ~/.local/share.",
                State::Current => "In your app menu, with its icon in the taskbar. Remove takes both away again.",
                State::Outdated => "Out of date: an older icon, or it starts another copy of truekeys. Update fixes both.",
            };
            theme::row(ui, "App menu and taskbar icon", Some(note), |ui| match state {
                State::Missing => {
                    if ui.add(theme::primary("Add")).clicked() {
                        done = Some((desktop::add(), "Added to your app menu. Restart truekeys to see its icon in the taskbar."));
                    }
                }
                State::Current => {
                    if ui.button(tr("Remove")).clicked() {
                        done = Some((desktop::remove(), "Removed from your app menu."));
                    }
                }
                State::Outdated => {
                    if ui.button(tr("Remove")).clicked() {
                        done = Some((desktop::remove(), "Removed from your app menu."));
                    }
                    if ui.add(theme::primary("Update")).clicked() {
                        done = Some((desktop::add(), "Updated. Restart truekeys to see the new icon in the taskbar."));
                    }
                }
            });
        });
        if let Some((result, ok)) = done {
            match result {
                Ok(()) => shared.toast(tr(ok), true),
                Err(e) => shared.toast(tf("Couldn't change the app menu: {}", &[&e]), false),
            }
            self.desktop = None;
        }
    }

    /// The app itself.
    fn app(&mut self, ui: &mut egui::Ui, shared: &mut Shared) {
        theme::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::title(ui, "This app", Some("These apply at once, no need to save."));
            let folder = shared.settings.game_folder.clone();
            theme::row(ui, "Game folder", Some(if folder.is_empty() { "Not chosen yet: see the Home tab." } else { &folder }), |_| {});
            theme::divider(ui);
            theme::row(ui, "Language", None, |ui| {
                let mut language = shared.settings.language.clone();
                let name = |l: &str| match l { "en" => "English", "pt" => "Português (Brasil)", _ => tr("Same as the system") };
                egui::ComboBox::from_id_salt("language").selected_text(name(&language)).show_ui(ui, |ui| {
                    for l in ["auto", "en", "pt"] {
                        ui.selectable_value(&mut language, l.to_string(), name(l));
                    }
                });
                if language != shared.settings.language {
                    crate::i18n::set(&language);
                    shared.settings.language = language;
                    shared.save_settings();
                }
            });
            theme::divider(ui);
            let mut rollback = shared.settings.auto_rollback;
            theme::row(ui, "Undo a save the game rejects", Some("If something in the new file is wrong, the old one comes back on its own."), |ui| {
                if theme::toggle(ui, &mut rollback).changed() {
                    shared.settings.auto_rollback = rollback;
                    shared.save_settings();
                }
            });
            theme::divider(ui);
            let mut advanced = shared.settings.advanced;
            theme::row(ui, "Advanced mode", Some("Shows the technical names used in truekeys.ini, for those who edit the file by hand."), |ui| {
                if theme::toggle(ui, &mut advanced).changed() {
                    shared.settings.advanced = advanced;
                    shared.save_settings();
                }
            });
        });
    }

    fn backups(&mut self, ui: &mut egui::Ui, shared: &mut Shared) {
        theme::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::title(ui, "Backups", Some("Before every save the app keeps a copy of your keys. You can go back to any of them."));
            let dir = shared.backups_dir();
            let list = backups::list(&dir);
            theme::row(ui, &trn(list.len(), "1 copy kept", "{} copies kept"), Some(&tf("The newest {} stay.", &[&shared.settings.backups_keep])), |ui| {
                if ui.button(tr("Open folder")).clicked() {
                    let _ = std::fs::create_dir_all(&dir);
                    open_folder(&dir);
                }
                if ui.add_enabled(!list.is_empty(), egui::Button::new(tr(if self.show_backups { "Hide" } else { "Restore…" }))).clicked() {
                    self.show_backups = !self.show_backups;
                }
            });
            if self.show_backups {
                ui.add_space(6.0);
                egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                    for b in list.iter().take(30) {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(ago(b.modified)).color(theme::TEXT));
                            let label = b.name.trim_start_matches("truekeys.ini.").trim_end_matches(".bak");
                            let what = label.split_once('-').and_then(|(_, r)| r.split_once('-')).map(|(_, r)| r.replace('_', " ")).unwrap_or_default();
                            ui.label(RichText::new(what).color(theme::FAINT).size(12.0));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.add_enabled(!shared.busy(), egui::Button::new(tr("Restore"))).clicked()
                                    && backups::is_backup(&dir, &b.path) {
                                        if let Some(text) = crate::app::files::read_text(&b.path) {
                                            shared.apply(text, tr("Backup"), None);
                                        }
                                    }
                            });
                        });
                    }
                });
            }
        });
    }
}

/// "3 minutes ago" for a time.
pub fn ago(t: std::time::SystemTime) -> String {
    let s = std::time::SystemTime::now().duration_since(t).map_or(0, |d| d.as_secs());
    let n = |unit: u64| (s / unit) as usize;
    match s {
        0..=59 => tr("Just now").into(),
        60..=3599 => trn(n(60), "1 minute ago", "{} minutes ago"),
        3600..=86_399 => trn(n(3600), "1 hour ago", "{} hours ago"),
        _ => trn(n(86_400), "1 day ago", "{} days ago"),
    }
}

pub fn open_folder(dir: &std::path::Path) {
    #[cfg(windows)]
    let cmd = "explorer";
    #[cfg(not(windows))]
    let cmd = "xdg-open";
    let _ = std::process::Command::new(cmd).arg(dir).spawn();
}

/// A hotkey box: shows the hotkey; click it, then press the keys. Esc cancels, Backspace clears.
/// Returns the new hotkey text when it changed ("" when cleared).
pub fn hotkey_field(ui: &mut egui::Ui, id: &str, current: &str, problem: bool) -> Option<String> {
    let mem_id = egui::Id::new(("hotkey-capture", id));
    let capturing = ui.memory(|m| m.data.get_temp::<bool>(mem_id).unwrap_or(false));
    let text = if capturing {
        RichText::new(tr("Press keys…")).color(theme::ACCENT)
    } else if current.is_empty() {
        RichText::new(tr("Set hotkey")).color(theme::FAINT)
    } else {
        RichText::new(current).monospace().color(if problem { theme::WARN } else { theme::TEXT })
    };
    let b = egui::Button::new(text).min_size(egui::vec2(120.0, 30.0)).stroke(egui::Stroke::new(1.0_f32, if capturing { theme::ACCENT } else { theme::CAP_EDGE }));
    let resp = ui.add(b).on_hover_text(tr("Click, then press the keys (Esc: cancel, Backspace: none)"));
    if resp.clicked() {
        ui.memory_mut(|m| m.data.insert_temp(mem_id, !capturing));
    }
    if !capturing {
        return None;
    }
    if resp.clicked_elsewhere() {
        ui.memory_mut(|m| m.data.insert_temp(mem_id, false));
        return None;
    }
    let pressed = ui.input(|i| {
        i.events.iter().find_map(|e| match e {
            egui::Event::Key { key, pressed: true, modifiers, .. } => Some((*key, *modifiers)),
            _ => None,
        })
    });
    let (key, mods) = pressed?;
    ui.memory_mut(|m| m.data.insert_temp(mem_id, false));
    match key {
        egui::Key::Escape => None,
        egui::Key::Backspace | egui::Key::Delete => Some(String::new()),
        k => {
            let mut parts = Vec::new();
            if mods.ctrl {
                parts.push("Ctrl");
            }
            if mods.alt {
                parts.push("Alt");
            }
            if mods.shift {
                parts.push("Shift");
            }
            parts.push(k.name());
            match hotkeys::normalize(&parts.join("+")) {
                Ok(n) => Some(n),
                Err(e) => {
                    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("hotkey-error"), e));
                    None
                }
            }
        }
    }
}
