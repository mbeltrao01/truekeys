//! "Add a function": which way of pressing the key fires it, then the function, by category or by
//! searching. Each one says which key does it now, and moves from there unless told otherwise.

use super::panel::press_mark;
use super::*;
use crate::editor::labels::CONTROLS;
use crate::editor::model::Press;

pub(super) struct Picker {
    pub key: String,
    pub query: String,
    pub press: Press,
    /// Only this category; None: the usual functions of the situation (everything while searching).
    pub cat: Option<Category>,
    /// Take it off the key that does it now.
    pub take: bool,
    pub focus: bool,
    /// Advanced: write it as the game's own key ([native]); show actions without a name.
    pub native: bool,
    pub unnamed: bool,
    /// action -> the keys that do it in this situation (read once when the dialog opens).
    pub places: BTreeMap<String, Vec<(String, Press)>>,
}

impl BindingsTab {
    pub(super) fn open_picker(&mut self, key: String, press: Press) {
        self.picker = Some(Picker { key, query: String::new(), press, cat: None, take: true, focus: true, native: false, unnamed: false, places: BTreeMap::new() });
        self.find_places();
    }

    fn find_places(&mut self) {
        let state = self.state;
        let mut places: BTreeMap<String, Vec<(String, Press)>> = BTreeMap::new();
        if let Some(ed) = self.ed.as_mut() {
            let view = ed.views(state).0.clone();
            for (k, slot) in view.keys.iter().filter(|(k, _)| !keys::is_internal_key(k)) {
                for r in model::key_rows(&ed.model, slot) {
                    if let model::RowKind::Action(a) = &r.kind {
                        places.entry(a.clone()).or_default().push((k.clone(), r.press));
                    }
                }
            }
        }
        if let Some(pk) = self.picker.as_mut() {
            pk.places = places;
        }
    }

    pub(super) fn picker_dialog(&mut self, ctx: &egui::Context, shared: &mut Shared) {
        if self.picker.as_ref().is_some_and(|p| p.places.is_empty()) {
            self.find_places();
        }
        let Some(pk) = self.picker.as_mut() else { return };
        let state = self.state;
        let advanced = shared.settings.advanced;
        let mut chosen: Option<String> = None;
        let mut chosen_opt: Option<&'static str> = None;
        let mut close = false;
        // Where truekeys' own keys are now (None: off).
        let self_opts: BTreeMap<&str, Option<String>> = match self.ed.as_ref() {
            Some(ed) => model::KEY_OPTIONS.iter().map(|(n, _, _)| (*n, ed.model.option(n).and_then(keys::canon_key))).collect(),
            None => BTreeMap::new(),
        };
        let height = (ctx.screen_rect().height() - 380.0).clamp(180.0, 440.0);
        let modal = egui::Modal::new(egui::Id::new("action-picker")).frame(dialog_frame()).show(ctx, |ui| {
            ui.set_width(700.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr("Add a function to")).size(18.0).strong());
                theme::keycap(ui, &key_label(&pk.key), 15.0);
                ui.label(theme::muted(tr(state.label)));
            });
            ui.add_space(10.0);
            // 1. How the key is pressed.
            ui.label(RichText::new(tr("1. How do you want to press it?")).color(theme::MUTED));
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let w = (ui.available_width() - 24.0) / 4.0;
                for p in Press::ALL {
                    if press_choice(ui, p, pk.press == p, w).clicked() {
                        pk.press = p;
                    }
                }
            });
            ui.add_space(10.0);
            // 2. What it does.
            ui.label(RichText::new(tr("2. What should it do?")).color(theme::MUTED));
            let edit = ui.add(egui::TextEdit::singleline(&mut pk.query).hint_text(tr("Search: jump, reload, horn, camera…")).desired_width(f32::INFINITY).margin(egui::vec2(10.0, 8.0)));
            if pk.focus {
                edit.request_focus();
                pk.focus = false;
            }
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                if theme::chip(ui, tr("Most used"), pk.cat.is_none()).clicked() {
                    pk.cat = None;
                }
                for c in Category::ALL.into_iter().filter(|c| *c != Category::Other || advanced) {
                    if theme::chip(ui, tr(c.name()), pk.cat == Some(c)).clicked() {
                        pk.cat = Some(c);
                    }
                }
            });
            if advanced {
                ui.horizontal(|ui| {
                    ui.add_enabled_ui(pk.press == Press::Down, |ui| ui.checkbox(&mut pk.native, RichText::new(tr("The game's own key ([native]): prompts show it, works after reopening the game")).size(12.5)));
                    ui.checkbox(&mut pk.unnamed, RichText::new(tr("Actions without a name")).size(12.5));
                });
            }
            ui.add_space(4.0);
            let (opts, hits) = matches(pk, state, advanced);
            egui::ScrollArea::vertical().max_height(height).min_scrolled_height(height).auto_shrink([false, false]).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                if hits.is_empty() && opts.is_empty() {
                    ui.add_space(8.0);
                    ui.label(theme::muted("Nothing found. Try another word, or another category."));
                }
                for (name, label, about) in opts {
                    let now = self_opts.get(*name).cloned().flatten().into_iter().map(|k| (k, Press::Down)).collect::<Vec<_>>();
                    if entry(ui, (*name).into(), tr(label), tr(about), theme::ACCENT, &now, &pk.key, advanced.then_some(*name), None).clicked() {
                        chosen_opt = Some(*name);
                    }
                }
                for a in hits {
                    let now = pk.places.get(&a.name).cloned().unwrap_or_default();
                    let warn = (a.control == actions::GameControl::None).then(|| tr("This game has no control for it: the key would do nothing."));
                    if entry(ui, a.name.clone(), &a.label(), a.about(), cat_color(a.cat), &now, &pk.key, advanced.then_some(a.name.as_str()), warn).clicked() {
                        chosen = Some(a.name.clone());
                    }
                }
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button(tr("Cancel")).clicked() {
                    close = true;
                }
                ui.checkbox(&mut pk.take, RichText::new(tr("If another key does it now, take it off that key")).color(theme::MUTED));
            });
        });
        if modal.should_close() {
            close = true;
        }
        let (key, press, native, take) = (pk.key.clone(), pk.press, pk.native && advanced, pk.take);
        if let Some(name) = chosen_opt {
            if let Some(ed) = self.ed.as_mut() {
                ed.edit(shared, |d| ops::set_option(d, "options", name, &key));
            }
            close = true;
        }
        if let Some(name) = chosen {
            let both = if press == Press::Down { self.on_press(&key) } else { Vec::new() };
            if let Some(ed) = self.ed.as_mut() {
                if native && press == Press::Down {
                    ed.edit(shared, |d| ops::add_action(d, state.id, &key, &name, AddTo::Native));
                } else {
                    ed.edit(shared, |d| ops::place_action(d, state.id, &key, &name, press, take));
                }
            }
            if !both.is_empty() {
                shared.toast(tf("{} already did this: {}. Now both happen together.", &[&key_label(&key), &both.join(", ")]), false);
            }
            close = true;
        }
        if close {
            self.selected = Some(key);
            self.picker = None;
        }
    }
}

type OptionKey = (&'static str, &'static str, &'static str);

/// What the dialog lists: truekeys' own keys, then the game's actions.
fn matches(pk: &Picker, state: &'static State, advanced: bool) -> (Vec<&'static OptionKey>, Vec<&'static actions::ActionInfo>) {
    let words: Vec<String> = pk.query.split_whitespace().map(fold).collect();
    let opts = model::KEY_OPTIONS
        .iter()
        .filter(|(n, l, a)| {
            let hay = fold(&format!("{n} {l} {a} {} {} truekeys", tr(l), tr(a)));
            let shown = !words.is_empty() || pk.cat == Some(if *n == "aim_key" { Category::Combat } else { Category::Action });
            shown && pk.press == Press::Down && model::key_option_in(n, state) && words.iter().all(|w| hay.contains(w.as_str()))
        })
        .collect();
    let hits: Vec<&actions::ActionInfo> = if words.is_empty() && pk.cat.is_none() {
        // The usual functions of this kind of situation.
        usual(state).filter_map(|c| actions::find(c.words[0])).collect()
    } else {
        let mut contexts: Vec<&str> = state.classes.to_vec();
        contexts.extend(["any", state.id]);
        actions::search(&pk.query, &contexts).into_iter().filter(|a| (a.usable() || (advanced && pk.unnamed)) && pk.cat.is_none_or(|c| a.cat == c)).take(150).collect()
    };
    (opts, hits)
}

/// The named controls that count in a state.
pub(super) fn usual(state: &'static State) -> impl Iterator<Item = &'static crate::editor::labels::ControlDef> {
    CONTROLS.iter().filter(move |c| state.classes.contains(&crate::editor::labels::class_of_word(c.words[0]).unwrap_or("foot")))
}

/// One of the four ways of pressing: its picture, name and meaning.
fn press_choice(ui: &mut egui::Ui, press: Press, on: bool, w: f32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 74.0), Sense::click());
    let p = ui.painter();
    let fill = if on { theme::ACCENT.gamma_multiply(0.18) } else if resp.hovered() { theme::CAP } else { theme::RAISED };
    p.rect(rect, CornerRadius::same(10), fill, Stroke::new(if on { 1.5_f32 } else { 1.0 }, if on { theme::ACCENT } else { theme::LINE }), egui::StrokeKind::Inside);
    press_mark(p, Rect::from_min_size(rect.min + Vec2::new(12.0, 11.0), Vec2::new(28.0, 13.0)), press, if on { theme::ACCENT } else { theme::MUTED });
    p.text(rect.min + Vec2::new(50.0, 9.0), egui::Align2::LEFT_TOP, press.name(), egui::FontId::proportional(14.0), theme::TEXT);
    let g = one_line(ui, press.about().to_string(), 11.5, theme::MUTED, w - 22.0, 2);
    p.galley(rect.min + Vec2::new(12.0, 34.0), g, theme::MUTED);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A function to pick.
#[allow(clippy::too_many_arguments)]
fn entry(ui: &mut egui::Ui, id: String, label: &str, about: &str, color: Color32, now: &[(String, Press)], key: &str, raw: Option<&str>, warn: Option<&str>) -> egui::Response {
    let resp = egui::Frame::new().fill(theme::RAISED).corner_radius(8).inner_margin(egui::Margin::symmetric(12, 7)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            let (r, p) = ui.allocate_painter(egui::vec2(4.0, 18.0), Sense::hover());
            p.rect_filled(r.rect, CornerRadius::same(2), color);
            ui.label(RichText::new(label).color(theme::TEXT).size(14.5));
            if let Some(raw) = raw {
                ui.label(RichText::new(raw).monospace().size(11.0).color(theme::FAINT));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let mut seen: Vec<&str> = Vec::new();
                for (k, _) in now {
                    if seen.contains(&k.as_str()) || seen.len() == 3 {
                        continue;
                    }
                    seen.push(k);
                    theme::keycap(ui, &key_label(k), 11.5);
                }
                let text = if now.is_empty() { tr("no key") } else if seen == [key] { tr("already here") } else { tr("now on") };
                ui.label(RichText::new(text).color(theme::FAINT).size(12.0));
            });
        });
        if !about.is_empty() {
            ui.add(egui::Label::new(RichText::new(about).color(theme::MUTED).size(12.5)).wrap());
        }
        if let Some(w) = warn {
            ui.label(RichText::new(w).color(theme::WARN).size(12.0));
        }
    });
    let r = ui.interact(resp.response.rect, ui.id().with(("pick", id)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    if r.hovered() {
        ui.painter().rect_stroke(resp.response.rect, CornerRadius::same(8), Stroke::new(1.0_f32, theme::ACCENT), egui::StrokeKind::Inside);
    }
    r
}
