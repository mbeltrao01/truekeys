//! The List view: every function of the chosen situation by category, with the keys that do it, and
//! the usual ones that have no key yet.

use super::panel::row_label;
use super::*;
use crate::editor::model::Press;

struct Entry {
    label: String,
    keys: Vec<(String, Press)>,
}

impl BindingsTab {
    pub(super) fn list(&mut self, ui: &mut egui::Ui, advanced: bool) {
        let state = self.state;
        let search: Vec<String> = self.search.split_whitespace().map(fold).collect();
        let Some(ed) = self.ed.as_mut() else { return };
        let view = ed.views(state).0.clone();
        let mut by_cat: BTreeMap<Category, Vec<Entry>> = BTreeMap::new();
        let mut extra: Vec<Entry> = Vec::new();
        let bound = model::bound_actions(&ed.model, &view);
        for (key, slot) in view.keys.iter().filter(|(k, _)| !keys::is_internal_key(k)) {
            let (main, more) = model::split_extras(state, key, model::key_rows(&ed.model, slot));
            for (row, is_extra) in main.iter().map(|r| (r, false)).chain(more.iter().map(|r| (r, true))) {
                if row.kind == model::RowKind::Blocked {
                    continue;
                }
                // An action nobody has named says nothing here.
                if !advanced && matches!(&row.kind, model::RowKind::Action(a) if actions::find(a).is_some_and(|i| !i.usable())) {
                    continue;
                }
                let label = row_label(row);
                let list = if is_extra { &mut extra } else { by_cat.entry(row.cat).or_default() };
                let at = (key.clone(), row.press);
                match list.iter_mut().find(|e| e.label == label) {
                    Some(e) if !e.keys.contains(&at) => e.keys.push(at),
                    Some(_) => {}
                    None => list.push(Entry { label, keys: vec![at] }),
                }
            }
        }
        let free: Vec<&'static crate::editor::labels::ControlDef> = picker::usual(state).filter(|c| !c.words.iter().any(|w| bound.contains(*w))).collect();
        let found = |label: &str, keys: &[(String, Press)]| {
            let hay = fold(&format!("{label} {}", keys.iter().map(|(k, _)| format!("{k} {}", key_label(k))).collect::<Vec<_>>().join(" ")));
            search.iter().all(|w| hay.contains(w.as_str()))
        };
        for list in by_cat.values_mut().chain([&mut extra]) {
            list.retain(|e| found(&e.label, &e.keys));
            list.sort_by_key(|e| fold(&e.label));
        }
        by_cat.retain(|_, l| !l.is_empty());
        let free: Vec<_> = free.into_iter().filter(|c| found(&c.label(), &[])).collect();
        if by_cat.is_empty() && free.is_empty() && extra.is_empty() {
            ui.label(theme::muted("Nothing found. Try another word, or another situation on the left."));
            return;
        }

        // Cards in columns, each new one under the shortest.
        let n = ((ui.available_width() / 380.0).floor() as usize).clamp(1, 3);
        let mut cols: Vec<(usize, Vec<Category>)> = vec![(0, Vec::new()); n];
        for (cat, list) in &by_cat {
            let c = cols.iter_mut().min_by_key(|c| c.0).unwrap();
            c.0 += list.len() + 2;
            c.1.push(*cat);
        }
        let free_at = cols.iter().enumerate().min_by_key(|(_, c)| c.0).map_or(0, |(i, _)| i);
        let mut select: Option<String> = None;
        let mut assign: Option<String> = None;
        ui.columns(n, |uis| {
            for (i, ui) in uis.iter_mut().enumerate() {
                for cat in &cols[i].1 {
                    theme::card().show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.spacing_mut().item_spacing.y = 3.0;
                        ui.horizontal(|ui| {
                            let (r, p) = ui.allocate_painter(egui::vec2(10.0, 10.0), Sense::hover());
                            p.rect_filled(r.rect, CornerRadius::same(3), cat_color(*cat));
                            ui.label(RichText::new(tr(cat.name())).size(15.0).strong().color(theme::TEXT));
                        });
                        for e in &by_cat[cat] {
                            entry(ui, e, &mut select);
                        }
                    });
                    ui.add_space(4.0);
                }
                if i == free_at && !free.is_empty() {
                    theme::card().show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.spacing_mut().item_spacing.y = 3.0;
                        ui.label(RichText::new(tr("Without a key")).size(15.0).strong().color(theme::TEXT));
                        ui.add(egui::Label::new(RichText::new(tr("Usual functions no key does here. Give one a key if you miss it.")).size(12.5).color(theme::FAINT)).wrap());
                        for c in &free {
                            ui.horizontal(|ui| {
                                ui.set_min_height(27.0);
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.add(theme::ghost(RichText::new(tr("Choose a key…")).size(12.5).color(theme::ACCENT))).clicked() {
                                        assign = Some(c.words[0].to_string());
                                    }
                                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                        ui.add(egui::Label::new(RichText::new(c.label()).size(13.5).color(theme::MUTED)).wrap());
                                    });
                                });
                            });
                        }
                    });
                    ui.add_space(4.0);
                }
                if i == free_at && !extra.is_empty() {
                    theme::card().show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.spacing_mut().item_spacing.y = 3.0;
                        let name = trn(extra.len(), "1 extra function of the game", "{} extra functions of the game");
                        // Open while searching: what was found must be seen.
                        let open = (!search.is_empty()).then_some(true);
                        egui::CollapsingHeader::new(RichText::new(name).size(15.0).color(theme::TEXT)).id_salt(("list-extra", state.id)).open(open).show(ui, |ui| {
                            for e in &extra {
                                entry(ui, e, &mut select);
                            }
                        });
                        ui.add(egui::Label::new(RichText::new(tr("For other moments: minigames, missions, other vehicles. Best left as they are.")).size(12.5).color(theme::FAINT)).wrap());
                    });
                }
            }
        });
        if let Some(k) = select {
            self.selected = Some(k);
            self.drawer = Drawer::Key;
            self.drawer_open = true;
        }
        if let Some(action) = assign {
            self.capture = Some(Capture::Assign { action });
            self.capture_mods = egui::Modifiers::NONE;
        }
    }
}

/// A function and its keys; a click on one selects it.
fn entry(ui: &mut egui::Ui, e: &Entry, select: &mut Option<String>) {
    ui.horizontal(|ui| {
        ui.set_min_height(27.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            for (k, press) in &e.keys {
                if theme::keycap(ui, &key_label(k), 12.0).on_hover_text(tr("Click to change this key")).clicked() {
                    *select = Some(k.clone());
                }
                if *press != Press::Down {
                    ui.label(RichText::new(press.name()).size(11.5).color(theme::FAINT));
                }
            }
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.add(egui::Label::new(RichText::new(&e.label).size(13.5).color(theme::TEXT)).wrap());
            });
        });
    });
}
