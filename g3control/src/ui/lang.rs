//! La langue, dans les Réglages : suivre Windows ou choisir soi-même. Le changement est immédiat.
use super::*;
use super::settings::{button_row, row, switch_row};
use crate::i18n;

/// Petit drapeau dessiné : la police n'a pas d'emoji
fn flag(p: &egui::Painter, r: Rect, code: &str) {
    let part = |a: f32, b: f32, x: f32, y: f32| Rect::from_min_max(r.min + vec2(a * r.width(), b * r.height()), r.min + vec2(x * r.width(), y * r.height()));
    match code {
        "fr" => for (i, c) in [0x0055A4, 0xFFFFFF, 0xEF4135].into_iter().enumerate() { p.rect_filled(part(i as f32 / 3.0, 0.0, (i + 1) as f32 / 3.0, 1.0), 0.0, rgb(c)); },
        "es" => { p.rect_filled(r, 0.0, rgb(0xAA151B)); p.rect_filled(part(0.0, 0.27, 1.0, 0.73), 0.0, rgb(0xF1BF00)); }
        "en" => {
            p.rect_filled(r, 0.0, rgb(0x012169));
            for (a, b) in [(r.left_top(), r.right_bottom()), (r.left_bottom(), r.right_top())] {
                p.line_segment([a, b], Stroke::new(3.5_f32, Color32::WHITE));
                p.line_segment([a, b], Stroke::new(1.3_f32, rgb(0xC8102E)));
            }
            p.rect_filled(part(0.4, 0.0, 0.6, 1.0), 0.0, Color32::WHITE);
            p.rect_filled(part(0.0, 0.34, 1.0, 0.66), 0.0, Color32::WHITE);
            p.rect_filled(part(0.44, 0.0, 0.56, 1.0), 0.0, rgb(0xC8102E));
            p.rect_filled(part(0.0, 0.41, 1.0, 0.59), 0.0, rgb(0xC8102E));
        }
        _ => {}
    }
    p.rect_stroke(r, 0.0, Stroke::new(1.0_f32, th().line));
}

/// Les messages déjà écrits sont dans l'ancienne langue : ils s'effacent
fn apply(ui: &Ui, s: &mut Shared, choice: Option<usize>) {
    i18n::choose(&data_dir(), choice);
    s.msg.clear();
    ui.ctx().request_repaint();
}

pub(super) fn settings(ui: &mut Ui, s: &mut Shared) {
    let follow = i18n::following();
    let (_, place) = row(ui, 130.0, tr("lang.current"), &trf("lang.windows", &[&i18n::windows().map_or(tr("lang.other"), |i| i18n::LANGS[i].name)]));
    label(ui.painter(), place.right_center(), Align2::RIGHT_CENTER, i18n::LANGS[i18n::active()].name, 17.0, th().text, place.width());
    let mut on = follow;
    // Couper le suivi garde la langue affichée en ce moment
    if switch_row(ui, "lang-follow", &mut on, tr("lang.follow"), tr("lang.follow_d"), tr("lang.follow_tip")) { apply(ui, s, (!on).then_some(i18n::active())); }

    row(ui, 0.0, tr("lang.choose"), tr("lang.choose_d"));
    ui.add_space(10.0);
    let width = ((ui.available_width() - 20.0) / 3.0).min(190.0);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::hover());
    for (i, lang) in i18n::LANGS.iter().enumerate() {
        let tile = Rect::from_min_size(r.min + vec2(i as f32 * (width + 10.0), 0.0), vec2(width, 46.0));
        let on = i18n::active() == i;
        let id = Id::new(("lang", i));
        let resp = ui.interact(tile, id, Sense::click());
        let (body, shade, ink) = pressable(ui, &resp, tile, id, if on { th().accent_bg } else { well() }, th().text);
        ui.painter().rect(body, 12.0, shade, Stroke::new(2.0_f32, if on { th().accent } else { th().line }));
        flag(ui.painter(), Rect::from_min_size(pos2(body.left() + 14.0, body.center().y - 9.0), vec2(27.0, 18.0)), lang.code);
        label(ui.painter(), pos2(body.left() + 51.0, body.center().y), Align2::LEFT_CENTER, lang.name, 14.0, ink, body.width() - 56.0);
        if resp.clicked() { apply(ui, s, Some(i)); }
    }
    if !follow {
        ui.add_space(10.0);
        if button_row(ui, tr("lang.back"), "", tr("lang.back_btn"), "lang-back", false) { apply(ui, s, None); }
    }
}
