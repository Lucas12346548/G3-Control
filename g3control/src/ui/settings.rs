//! Pages Profils et Réglages. Les réglages sont rangés par catégorie, avec des lignes toutes pareilles :
//! le nom et son explication à gauche, la commande à droite.
use super::*;

const SECTIONS: [(&str, Icon, &str); 6] = [
    ("set.start", Icon::Power, "set.start_d"),
    ("set.look", Icon::Palette, "set.look_d"),
    ("set.mixer", Icon::Sliders, "set.mixer_d"),
    ("set.update", Icon::Download, "set.update_d"),
    ("set.usage", Icon::Window, "set.usage_d"),
    ("set.lang", Icon::Globe, "set.lang_d"),
];
const ROW: f32 = 58.0;

/// Une ligne de réglage. Rend la ligne entière et la place laissée à la commande.
pub(super) fn row(ui: &mut Ui, control: f32, title: &str, detail: &str) -> (Rect, Rect) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
    ui.painter().hline(r.x_range(), r.bottom(), Stroke::new(1.0_f32, th().line));
    let room = r.width() - control - 16.0;
    let shift = if detail.is_empty() { 0.0 } else { 10.0 };
    label(ui.painter(), pos2(r.left() + 4.0, r.center().y - shift), Align2::LEFT_CENTER, title, 14.0, th().text, room);
    if !detail.is_empty() { note(ui, pos2(r.left() + 4.0, r.center().y + shift), Align2::LEFT_CENTER, detail, room); }
    let place = Rect::from_min_size(pos2(r.right() - control - 4.0, r.center().y - 17.0), vec2(control, 34.0));
    (r, place)
}
/// Ligne avec interrupteur : toute la ligne se clique
pub(super) fn switch_row(ui: &mut Ui, id: &str, value: &mut bool, title: &str, detail: &str, tip: &str) -> bool {
    let top = ui.cursor().min;
    let whole = Rect::from_min_size(top, vec2(ui.available_width(), ROW));
    let resp = ui.interact(whole, Id::new(("row", id)), Sense::click());
    let hover = fx::hover(ui.ctx(), resp.id.with("h"), resp.hovered());
    ui.painter().rect_filled(whole.shrink2(vec2(0.0, 2.0)), 10.0, lerp(th().card, th().btn, 0.6 * hover));
    let (_, place) = row(ui, 46.0, title, detail);
    let resp = resp.on_hover_text(tip);
    if resp.clicked() { *value = !*value; }
    switch_shape(ui, Rect::from_center_size(place.center(), vec2(44.0, 24.0)), resp.id, *value);
    resp.clicked()
}
/// Ligne avec un bouton à droite
pub(super) fn button_row(ui: &mut Ui, title: &str, detail: &str, text: &str, id: &str, main: bool) -> bool {
    let (_, place) = row(ui, 170.0, title, detail);
    let resp = if main { primary(ui, place, Id::new(id), None, text) } else { button(ui, place, Id::new(id), th().btn, None, text, th().text) };
    resp.clicked()
}

fn startup(ui: &mut Ui, s: &mut Shared, view: &mut View) {
    if switch_row(ui, "autostart", &mut view.auto, tr("set.autostart"), tr("set.autostart_d"), tr("set.autostart_tip")) { tray::set_autostart(view.auto); }
    switch_row(ui, "game", &mut s.p.game_mode, tr("set.game"), tr("set.game_d"), tr("set.game_tip"));
    let narrow = ui.available_width() < 600.0;
    let (_, place) = row(ui, if narrow { 270.0 } else { 340.0 }, tr("set.cross"), tr("set.cross_d"));
    let choices = if narrow { [(tr("set.keep"), tr("set.keep_tip")), (tr("common.quit"), tr("set.quit_tip"))] }
        else { [(tr("set.tray"), tr("set.tray_tip")), (tr("set.quit_full"), tr("set.quit_tip"))] };
    if let Some(v) = segmented(ui, place.expand2(vec2(2.0, 0.0)), "close", &choices, s.p.quit_on_close as usize) { s.p.quit_on_close = v == 1; }
}

fn appearance(ui: &mut Ui, s: &mut Shared, view: &mut View) {
    ui.add_space(6.0);
    ui.label(egui::RichText::new(trf("set.theme", &[&tr(theme::THEMES[(s.p.theme as usize).min(theme::THEMES.len() - 1)].name)])).size(14.0));
    ui.add_space(8.0);
    let width = ui.available_width();
    let columns = ((width / 112.0) as usize).clamp(4, 8);
    let at = ui.cursor().min + vec2(3.0, 0.0);
    let used = swatches(ui, at, width - 8.0, columns, 56.0, s);
    let (r, _) = ui.allocate_exact_size(vec2(width, used), Sense::hover());
    ui.painter().hline(r.x_range(), r.bottom() + 6.0, Stroke::new(1.0_f32, th().line));
    ui.add_space(8.0);
    let detail = if view.still { tr("set.still_win") } else { tr("set.still") };
    switch_row(ui, "motion", &mut s.p.reduce_motion, tr("set.motion"), detail, tr("set.motion_tip"));
    if button_row(ui, tr("set.tour"), tr("set.tour_d"), tr("set.tour_btn"), "welcome", false) { s.p.welcome = true; view.step = 0; }
}

fn hardware(ui: &mut Ui, s: &mut Shared, view: &mut View, cmds: &mut Vec<Cmd>) {
    let state = if s.connected { tr("set.plugged") } else { tr("set.plug") };
    if button_row(ui, tr("set.link"), state, tr("set.restart"), "reconnect", false) { cmds.push(Cmd::Reconnect); }
    if switch_row(ui, "mute-light-row", &mut s.p.mute_light, tr("set.mute_light"), tr("set.mute_light_d"), tr("rgb.mute_light_tip")) {
        cmds.push(if s.p.mute_light { Cmd::Device } else { Cmd::LedTest(None) });
    }
    match view.diag {
        None => if button_row(ui, tr("set.diag"), tr("set.diag_d"), tr("common.start"), "diag", false) {
            (view.diag, view.seen) = (Some(0), [false; 4]);
            cmds.push(Cmd::Diag(0));
        },
        Some(step) => {
            ui.add_space(10.0);
            ui.colored_label(th().text, trf("set.diag_step", &[&(step + 1)]));
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                // Cases à cocher bien visibles sur la carte
                let w = &mut ui.visuals_mut().widgets;
                (w.inactive.bg_fill, w.inactive.bg_stroke) = (well(), Stroke::new(1.5_f32, th().dim));
                ui.spacing_mut().item_spacing.x = 20.0;
                for i in 0..4 { ui.checkbox(&mut view.seen[i], trf("set.diag_light", &[&(i + 1)])); }
            });
            ui.add_space(10.0);
            let (r, _) = ui.allocate_exact_size(vec2(220.0, 36.0), Sense::hover());
            if primary(ui, r, Id::new("diag-next"), None, tr("set.diag_next")).on_hover_text(tr("set.diag_next_tip")).clicked() {
                cmds.push(Cmd::DiagSeen(step, view.seen));
                view.seen = [false; 4];
                if step + 1 < engine::DIAG.len() {
                    view.diag = Some(step + 1);
                    cmds.push(Cmd::Diag(step + 1));
                } else {
                    view.diag = None;
                    cmds.extend([Cmd::Device, Cmd::LedTest(None)]);
                    s.msg = tr("set.diag_done").into();
                }
            }
        }
    }
    if s.msg == tr("set.diag_done") { ui.add_space(8.0); ui.colored_label(th().dim, s.msg.as_str()); }
}

fn updates(ui: &mut Ui, view: &mut View) {
    let version = &trf("common.version", &[&env!("CARGO_PKG_VERSION")]);
    if !update::enabled() {
        row(ui, 0.0, version, "");
    } else {
        let (text, action, ready) = update_state();
        if action.is_empty() { row(ui, 0.0, version, &text); }
        else if button_row(ui, version, &text, action, "update", ready) { if ready { update::install(); } else { update::look(); } }
    }
    if button_row(ui, tr("set.history"), tr("set.history_d"), tr("set.history_btn"), "history", false) { view.news = Some(News::history()); ui.ctx().request_repaint(); }
}

fn usage(ui: &mut Ui, s: &Shared) {
    for (title, value) in [(tr("set.cpu"), trf("unit.percent", &[&format!("{:.1}", s.cpu)])), (tr("set.ram"), trf("unit.mb", &[&format!("{:.1}", s.ram)]))] {
        let (_, place) = row(ui, 120.0, title, tr("set.measured"));
        label(ui.painter(), place.right_center(), Align2::RIGHT_CENTER, &value, 20.0, th().text, place.width());
    }
    if button_row(ui, tr("set.log"), tr("set.log_d"), tr("set.open_folder"), "folder", false) { let _ = std::process::Command::new("explorer").arg(data_dir()).spawn(); }
}

pub(super) fn page(ui: &mut Ui, body: Rect, s: &mut Shared, view: &mut View, cmds: &mut Vec<Cmd>) {
    let menu = Rect::from_min_size(body.min, vec2((body.width() * 0.22).clamp(196.0, 232.0), body.height()));
    let chosen = view.section.min(SECTIONS.len() - 1);
    {
        card(ui.painter(), menu);
        // La pastille de la catégorie glisse d'une ligne à l'autre
        let y = fx::slide_to(ui.ctx(), Id::new("section-y"), chosen as f32 * 48.0, 0.14);
        let pill = Rect::from_min_size(menu.min + vec2(10.0, 10.0 + y), vec2(menu.width() - 20.0, 42.0));
        let [from, to] = th().gradient();
        fx::glow(ui.painter(), pill, 10.0, th().accent, 0.3, 8.0);
        gradient(ui.painter(), pill, 10.0, from, to);
        for (i, (name, icon, _)) in SECTIONS.iter().enumerate() {
            let r = Rect::from_min_size(menu.min + vec2(10.0, 10.0 + i as f32 * 48.0), vec2(menu.width() - 20.0, 42.0));
            let on = chosen == i;
            let resp = ui.interact(r, Id::new(("section", i)), Sense::click());
            let hover = fx::hover(ui.ctx(), resp.id.with("h"), resp.hovered() && !on);
            if hover > 0.0 { ui.painter().rect_filled(r, 10.0, lerp(th().card, th().btn, hover)); }
            // Comme en haut : une encre normale, et celle de la pastille là où elle passe
            let line = |ui: &Ui, ink: Color32, mark: Color32| {
                draw_icon(ui.painter(), *icon, pos2(r.left() + 21.0, r.center().y), 18.0, mark);
                label(ui.painter(), pos2(r.left() + 40.0, r.center().y), Align2::LEFT_CENTER, tr(name), 14.0, ink, r.width() - 46.0);
            };
            if !pill.contains_rect(r.shrink(1.0)) { line(ui, th().text, th().dim); }
            if pill.intersects(r) {
                let whole = ui.clip_rect();
                ui.set_clip_rect(pill.intersect(whole));
                if hover <= 0.0 { gradient(ui.painter(), pill, 10.0, from, to); }
                line(ui, th().on_accent, th().on_accent);
                ui.set_clip_rect(whole);
            }
            if resp.clicked() { view.section = i; }
        }
    };
    let note_area = Rect::from_min_max(pos2(menu.left() + 14.0, menu.bottom() - 74.0), menu.max - vec2(14.0, 10.0));
    area(ui, note_area, "disclaimer", |ui| {
        ui.add(egui::Label::new(egui::RichText::new(tr("set.disclaimer")).size(12.0).color(th().dim)).wrap(true));
    });

    let panel = Rect::from_min_max(pos2(menu.right() + 12.0, body.top()), body.max);
    {
        card(ui.painter(), panel);
        // Le contenu glisse à chaque changement de catégorie
        {
            let inner = panel.shrink2(vec2(20.0, 16.0));
            label(ui.painter(), inner.min, Align2::LEFT_TOP, tr(SECTIONS[chosen].0), 20.0, th().text, inner.width());
            note(ui, inner.min + vec2(0.0, 28.0), Align2::LEFT_TOP, tr(SECTIONS[chosen].2), inner.width());
            let rows = Rect::from_min_max(inner.min + vec2(0.0, 56.0), inner.max);
            ui.painter().hline(rows.x_range(), rows.top() - 4.0, Stroke::new(1.0_f32, th().line));
            area(ui, rows, "settings", |ui| {
                egui::ScrollArea::vertical().id_source(chosen).auto_shrink([false, false]).show(ui, |ui| {
                    ui.set_width(ui.available_width() - 4.0);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    match chosen {
                        0 => startup(ui, s, view),
                        1 => appearance(ui, s, view),
                        2 => hardware(ui, s, view, cmds),
                        3 => updates(ui, view),
                        4 => usage(ui, s),
                        _ => lang::settings(ui, s),
                    }
                });
            });
        };
    };
}

pub(super) fn profiles(ui: &mut Ui, body: Rect, s: &Shared, view: &mut View) {
    profile_card(ui, body, s, view);
}
fn profile_card(ui: &mut Ui, body: Rect, s: &Shared, view: &mut View) {
    let r = Rect::from_center_size(body.center(), vec2(body.width().min(660.0), body.height().min(330.0)));
    card(ui.painter(), r);
    let cx = r.center().x;
    label(ui.painter(), pos2(cx, r.top() + 40.0), Align2::CENTER_CENTER, tr("prof.title"), 22.0, th().text, r.width() - 40.0);
    note(ui, pos2(cx, r.top() + 72.0), Align2::CENTER_CENTER, tr("prof.text"), r.width() - 40.0);
    let chips = [tr("prof.tracks"), tr("prof.lights"), tr("prof.sounds"), tr("prof.mic"), tr("prof.theme")];
    let widths: Vec<f32> = chips.iter().map(|c| text_width(ui, c, 13.0) + 28.0).collect();
    let mut x = cx - (widths.iter().sum::<f32>() + 8.0 * 4.0) / 2.0;
    for (text, w) in chips.iter().zip(&widths) {
        let chip = Rect::from_min_size(pos2(x, r.top() + 98.0), vec2(*w, 34.0));
        ui.painter().rect(chip, 17.0, well(), Stroke::new(1.0_f32, th().line));
        label(ui.painter(), chip.center(), Align2::CENTER_CENTER, text, 13.0, th().text, *w);
        x += w + 8.0;
    }
    let width = (r.width() - 56.0 - 12.0) / 2.0;
    let export = Rect::from_min_size(pos2(r.left() + 28.0, r.top() + 160.0), vec2(width, 64.0));
    if primary(ui, export, Id::new("export"), Some(Icon::Upload), tr("prof.export")).on_hover_text(tr("prof.export_tip")).clicked() { view.dialog = Some(Dialog::Export); }
    let import = export.translate(vec2(width + 12.0, 0.0));
    if button(ui, import, Id::new("import"), th().btn, Some(Icon::Download), tr("prof.import"), th().text).on_hover_text(tr("prof.import_tip")).clicked() { view.dialog = Some(Dialog::Import); }
    note(ui, pos2(cx, r.top() + 250.0), Align2::CENTER_CENTER, tr("prof.file"), r.width() - 40.0);
    if !s.msg.is_empty() { label(ui.painter(), pos2(cx, r.top() + 284.0), Align2::CENTER_CENTER, &s.msg, 14.0, th().text, r.width() - 40.0); }
}
