//! The Help tab: how truekeys works, the ways of pressing a key with a tester, when a change counts,
//! what to check when something is wrong (with the button that does it), and the words used here.

use std::time::Instant;

use crate::i18n::{tf, tr};
use eframe::egui::{self, RichText};

use super::bindings::{panel::press_icon, BindingsTab};
use super::{theme, Shared, Tab};
use crate::editor::keys;
use crate::editor::model::Press;

#[derive(Default)]
pub struct HelpTab {
    tester: Tester,
}

/// Tells taps, holds and double taps apart with the times in truekeys.ini, as the game does
/// (crates/controls/src/tap_hold.rs).
#[derive(Default)]
struct Tester {
    /// The key that is down, since when, and whether this press already was a hold or a double tap.
    down: Option<(String, Instant, bool)>,
    /// A tap that may still become a double one.
    tapped: Option<(String, Instant)>,
    /// The last result, and how long the press took.
    result: Option<(String, Press, u128)>,
}

impl Tester {
    fn press(&mut self, key: &str, now: Instant, double: u64) {
        if self.down.is_some() {
            return;
        }
        let twice = self.tapped.take().is_some_and(|(k, t)| k == key && now.duration_since(t).as_millis() <= double as u128);
        if twice {
            self.result = Some((key.into(), Press::Double, 0));
        }
        self.down = Some((key.into(), now, twice));
    }

    fn release(&mut self, key: &str, now: Instant) {
        if self.down.as_ref().is_none_or(|d| d.0 != key) {
            return;
        }
        if let Some((k, at, false)) = self.down.take() {
            self.result = Some((k.clone(), Press::Short, now.duration_since(at).as_millis()));
            self.tapped = Some((k, now));
        }
    }

    /// A key down for long enough is a hold.
    fn tick(&mut self, now: Instant, hold: u64) {
        if let Some((k, at, done @ false)) = self.down.as_mut() {
            let ms = now.duration_since(*at).as_millis();
            if ms >= hold as u128 {
                *done = true;
                self.result = Some((k.clone(), Press::Hold, ms));
            }
        }
    }
}

impl HelpTab {
    pub fn ui(&mut self, ui: &mut egui::Ui, shared: &mut Shared, bindings: &mut BindingsTab) {
        super::page(ui, 860.0, |ui| {
            ui.label(RichText::new(tr("Help")).size(22.0).strong());
            ui.add_space(8.0);
            card(ui, "How it works", |ui| {
                for (i, t) in [
                    tr("truekeys sits in the game folder and starts with the game. It turns your keys into the game's own actions."),
                    tr("Each situation has its own keys: on foot, aiming, in a car, on a boat… The same key can do a different thing in each."),
                    tr("This app only edits the list of keys. You don't need it open to play."),
                ]
                .into_iter()
                .enumerate()
                {
                    theme::numbered(ui, i + 1, t);
                }
            });
            self.ways(ui, bindings);
            card(ui, "When does a change count?", |ui| {
                point(ui, tr("Click Save. With the game open, almost everything counts right away."));
                point(ui, tr("A few keys are read by the game only when it opens. The app keeps those and puts them in once you close the game, then they count the next time you open it."));
                point(ui, tr("Before every save, the app keeps a copy of the old keys. You can always go back."));
            });
            self.trouble(ui, shared, bindings);
            card(ui, "Key pictures in the game", |ui| {
                point(ui, tr("The key on its own: just press it."));
                point(ui, tr("The key with an arrow pointing down at a line: hold it."));
                point(ui, tr("The key with 2x: double tap it."));
                point(ui, tr("The pictures follow your keys: change a key and the game shows the new one."));
            });
            card(ui, "Words used here", |ui| {
                for (w, what) in [
                    (tr("Situation"), tr("What your character is doing: on foot, aiming, driving, flying…")),
                    (tr("Preset"), tr("A whole set of keys with a name, to switch to with one click.")),
                    (tr("Extra functions"), tr("Actions the game keeps on the same button for minigames and missions. Best left as they are.")),
                    (tr("VODKA"), tr("A program some people run the game with. If you use it, turn its option on when installing.")),
                ] {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(format!("{w}:")).strong().color(theme::TEXT));
                        ui.label(theme::muted(what));
                    });
                }
            });
            card(ui, "Shortcuts of this app", |ui| {
                for (k, what) in [("Ctrl+S", tr("Save")), ("Ctrl+Z", tr("Undo")), ("Ctrl+Y", tr("Redo")), ("Esc", tr("Cancel choosing a key"))] {
                    ui.horizontal(|ui| {
                        theme::keycap(ui, k, 12.0);
                        ui.label(theme::muted(what));
                    });
                }
            });
            card(ui, "About", |ui| {
                ui.label(theme::muted(tf("truekeys {}. Free software, under the GPL-3.0 licence.", &[&env!("CARGO_PKG_VERSION")])));
                ui.label(theme::muted("Made by FiveNine; this version continues that work, with thanks."));
                ui.hyperlink_to(tr("The original project"), "https://github.com/FiveNine/truekeys");
            });
        });
    }

    /// The four ways of pressing a key, and a place to try them.
    fn ways(&mut self, ui: &mut egui::Ui, bindings: &BindingsTab) {
        let (hold, double) = bindings.press_times();
        card(ui, "One key, up to four functions", |ui| {
            ui.label(theme::muted("The same key can do different things depending on how you press it:"));
            for p in Press::ALL {
                ui.horizontal(|ui| {
                    press_icon(ui, p, theme::ACCENT);
                    ui.label(RichText::new(p.name()).strong().color(theme::TEXT));
                    ui.label(theme::muted(p.about()));
                });
            }
            ui.add_space(8.0);
            self.test_box(ui, hold, double);
            ui.label(RichText::new(tf("Now: a hold starts at {} ms, and the second tap may take up to {} ms. Change these on the Settings tab.", &[&hold, &double])).size(12.5).color(theme::FAINT));
        });
    }

    fn test_box(&mut self, ui: &mut egui::Ui, hold: u64, double: u64) {
        let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 84.0), egui::Sense::click());
        let now = Instant::now();
        // Keys count anywhere on this tab while nothing is typed in; mouse buttons over the box.
        let typing = ui.ctx().wants_keyboard_input();
        let events = ui.input(|i| i.events.clone());
        for e in &events {
            match e {
                egui::Event::Key { key, pressed, repeat: false, .. } if !typing => {
                    if let Some(k) = keys::key_from_egui(*key) {
                        if *pressed { self.tester.press(k, now, double) } else { self.tester.release(k, now) }
                    }
                }
                egui::Event::PointerButton { pos, button, pressed, .. } => {
                    if let Some(k) = keys::key_from_pointer(*button) {
                        if !*pressed {
                            self.tester.release(k, now)
                        } else if rect.contains(*pos) && resp.contains_pointer() {
                            self.tester.press(k, now, double)
                        }
                    }
                }
                egui::Event::WindowFocused(false) => self.tester.down = None,
                _ => {}
            }
        }
        self.tester.tick(now, hold);
        if self.tester.down.is_some() {
            ui.ctx().request_repaint();
        }
        let p = ui.painter();
        let on = self.tester.down.is_some();
        p.rect(rect, 10, theme::CAP_OFF, egui::Stroke::new(1.0_f32, if on { theme::ACCENT } else { theme::LINE }), egui::StrokeKind::Inside);
        let (big, small) = match &self.tester.result {
            None => (tr("Try it here").to_string(), tr("Press any key, or click this box: it says how the game would take it.").to_string()),
            Some((k, press, ms)) => {
                let k = keys::key_label(k);
                let small = match press {
                    Press::Short => tf("{}, let go after {} ms", &[&k, ms]),
                    _ => k,
                };
                (press.name().to_string(), small)
            }
        };
        p.text(rect.center() - egui::vec2(0.0, 12.0), egui::Align2::CENTER_CENTER, big, egui::FontId::proportional(20.0), if self.tester.result.is_some() { theme::ACCENT } else { theme::TEXT });
        p.text(rect.center() + egui::vec2(0.0, 16.0), egui::Align2::CENTER_CENTER, small, egui::FontId::proportional(13.0), theme::MUTED);
    }

    fn trouble(&mut self, ui: &mut egui::Ui, shared: &mut Shared, bindings: &mut BindingsTab) {
        card(ui, "Something isn't working", |ui| {
            theme::row(ui, "No key works in the game", Some("Check on the Home tab that truekeys is installed and up to date. Then close the game completely and open it again."), |ui| {
                if ui.button(tr("Go to Home")).clicked() {
                    shared.go = Some(Tab::Home);
                }
            });
            theme::divider(ui);
            theme::row(ui, "One key does nothing, or the wrong thing", Some("Choose the right situation on the left of the Controls tab: a key set for \"On foot\" may be another one in a car. Problems found in the file show there too."), |ui| {
                if ui.button(tr("Go to Controls")).clicked() {
                    shared.go = Some(Tab::Bindings);
                }
            });
            theme::divider(ui);
            theme::row(ui, "I changed something and it got worse", Some("Put back the keys from before the last save."), |ui| {
                if ui.add_enabled(!shared.busy(), egui::Button::new(tr("Undo the last save"))).clicked() {
                    shared.restore_latest();
                }
            });
            theme::divider(ui);
            theme::row(ui, "A tap counts as a hold, or a double tap fails", Some("Try your keys in the box above and change the times on the Settings tab."), |ui| {
                if ui.button(tr("Go to Settings")).clicked() {
                    shared.go = Some(Tab::Settings);
                }
            });
            let folder = shared.settings.game_folder.trim().to_string();
            if let Some(on) = bindings.log_on() {
                theme::divider(ui);
                theme::row(ui, "Still wrong? Record what happens", Some("Turn the log on, play until it goes wrong, and send truekeys.log, from the game folder, to whoever is helping you. Turn it off afterwards."), |ui| {
                    if ui.add_enabled(!folder.is_empty(), egui::Button::new(tr("Open the folder"))).clicked() {
                        super::settings::open_folder(std::path::Path::new(&folder));
                    }
                    let mut v = on;
                    if theme::toggle(ui, &mut v).changed() {
                        bindings.set_log(v, shared);
                    }
                });
            }
        });
    }
}

fn card(ui: &mut egui::Ui, name: &str, add: impl FnOnce(&mut egui::Ui)) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        theme::title(ui, name, None);
        add(ui);
    });
    ui.add_space(12.0);
}

fn point(ui: &mut egui::Ui, text: &str) {
    ui.horizontal_top(|ui| {
        let (r, p) = ui.allocate_painter(egui::vec2(10.0, 18.0), egui::Sense::hover());
        p.circle_filled(r.rect.center(), 2.5, theme::ACCENT);
        ui.add(egui::Label::new(RichText::new(text).color(theme::TEXT)).wrap());
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn the_tester_tells_the_presses_apart() {
        let t0 = Instant::now();
        let at = |ms: u64| t0 + Duration::from_millis(ms);
        let mut t = Tester::default();
        t.press("R", at(0), 250);
        t.tick(at(80), 220);
        t.release("R", at(90));
        assert_eq!(t.result, Some(("R".into(), Press::Short, 90)));
        t.press("R", at(300), 250);
        assert_eq!(t.result.as_ref().unwrap().1, Press::Double);
        t.release("R", at(350));
        // After a double tap the next press starts over.
        t.press("R", at(400), 250);
        t.tick(at(640), 220);
        assert_eq!(t.result.as_ref().unwrap().1, Press::Hold);
        t.release("R", at(700));
        // Too late, or another key: no double tap.
        t.press("R", at(1000), 250);
        t.release("R", at(1050));
        t.press("R", at(1400), 250);
        t.release("R", at(1450));
        assert_eq!(t.result.as_ref().unwrap().1, Press::Short);
        t.press("F", at(1500), 250);
        t.release("F", at(1550));
        assert_eq!(t.result, Some(("F".into(), Press::Short, 50)));
    }
}
