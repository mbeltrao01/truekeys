//! The Home tab: where things stand. Not set up yet: three steps (folder, install, play). Set up:
//! what to do next. Uninstalling and the hosts' switches are under "More options".

use crate::i18n::{tf, tr};
use std::path::PathBuf;
use std::sync::mpsc;

use eframe::egui::{self, RichText};

use super::{theme, Shared, Tab};
use crate::core::{self, Loader, Status};
use crate::pengvin;

/// A status in words, and whether it is good news.
pub fn describe(s: &Status) -> (String, bool) {
    let Some(game) = &s.game else {
        return (tr("No supported game exe in this folder. Pick the folder that has the game's .exe.").into(), false);
    };
    let game = core::file_name(game);
    let extra = match (s.pengvin(), s.vodka) {
        (true, true) => tr("It is set up for PengVIn and VODKA too."),
        (true, false) => tr("It is set up for PengVIn too."),
        (false, true) => tr("It is set up for VODKA too."),
        (false, false) => "",
    };
    let extra = if extra.is_empty() { String::new() } else { format!(" {extra}") };
    match s.loader {
        Loader::Truekeys { current: true } => (tf("truekeys is installed and up to date ({}).", &[&game]) + &extra, true),
        Loader::Truekeys { current: false } => (tf("An older truekeys is installed ({}). Update to this version.", &[&game]) + &extra, true),
        Loader::Original => (tf("Supported game found ({}). Ready to install.", &[&game]), true),
        Loader::Missing if s.original_kept => (tf("Supported game found ({}). Ready to install.", &[&game]), true),
        Loader::Missing => (tf("The game's {} is missing: restore the game's files first.", &[&core::LOADER]), false),
        Loader::Unknown => (tf("{} here isn't the game's own (another mod?). Put the game's file back first.", &[&core::LOADER]), false),
    }
}

enum Job {
    Inspect,
    Install,
    Uninstall,
}

/// A finished job: the folder's status after it, and its log.
struct Done {
    status: Result<Status, String>,
    log: Vec<String>,
    error: Option<String>,
}

pub struct InstallTab {
    folder: String,
    /// Set up for PengVIn too, once the user has picked (shown on Linux). Until then: as the folder
    /// has it.
    pengvin: Option<bool>,
    /// The same for VODKA (shown everywhere).
    vodka: Option<bool>,
    status: Option<Result<Status, String>>,
    log: Vec<String>,
    busy: Option<mpsc::Receiver<Done>>,
    started: bool,
    confirm_uninstall: bool,
}

impl InstallTab {
    pub fn new() -> Self {
        InstallTab { folder: String::new(), pengvin: None, vodka: None, status: None, log: Vec::new(), busy: None, started: false, confirm_uninstall: false }
    }

    fn run(&mut self, job: Job, ctx: &egui::Context) {
        let dir = PathBuf::from(self.folder.trim());
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        let on_pengvin = self.pengvin;
        let on_vodka = self.vodka;
        std::thread::spawn(move || {
            let mut log = Vec::new();
            let config = pengvin::config();
            let config = config.as_deref();
            let error = match job {
                Job::Inspect => None,
                Job::Install => core::install(&dir, on_pengvin, on_vodka, config, &mut log).err(),
                Job::Uninstall => core::uninstall(&dir, config, &mut log).err(),
            };
            let status = core::inspect(&dir).map_err(|e| tf("Can't read {}: {}", &[&dir.display(), &e]));
            let _ = tx.send(Done { status, log, error });
            ctx.request_repaint();
        });
        self.busy = Some(rx);
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, shared: &mut Shared) {
        let ctx = ui.ctx().clone();
        if !self.started {
            self.started = true;
            self.folder = shared.settings.game_folder.clone();
            if !self.folder.trim().is_empty() {
                self.run(Job::Inspect, &ctx);
            }
        }
        if let Some(rx) = &self.busy {
            if let Ok(done) = rx.try_recv() {
                self.busy = None;
                // A folder with the game in it becomes the app's game folder (the Controls tab's too).
                if done.status.as_ref().is_ok_and(|s| s.game.is_some()) && shared.settings.game_folder != self.folder.trim() {
                    shared.settings.game_folder = self.folder.trim().to_string();
                    shared.save_settings();
                }
                self.status = Some(done.status);
                if !done.log.is_empty() || done.error.is_some() {
                    self.log = done.log;
                    if let Some(e) = done.error {
                        let e = tf("Stopped: {}", &[&e]);
                        shared.toast(e.clone(), false);
                        self.log.push(e);
                    } else if let Some(last) = self.log.last() {
                        shared.toast(last.clone(), true);
                    }
                }
            }
        }
        let busy = self.busy.is_some();

        let st = self.status.as_ref().and_then(|s| s.as_ref().ok()).cloned();
        let ready = st.as_ref().is_some_and(|s| s.up_to_date());
        super::page(ui, 860.0, |ui| {
            super::logo::show(ui, super::logo::Kind::Install);
            if ready {
                self.ready(ui, shared);
            } else {
                ui.label(RichText::new(tr("Play with keyboard and mouse")).size(22.0).strong());
                ui.label(theme::muted("truekeys gives the game real keyboard and mouse controls. Set it up once, in three steps."));
            }
            ui.add_space(14.0);

            if ready {
                // Done already: out of the way, for changing the folder, reinstalling or uninstalling.
                egui::CollapsingHeader::new(theme::muted("Game folder, reinstall, uninstall")).id_salt("setup").show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    self.setup(ui, st.as_ref(), busy, &ctx);
                });
                return;
            }
            self.setup(ui, st.as_ref(), busy, &ctx);
            ui.add_space(10.0);

            // 3. Play.
            step(ui, 3, false, "Open the game and play", "Start it the way you always do. This app can stay closed: truekeys runs with the game. Open it only to change something.", |ui| {
                if shared.running {
                    status_line(ui, tr("The game is open now, with truekeys working."), theme::GOOD);
                }
            });
        });
    }

    /// The steps that set truekeys up: the folder, then installing.
    fn setup(&mut self, ui: &mut egui::Ui, st: Option<&Status>, busy: bool, ctx: &egui::Context) {
        let found = st.is_some_and(|s| s.game.is_some());
        let ready = st.is_some_and(|s| s.up_to_date());
        // 1. The folder.
        step(ui, 1, found, "Where is the game?", "Choose the folder that has the game's .exe.", |ui| {
            ui.horizontal(|ui| {
                let w = ui.available_width() - 110.0;
                let edit = ui.add_enabled(!busy, egui::TextEdit::singleline(&mut self.folder).hint_text(tr("The folder with the game's .exe")).desired_width(w).margin(egui::vec2(8.0, 6.0)));
                if edit.lost_focus() && !self.folder.trim().is_empty() {
                    self.run(Job::Inspect, ctx);
                }
                if ui.add_enabled(!busy, egui::Button::new(tr("Browse…")).min_size(egui::vec2(92.0, 30.0))).clicked() {
                    if let Some(p) = rfd::FileDialog::new().set_title(tr("The game folder")).pick_folder() {
                        self.folder = p.display().to_string();
                        self.log.clear();
                        self.run(Job::Inspect, ctx);
                    }
                }
            });
            if busy {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(theme::muted("Working…"));
                });
            } else if let Some(s) = &self.status {
                match s {
                    Ok(s) => {
                        let (text, good) = describe(s);
                        status_line(ui, &text, if good { theme::GOOD } else { theme::WARN });
                        if !s.patched_copies.is_empty() {
                            status_line(ui, tr("An older truekeys (a patched copy of the game) is here; it isn't needed any more. Uninstall removes it."), theme::WARN);
                        }
                    }
                    Err(e) => status_line(ui, e, theme::BAD),
                }
            }
        });
        ui.add_space(10.0);

        // 2. Install.
        let can_install = !busy && st.is_some_and(|s| s.game.is_some() && describe(s).1);
        let older = st.is_some_and(|s| s.installed()) && !ready;
        step(ui, 2, ready, if older { "Update truekeys" } else { "Install truekeys" }, "Close the game first. Your keys and the game's own files are kept, and Uninstall puts everything back.", |ui| {
            ui.horizontal(|ui| {
                let b = if ready { egui::Button::new(tr("Reinstall")) } else { theme::primary(if older { "Update" } else { "Install" }) };
                if ui.add_enabled(can_install, b.min_size(egui::vec2(130.0, 34.0))).clicked() {
                    self.run(Job::Install, ctx);
                }
                if !found {
                    ui.label(theme::muted("Do step 1 first."));
                }
            });
            self.options(ui, st, busy, ctx);
            if !self.log.is_empty() {
                egui::CollapsingHeader::new(theme::muted("What it did")).default_open(true).show(ui, |ui| {
                    egui::Frame::new().fill(theme::CAP_OFF).corner_radius(8).inner_margin(12).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        for line in &self.log {
                            ui.add(egui::Label::new(RichText::new(line).size(13.0).color(theme::MUTED)).wrap());
                        }
                    });
                });
            }
        });
    }

    /// Installed and up to date: say so, and where to go from here.
    fn ready(&self, ui: &mut egui::Ui, shared: &mut Shared) {
        ui.label(RichText::new(tr("All set")).size(24.0).strong());
        let line = if shared.running { "The game is open and truekeys is working." } else { "truekeys is installed. Open the game the way you always do." };
        ui.label(theme::muted(line));
        if let Some((_, name, _)) = shared.active_preset() {
            ui.label(RichText::new(tf("Preset in use: {}", &[&name])).color(theme::FAINT).size(13.0));
        }
        ui.add_space(12.0);
        ui.label(RichText::new(tr("What do you want to do?")).size(16.0).strong());
        ui.add_space(4.0);
        let cards = [
            (Tab::Bindings, "See or change the keys", "Which key does what, on foot, in a car, in the air…"),
            (Tab::Presets, "Pick a ready-made set", "All the keys changed at once, close to what you already know."),
            (Tab::Settings, "Adjust the mouse", "Camera speed, aiming, vehicles, and how long a hold takes."),
            (Tab::Help, "Something isn't working", "How it works, what to check, and a key tester."),
        ];
        let gap = 10.0;
        let w = ((ui.available_width() - gap) / 2.0).floor();
        for pair in cards.chunks(2) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (tab, name, note) in pair {
                    if big_card(ui, tr(name), tr(note), w).clicked() {
                        shared.go = Some(*tab);
                    }
                }
            });
        }
    }

    /// What few people need: other hosts, uninstalling.
    fn options(&mut self, ui: &mut egui::Ui, st: Option<&Status>, busy: bool, ctx: &egui::Context) {
        egui::CollapsingHeader::new(theme::muted("More options")).id_salt("install-options").show(ui, |ui| {
            ui.set_width(ui.available_width());
            #[cfg(not(windows))]
            {
                let mut on = self.pengvin.unwrap_or(st.is_some_and(|s| s.pengvin()));
                theme::row(ui, "I use PengVIn (native Linux)", Some("Adds a second file and switches PengVIn's own keyboard and mouse mode off in its config.toml."), |ui| {
                    ui.add_enabled_ui(!busy, |ui| {
                        if theme::toggle(ui, &mut on).changed() {
                            self.pengvin = Some(on);
                        }
                    });
                });
                theme::divider(ui);
            }
            let mut on = self.vodka.unwrap_or(st.is_some_and(|s| s.vodka));
            theme::row(ui, "I use VODKA", Some("Switches VODKA's own keyboard and mouse mode off, so truekeys' keys are the only ones. Click Install or Reinstall after changing it."), |ui| {
                ui.add_enabled_ui(!busy, |ui| {
                    if theme::toggle(ui, &mut on).changed() {
                        self.vodka = Some(on);
                    }
                });
            });
            theme::divider(ui);
            theme::row(ui, "Uninstall truekeys", Some("Takes truekeys and your keys out of the game folder and puts the game's own file back. Saved presets stay in this app."), |ui| {
                if ui.add_enabled(!busy && st.is_some_and(Status::anything), theme::danger("Uninstall…")).clicked() {
                    self.confirm_uninstall = true;
                }
            });
        });
        if self.confirm_uninstall {
            let m = egui::Modal::new(egui::Id::new("uninstall")).show(ctx, |ui| {
                ui.set_width(440.0);
                ui.label(RichText::new(tr("Uninstall truekeys?")).size(18.0).strong());
                ui.label(theme::muted("The game goes back to the controller only. To keep your keys, save them as a preset first (Presets tab)."));
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui.add(theme::danger("Uninstall")).clicked() {
                        self.confirm_uninstall = false;
                        self.run(Job::Uninstall, ctx);
                    }
                    if ui.button(tr("Cancel")).clicked() {
                        self.confirm_uninstall = false;
                    }
                });
            });
            if m.should_close() {
                self.confirm_uninstall = false;
            }
        }
    }
}

/// One step: its number (a tick once done), what it is, and its controls.
fn step(ui: &mut egui::Ui, n: usize, done: bool, name: &str, note: &str, add: impl FnOnce(&mut egui::Ui)) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_top(|ui| {
            if done {
                theme::tick(ui);
            } else {
                theme::badge(ui, &n.to_string(), theme::ACCENT);
            }
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(tr(name)).size(16.0).strong().color(theme::TEXT));
                ui.add(egui::Label::new(RichText::new(tr(note)).color(theme::MUTED).size(13.0)).wrap());
                ui.add_space(4.0);
                add(ui);
            });
        });
    });
}

/// A large button: a name and what it is for.
fn big_card(ui: &mut egui::Ui, name: &str, note: &str, w: f32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 74.0), egui::Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let p = ui.painter();
    let hot = resp.hovered() || resp.has_focus();
    p.rect(rect, 12, if hot { theme::RAISED } else { theme::PANEL }, egui::Stroke::new(1.0_f32, if hot { theme::ACCENT } else { theme::LINE }), egui::StrokeKind::Inside);
    p.text(rect.min + egui::vec2(16.0, 13.0), egui::Align2::LEFT_TOP, name, egui::FontId::proportional(15.5), theme::TEXT);
    let g = p.layout(note.to_string(), egui::FontId::proportional(12.5), theme::MUTED, w - 32.0);
    p.galley(rect.min + egui::vec2(16.0, 37.0), g, theme::MUTED);
    resp
}

/// A coloured dot and a line of text.
fn status_line(ui: &mut egui::Ui, text: &str, color: egui::Color32) {
    ui.horizontal_top(|ui| {
        let (r, p) = ui.allocate_painter(egui::vec2(10.0, 18.0), egui::Sense::hover());
        p.circle_filled(egui::pos2(r.rect.center().x, r.rect.top() + 9.0), 4.0, color);
        ui.add(egui::Label::new(RichText::new(text).color(theme::TEXT)).wrap());
    });
}
