//! The drawer under the keyboard: what the selected key does, one card for each way of pressing it
//! (on press, tap, hold, double tap), and the problems found in the file, each with its fix. Also the
//! prompt that waits for a key.

use super::*;
use crate::editor::model::Press;

/// A change asked for by a row's buttons, made once the panel is drawn.
enum Ask {
    Move(model::Row),
    Remove(model::Row),
    Press(model::Row, Press),
    Add(Press),
}

impl BindingsTab {
    pub(super) fn key_panel(&mut self, ui: &mut egui::Ui, shared: &mut Shared) {
        let Some(key) = self.selected.clone() else {
            self.how_to(ui);
            return;
        };
        let state = self.state;
        let advanced = shared.settings.advanced;
        let Some(ed) = self.ed.as_mut() else { return };
        let (view, def) = ed.views(state).clone();
        let slot = view.keys.get(&key).cloned().unwrap_or_default();
        let changed = model::slot_sig(Some(&slot)) != model::slot_sig(def.keys.get(&key));
        let (rows, extras) = model::split_extras(state, &key, model::key_rows(&ed.model, &slot));
        ui.horizontal(|ui| {
            theme::keycap(ui, &key_label(&key), 16.0);
            ui.label(RichText::new(tr(state.label)).color(theme::MUTED));
            if changed {
                theme::pill(ui, "Changed", theme::ACCENT).on_hover_text(tr("This key isn't as truekeys ships it."));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add_enabled(changed, egui::Button::new(tr("Reset to default"))).on_hover_text(tr("Puts this key back as truekeys ships it")).clicked() {
                    let default = Doc::parse(crate::editor::default_ini());
                    ed.edit(shared, |d| ops::reset_key(d, &default, state.id, &key));
                }
                let has = slot.controls.iter().any(|c| !c.blocked);
                if ui.add_enabled(has, egui::Button::new(tr("Clear key"))).on_hover_text(tr("Takes everything off this key here")).clicked() {
                    ed.edit(shared, |d| ops::clear_key(d, state.id, &key));
                }
                if ui.add_enabled(has, egui::Button::new(tr("Swap with another key…"))).on_hover_text(tr("Then press the other key: the two change places. Dragging one key onto the other does the same.")).clicked() {
                    self.capture = Some(Capture::WholeKey { from: key.clone() });
                    self.capture_mods = egui::Modifiers::NONE;
                }
            });
        });
        ui.add_space(8.0);

        // Four cards side by side; two by two in a small window.
        let mut ask = None;
        let gap = 10.0;
        let avail = ui.available_width();
        let per_row = if avail >= 1000.0 { 4 } else { 2 };
        let w = ((avail - gap * (per_row as f32 - 1.0)) / per_row as f32).floor();
        for chunk in Press::ALL.chunks(per_row) {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for press in chunk {
                    let of = |rows: &[model::Row]| rows.iter().filter(|r| r.press == *press).cloned().collect::<Vec<_>>();
                    ui.allocate_ui_with_layout(egui::vec2(w, 10.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                        if let Some(a) = press_card(ui, *press, (&of(&rows), &of(&extras)), &mut self.expanded, &format!("{}|{key}", state.id), advanced) {
                            ask = Some(a);
                        }
                    });
                }
            });
            ui.add_space(gap - 8.0);
        }
        match ask {
            Some(Ask::Add(press)) => self.open_picker(key, press),
            Some(Ask::Move(row)) => {
                self.capture = Some(Capture::Row { row, from: key });
                self.capture_mods = egui::Modifiers::NONE;
            }
            Some(Ask::Remove(row)) => {
                if let Some(ed) = self.ed.as_mut() {
                    ed.edit(shared, |d| ops::remove_row(d, state.id, &key, &row));
                }
            }
            Some(Ask::Press(row, press)) => {
                if let Some(ed) = self.ed.as_mut() {
                    ed.edit(shared, |d| ops::set_press(d, state.id, &key, &row, press));
                }
            }
            None => {}
        }
    }

    /// With no key selected: what to do here.
    fn how_to(&self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        ui.label(RichText::new(tr("How to change a key")).size(16.0).strong().color(theme::TEXT));
        ui.add_space(4.0);
        for (i, t) in [
            tr("On the left, choose when: on foot, aiming, in a car… Each situation has its own keys."),
            tr("Click a key on the keyboard. Here you see what it does, and add, move or remove functions."),
            tr("Click Save, at the top. If the game is open, most changes work right away."),
        ]
        .into_iter()
        .enumerate()
        {
            theme::numbered(ui, i + 1, t);
        }
        ui.add_space(2.0);
        ui.label(theme::muted("Looking for a function? Type it in the search box, or open the List view to see which key does each thing."));
    }

    pub(super) fn issues_panel(&mut self, ui: &mut egui::Ui, shared: &mut Shared) {
        let Some(ed) = self.ed.as_mut() else { return };
        if ed.warnings.is_empty() {
            ui.add_space(8.0);
            ui.label(RichText::new(tr("All good: truekeys understands every line, no function is on two keys, and everything the game needs has a key.")).color(theme::GOOD));
            return;
        }
        for (what, states, w) in model::grouped(&ed.warnings) {
            egui::Frame::new().fill(theme::RAISED).corner_radius(10).inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let color = if w.kind == WarnKind::Syntax { theme::BAD } else { theme::WARN };
                    let (r, p) = ui.allocate_painter(egui::vec2(8.0, 16.0), Sense::hover());
                    p.circle_filled(r.rect.center(), 3.5, color);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.label(RichText::new(&what).color(theme::TEXT));
                        let mut note = match w.kind {
                            WarnKind::Syntax => tr("The rest of the file works. This line does nothing until it is fixed or removed.").to_string(),
                            WarnKind::Conflict => tr("It still works, but the game shows only one of them on screen.").to_string(),
                            WarnKind::Missing => tr("Without a key for it you can't do this in the game.").to_string(),
                        };
                        if !states.is_empty() {
                            let list: Vec<&str> = states.iter().take(4).map(|s| tr(s)).collect();
                            let more = states.len().saturating_sub(4);
                            note = format!("{note} {}: {}{}", tr("Where"), list.join(", "), if more > 0 { format!(" +{more}") } else { String::new() });
                        }
                        ui.label(RichText::new(note).color(theme::FAINT).size(12.5));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| match (w.kind, &w.action) {
                        (WarnKind::Missing, Some(a)) => {
                            if ui.add(theme::primary("Choose a key…")).clicked() {
                                if let Some(s) = w.state.and_then(model::state) {
                                    self.state = s;
                                }
                                self.capture = Some(Capture::Assign { action: a.clone() });
                                self.capture_mods = egui::Modifiers::NONE;
                            }
                        }
                        (WarnKind::Conflict, Some(a)) => {
                            for k in w.keys.iter().rev() {
                                if ui.button(tf("Keep it only on {}", &[&key_label(k)])).clicked() {
                                    ed.edit(shared, |d| ops::keep_on(d, a, &w.keys, k));
                                }
                            }
                        }
                        (WarnKind::Conflict, None) => {
                            if ui.button(tr("See the key")).clicked() {
                                if let Some(s) = w.state.and_then(model::state) {
                                    self.state = s;
                                }
                                self.selected = w.key.clone();
                                self.drawer = Drawer::Key;
                            }
                        }
                        (WarnKind::Syntax, _) => {
                            if let Some(line) = w.line {
                                if ui.button(tr("Remove the line")).clicked() {
                                    ed.edit(shared, |d| {
                                        let mut d = d.clone();
                                        d.remove_lines(&[line]);
                                        Ok((d, Vec::new()))
                                    });
                                }
                            }
                        }
                        _ => {}
                    });
                });
            });
        }
    }

    /// While waiting for a key: a dimmed screen with a prompt; any key, mouse button or wheel notch
    /// answers (Esc cancels).
    pub(super) fn capture_overlay(&mut self, ctx: &egui::Context, shared: &mut Shared) {
        let Some(cap) = self.capture.clone() else { return };
        let (title, what) = match &cap {
            Capture::Row { row, from } => (row_label(row), tf("Now on {}. Press the new key.", &[&key_label(from)])),
            Capture::WholeKey { from } => (tf("Swap {}", &[&key_label(from)]), tr("Press the key it should change places with.").to_string()),
            Capture::Assign { action } => (crate::editor::labels::prettify(action), tr("Press the key you want for this.").to_string()),
        };
        let screen = ctx.screen_rect();
        egui::Area::new(egui::Id::new("capture")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
            let (rect, _) = ui.allocate_exact_size(screen.size(), Sense::click());
            let p = ui.painter();
            p.rect_filled(rect, CornerRadius::ZERO, Color32::from_black_alpha(180));
            let card = Rect::from_center_size(rect.center(), Vec2::new(520.0, 190.0));
            p.rect(card, CornerRadius::same(16), theme::RAISED, Stroke::new(1.5_f32, theme::ACCENT), egui::StrokeKind::Inside);
            let line = |dy: f32, text: &str, size: f32, color: Color32| {
                p.text(card.center() + Vec2::new(0.0, dy), egui::Align2::CENTER_CENTER, text, egui::FontId::proportional(size), color);
            };
            line(-56.0, tr("Waiting for a key"), 12.5, theme::ACCENT);
            line(-24.0, &title, 22.0, theme::TEXT);
            line(12.0, &what, 15.0, theme::MUTED);
            line(56.0, tr("Any key or mouse button works, the wheel too. Esc cancels."), 12.5, theme::FAINT);
        });
        // What was pressed?
        let (pressed, mods_now) = ctx.input(|i| {
            let mut got: Option<&'static str> = None;
            let mut cancel = false;
            for e in &i.events {
                match e {
                    egui::Event::Key { key: egui::Key::Escape, pressed: true, .. } => cancel = true,
                    egui::Event::Key { key, pressed: true, .. } => got = got.or(keys::key_from_egui(*key)),
                    egui::Event::PointerButton { button, pressed: true, .. } => got = got.or(keys::key_from_pointer(*button)),
                    egui::Event::MouseWheel { delta, .. } if delta.y != 0.0 => got = got.or(Some(if delta.y > 0.0 { "WheelUp" } else { "WheelDown" })),
                    _ => {}
                }
            }
            (if cancel { Some(None) } else { got.map(Some) }, i.modifiers)
        });
        // A modifier alone: pressed and let go with nothing else.
        let mut chosen = None;
        match pressed {
            Some(None) => {
                self.capture = None;
                return;
            }
            Some(Some(k)) => chosen = Some(k.to_string()),
            None => {
                if mods_now.any() {
                    self.capture_mods |= mods_now;
                } else if self.capture_mods.any() {
                    chosen = keys::modifier_keys(self.capture_mods).first().map(|s| s.to_string());
                }
            }
        }
        let Some(to) = chosen else {
            ctx.request_repaint();
            return;
        };
        self.capture = None;
        let state = self.state.id;
        // The new key's functions that fire on press too: both would go off together.
        let both = match &cap {
            Capture::Row { row, from } if row.press == Press::Down && *from != to => self.on_press(&to),
            Capture::Assign { .. } => self.on_press(&to),
            _ => Vec::new(),
        };
        let Some(ed) = self.ed.as_mut() else { return };
        match cap {
            Capture::Row { row, from } => ed.edit(shared, |d| ops::move_row(d, state, &from, &row, &to)),
            Capture::WholeKey { from } => ed.edit(shared, |d| ops::swap_keys(d, state, &from, &to).map(|(d, _)| (d, Vec::new()))),
            Capture::Assign { action } => ed.edit(shared, |d| ops::place_action(d, state, &to, &action, Press::Down, true)),
        }
        if !both.is_empty() {
            shared.toast(tf("{} already did this: {}. Now both happen together.", &[&key_label(&to), &both.join(", ")]), false);
        }
        self.selected = Some(to);
        self.drawer = Drawer::Key;
        self.drawer_open = true;
    }

    /// What `key` already does on press in this state (the game's extra actions left out).
    pub(super) fn on_press(&mut self, key: &str) -> Vec<String> {
        let state = self.state;
        let Some(ed) = self.ed.as_mut() else { return Vec::new() };
        let slot = ed.views(state).0.keys.get(key).cloned().unwrap_or_default();
        let rows = model::key_rows(&ed.model, &slot);
        let mut out: Vec<String> = rows.iter().filter(|r| r.press == Press::Down && !matches!(r.kind, model::RowKind::Also(_) | model::RowKind::Blocked)).map(row_label).collect();
        out.truncate(3);
        out
    }
}

/// The card of one way of pressing: its picture, what it means, its functions, "Add".
fn press_card(ui: &mut egui::Ui, press: Press, (rows, extras): (&[model::Row], &[model::Row]), expanded: &mut std::collections::BTreeSet<String>, id: &str, advanced: bool) -> Option<Ask> {
    let mut ask = None;
    egui::Frame::new().fill(theme::RAISED).corner_radius(10).inner_margin(egui::Margin::symmetric(12, 10)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.set_min_height(104.0);
        ui.spacing_mut().item_spacing.y = 4.0;
        ui.horizontal(|ui| {
            press_icon(ui, press, theme::ACCENT);
            ui.label(RichText::new(press.name()).size(14.5).strong().color(theme::TEXT));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(theme::ghost(RichText::new(format!("+ {}", tr("Add"))).size(13.0).color(theme::ACCENT))).on_hover_text(tr("Choose a function for this way of pressing the key")).clicked() {
                    ask = Some(Ask::Add(press));
                }
            });
        });
        ui.add(egui::Label::new(RichText::new(press.about()).size(12.0).color(theme::FAINT)).wrap());
        ui.add_space(2.0);
        if rows.is_empty() && extras.is_empty() {
            ui.label(RichText::new(tr("Nothing")).size(13.0).color(theme::CAP_OFF_TEXT));
        }
        for row in rows {
            ask = line(ui, row, 14.0, advanced).or(ask.take());
        }
        if !extras.is_empty() {
            let id = format!("{id}|{}", press.prefix());
            let open = expanded.contains(&id);
            let t = trn(extras.len(), "1 extra function of the game", "{} extra functions of the game");
            let r = ui.add(theme::ghost(RichText::new(format!("{} {t}", if open { "−" } else { "+" })).size(12.5).color(theme::MUTED)));
            if r.on_hover_text(tr("On a controller these are on the same button, for other moments: minigames, missions, menus. Best left as they are.")).clicked() && !expanded.remove(&id) {
                expanded.insert(id);
            }
            if open {
                for row in extras {
                    ask = line(ui, row, 12.5, advanced).or(ask.take());
                }
            }
        }
    });
    ask
}

/// One function in a card: its name, and what can be done with it.
fn line(ui: &mut egui::Ui, row: &model::Row, size: f32, advanced: bool) -> Option<Ask> {
    let mut ask = None;
    let editable = row.kind != model::RowKind::Blocked;
    ui.push_id((row_label(row), &row.when), |ui| {
        ui.horizontal(|ui| {
            ui.set_min_height(28.0);
            ui.spacing_mut().item_spacing.x = 6.0;
            let (r, p) = ui.allocate_painter(egui::vec2(3.0, 18.0), Sense::hover());
            p.rect_filled(r.rect, CornerRadius::same(2), cat_color(row.cat));
            // The buttons first, from the right, so a long name wraps beside them.
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if editable {
                    ui.spacing_mut().button_padding = egui::vec2(8.0, 3.0);
                    ui.spacing_mut().interact_size.y = 24.0;
                    let own_line = matches!(row.src, model::RowSrc::Line { .. } | model::RowSrc::Hidden { .. });
                    ui.menu_button(RichText::new("•••").size(10.0).color(theme::MUTED), |ui| {
                        ui.set_min_width(210.0);
                        if ui.button(tr("Move to another key…")).clicked() {
                            ask = Some(Ask::Move(row.clone()));
                            ui.close_menu();
                        }
                        if ui.button(tr("Take off this key")).on_hover_text(remove_hint(row)).clicked() {
                            ask = Some(Ask::Remove(row.clone()));
                            ui.close_menu();
                        }
                        ui.separator();
                        ui.label(RichText::new(tr("Fire it with")).size(12.0).color(theme::FAINT));
                        for p in Press::ALL {
                            if ui.add_enabled(own_line || p == row.press, egui::SelectableLabel::new(p == row.press, p.name())).on_disabled_hover_text(tr("The game itself reads this one, always on press. Remove it here and add it again as a tap, hold or double tap.")).clicked() {
                                if p != row.press {
                                    ask = Some(Ask::Press(row.clone(), p));
                                }
                                ui.close_menu();
                            }
                        }
                    });
                    if ui.available_width() > 210.0 && ui.add(egui::Button::new(RichText::new(tr("Move")).size(12.0))).on_hover_text(tr("Then press the key or mouse button it should go to")).clicked() {
                        ask = Some(Ask::Move(row.clone()));
                    }
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    // One label for both lines, so it centres on the buttons.
                    let mut job = egui::text::LayoutJob::default();
                    let color = if editable { theme::TEXT } else { theme::MUTED };
                    job.append(&row_label(row), 0.0, egui::TextFormat::simple(egui::FontId::proportional(size), color));
                    let tags = row_tags(row, advanced);
                    if !tags.is_empty() {
                        job.append(&format!("\n{}", tags.join(" · ")), 0.0, egui::TextFormat::simple(egui::FontId::proportional(11.0), theme::FAINT));
                    }
                    let r = ui.add(egui::Label::new(job).wrap());
                    let about = row_about(row);
                    if !about.is_empty() {
                        r.on_hover_text(about);
                    }
                });
            });
        });
    });
    ask
}

/// A little timeline: how the key goes down and up.
pub fn press_icon(ui: &mut egui::Ui, press: Press, color: Color32) {
    let (r, p) = ui.allocate_painter(egui::vec2(30.0, 14.0), Sense::hover());
    press_mark(&p, r.rect, press, color);
}

pub fn press_mark(p: &egui::Painter, rect: Rect, press: Press, color: Color32) {
    let (l, t, h, w) = (rect.left(), rect.top(), rect.height(), rect.width());
    let base = rect.bottom() - 1.0;
    p.hline(l..=rect.right(), base, Stroke::new(1.0_f32, color.gamma_multiply(0.35)));
    let bar = |x0: f32, x1: f32, c: Color32| {
        p.rect_filled(Rect::from_min_max(Pos2::new(l + w * x0, t + h * 0.3), Pos2::new(l + w * x1, base)), CornerRadius::same(2), c);
    };
    match press {
        Press::Down => {
            bar(0.1, 0.28, color);
            bar(0.28, 0.9, color.gamma_multiply(0.25));
        }
        Press::Short => bar(0.1, 0.35, color),
        Press::Hold => bar(0.1, 0.9, color),
        Press::Double => {
            bar(0.1, 0.32, color);
            bar(0.5, 0.72, color);
        }
    }
}

/// A row's name in plain words.
pub(crate) fn row_label(row: &model::Row) -> String {
    match &row.kind {
        model::RowKind::Action(a) => crate::editor::labels::prettify(a),
        model::RowKind::Group { label, .. } => label.clone(),
        model::RowKind::Also(m) => trn(m.len(), "1 extra function of the game", "{} extra functions of the game"),
        model::RowKind::Note(n) => n.clone(),
        model::RowKind::Blocked => tr("Nothing, on purpose").into(),
    }
}

/// What a row does, when there is more to say than its name.
fn row_about(row: &model::Row) -> String {
    match (&row.kind, &row.src) {
        (model::RowKind::Action(a), _) => actions::find(a).map(|i| i.about().to_string()).unwrap_or_default(),
        (_, model::RowSrc::Option { name }) => model::KEY_OPTIONS.iter().find(|(n, _, _)| n == name).map(|(_, _, about)| tr(about).to_string()).unwrap_or_default(),
        (model::RowKind::Blocked, _) => tr("This key was emptied for this situation. Add a function to use it.").into(),
        _ => String::new(),
    }
}

/// Small notes under a row: a timing of its own, where it comes from; in advanced mode the names
/// truekeys.ini uses.
fn row_tags(row: &model::Row, advanced: bool) -> Vec<String> {
    let mut t = Vec::new();
    let plain = [tr("short press"), tr("hold"), tr("double press")];
    if !row.when.is_empty() && !plain.contains(&row.when.as_str()) {
        t.push(row.when.clone());
    }
    if let model::RowSrc::Line { section, inherited: true, .. } = &row.src {
        t.push(tf("same as: {}", &[&section_label(section)]));
    }
    if !advanced {
        return t;
    }
    match &row.kind {
        model::RowKind::Action(a) => t.push(a.clone()),
        model::RowKind::Group { word, .. } => t.push(word.clone()),
        _ => {}
    }
    match &row.src {
        model::RowSrc::Native => t.push("[native]".into()),
        model::RowSrc::Hidden { key } => t.push(format!("[native] {key}")),
        model::RowSrc::Line { section, .. } => t.push(format!("[{section}]")),
        model::RowSrc::Option { name } => t.push(name.clone()),
    }
    t
}

fn remove_hint(row: &model::Row) -> String {
    match &row.src {
        model::RowSrc::Native => tr("The game itself reads this one: it goes from every situation that uses it, the next time you open the game.").into(),
        model::RowSrc::Hidden { .. } => tr("It goes from every key and situation that shares it.").into(),
        model::RowSrc::Line { .. } => tr("Only in this situation; the others stay as they are.").into(),
        model::RowSrc::Option { .. } => tr("It stays without a key until you give it one.").into(),
    }
}
