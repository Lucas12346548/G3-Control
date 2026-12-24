//! Page RGB : la table en 3D, et un onglet par zone à éclairer.
use super::*;
use super::table::{Light, Look, Table};

const TABS: [(&str, Icon); 5] = [("Anneau", Icon::Ring), ("Pads", Icon::Grid), ("Mute", Icon::Speaker), ("Mix", Icon::Dots), ("Touches", Icon::Keys)];
/// Couleurs que la table accepte pour l'anneau, les boutons coupés et les boutons actifs
const RING: [u8; 4] = [0, 2, 4, 6];
const OFF: [u8; 4] = [0, 1, 5, 6];
const ON: [u8; 4] = [2, 4, 3, 7];
/// Onglet et zone de chaque partie de la table : anneau, 3 mix, 4 mute, 2 touches, 4 pads
const TAB_OF: [usize; 14] = [0, 3, 3, 3, 2, 2, 2, 2, 4, 4, 1, 1, 1, 1];
const FIRST: [usize; 5] = [0, 10, 4, 1, 8];

fn color(i: u8, white7: bool) -> (&'static str, u32) { if white7 && i == 7 { ("Blanc", 0xFFFFFF) } else { PALETTE[i.min(7) as usize] } }
fn bytes(hex: u32) -> [u8; 3] { [(hex >> 16) as u8, (hex >> 8) as u8, hex as u8] }

/// Ce que la table doit montrer avec les réglages actuels
fn look(s: &Shared, view: &View) -> Look {
    let p = &s.p;
    let mut lights = [Light::Off; 14];
    lights[0] = match p.ring { 0 => Light::Off, 1 => Light::Rainbow, _ => Light::Color(bytes(color(p.color * 2, false).1)) };
    for (i, c) in [p.live, p.personal, p.chat].into_iter().enumerate() { lights[1 + i] = Light::Color(bytes(color(c, false).1)); }
    for i in 0..4 {
        let muted = p.mutes[i] != view.flip[i];
        let (_, hex) = if muted && p.mute_light { color(p.muted, false) } else { color(p.unmuted, true) };
        lights[4 + i] = Light::Color(bytes(hex));
        // Un pad jamais réglé : rien n'est envoyé à la table, l'aperçu le laisse éteint
        if p.pads[i].color != PAD_UNSET { lights[10 + i] = Light::Color(p.pads[i].color); }
    }
    if p.keys_white { lights[8] = Light::Color([255; 3]); lights[9] = Light::Color([255; 3]); }
    Look { lights, bright: p.brightness }
}

/// L'image de la table : survol, clic sur une zone et fondu quand une couleur change
fn preview(ui: &mut Ui, r: Rect, s: &Shared, view: &mut View, assets: &mut Assets, motion: bool) {
    let back = Color32::from_rgb(17, 18, 22);
    ui.painter().rect_filled(r, 16.0, back);
    // L'image remplit le cadre sans perdre ses bords
    let scale = (r.width() / 660.0).max(r.height() / 566.0).min((r.width() / 660.0).min(r.height() / 566.0) * 1.12);
    let image = Rect::from_center_size(r.center(), vec2(660.0, 566.0) * scale);
    let width = ((image.width() * ui.ctx().pixels_per_point()).round() as usize).clamp(330, table::MAX_WIDTH);
    if assets.table.as_ref().map_or(true, |t| t.top != view.top || t.width.abs_diff(width) > 24) { assets.table = Table::new(view.top, width); }
    let now = ui.input(|x| x.time);
    let painter = ui.painter().with_clip_rect(r.shrink(1.0));
    let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    let mut fading = false;
    if let Some(t) = &mut assets.table {
        t.update(ui.ctx(), look(s, view), now, motion);
        let k = ((now - t.changed) / 0.18).clamp(0.0, 1.0) as f32;
        if let (Some(old), true) = (&t.old, k < 1.0) { painter.image(old.id(), image, uv, Color32::WHITE); fading = true; }
        let alpha = if fading { Color32::from_white_alpha((255.0 * k) as u8) } else { Color32::WHITE };
        if let Some(tex) = &t.tex { painter.image(tex.id(), image, uv, alpha); }
    } else {
        note(ui, r.center(), Align2::CENTER_CENTER, "Image de la table indisponible", r.width());
    }
    if fading { ui.ctx().request_repaint(); }

    // Zone survolée ou choisie
    let layout = table::layout(view.top);
    let place = |p: &[f32; 2]| image.min + vec2(p[0], p[1]) * scale;
    let trace = |z: usize, alpha: f32| {
        let points: &[[f32; 2]] = if z == 0 { layout.ring_out } else { layout.zones[z] };
        if !points.is_empty() { painter.add(Shape::closed_line(points.iter().map(place).collect(), Stroke::new(2.5_f32, Color32::from_white_alpha((255.0 * alpha) as u8)))); }
    };
    let resp = ui.interact(r, Id::new("table"), Sense::click());
    let over = resp.hover_pos().and_then(|p| { let q = (p - image.min) / scale; table::hit(view.top, q.x, q.y) });
    let t = if motion { ((now - assets.flash) / 0.24).clamp(0.0, 1.0) as f32 } else { 1.0 };
    let glow = 0.5 + 0.45 * (1.0 - t);
    if t < 1.0 { ui.ctx().request_repaint(); }
    // La zone choisie : tout l'anneau ne s'entoure qu'un instant
    if view.focus == 0 { if t < 1.0 { trace(0, 0.7 * (1.0 - t)); } }
    else if view.focus == 8 { trace(8, glow); trace(9, glow); }
    else { trace(view.focus, glow); }
    if let Some(z) = over {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        if z != 0 { trace(z, 0.95); }
        if resp.clicked() {
            // Sur l'onglet Mute, un clic montre l'autre état du bouton, dans l'aperçu seulement
            if (4..8).contains(&z) && view.tab == 2 { view.flip[z - 4] = !view.flip[z - 4]; }
            view.tab = TAB_OF[z];
            view.focus = if z == 9 { 8 } else { z };
            assets.flash = now;
            ui.ctx().request_repaint();
        }
    }

    // Vue 3D ou vue du dessus
    let switch = Rect::from_min_size(r.min + vec2(10.0, 10.0), vec2(214.0, 34.0));
    ui.painter().rect_filled(switch, 10.0, Color32::from_black_alpha(160));
    for (i, (text, w)) in [("Vue 3D", 88.0), ("Vue du dessus", 120.0)].into_iter().enumerate() {
        let part = Rect::from_min_size(switch.min + vec2(3.0 + i as f32 * 88.0, 3.0), vec2(w, 28.0));
        let on = view.top == (i == 1);
        let resp = ui.interact(part, Id::new(("view", i)), Sense::click());
        if on || resp.hovered() { ui.painter().rect_filled(part, 8.0, Color32::from_white_alpha(if on { 44 } else { 20 })); }
        label(ui.painter(), part.center(), Align2::CENTER_CENTER, text, 13.0, Color32::from_rgb(232, 235, 242), w - 6.0);
        if resp.clicked() { view.top = i == 1; }
    }
}

/// Une ligne : son nom, la couleur choisie, puis les ronds
fn colors(ui: &mut Ui, id: &str, title: &str, ids: &[u8], value: &mut u8, white7: bool, marked: bool) -> bool {
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(w, 62.0), Sense::hover());
    if marked { ui.painter().rect_filled(r, 10.0, th().btn); }
    let (name, _) = color(*value, white7);
    label(ui.painter(), r.min + vec2(10.0, 16.0), Align2::LEFT_CENTER, title, 14.0, th().text, w - 90.0);
    note(ui, pos2(r.right() - 10.0, r.top() + 16.0), Align2::RIGHT_CENTER, name, 80.0);
    let line = Rect::from_min_max(pos2(r.left() + 10.0, r.top() + 29.0), pos2(r.right() - 10.0, r.bottom() - 5.0));
    let list: Vec<(&str, u32)> = ids.iter().map(|&i| color(i, white7)).collect();
    let size = ((line.width() - 20.0) / ids.len() as f32).min(26.0);
    let line = if ids.len() < 8 { Rect::from_min_size(line.min, vec2(ids.len() as f32 * 44.0 - 16.0, line.height())) } else { line };
    let picked = dots(ui, line, id, &list, ids.iter().position(|&i| i == *value), size);
    if let Some(k) = picked { *value = ids[k]; }
    picked.is_some()
}

/// Les 4 effets de l'anneau, en vignettes
fn effects(ui: &mut Ui, p: &mut Profile) -> bool {
    let mut changed = false;
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(w, 148.0), Sense::hover());
    let size = vec2((w - 8.0) / 2.0, 70.0);
    let names = [("Éteint", "Anneau éteint"), ("Réactif au son", "L'anneau suit le son"), ("Fixe", "Couleur fixe"), ("Respiration", "La lumière monte et descend")];
    for (i, (name, tip)) in names.into_iter().enumerate() {
        let tile = Rect::from_min_size(r.min + vec2((i % 2) as f32 * (size.x + 8.0), (i / 2) as f32 * (size.y + 8.0)), size);
        let on = p.ring as usize == i;
        let id = Id::new(("effect", i));
        let resp = ui.interact(tile, id, Sense::click());
        let (body, shade, ink) = pressable(ui, &resp, tile, id, if on { th().accent_bg } else { well() }, th().text);
        ui.painter().rect(body, 12.0, shade, Stroke::new(2.0_f32, if on { th().accent } else { th().line }));
        let c = pos2(body.center().x, body.top() + 26.0);
        let tint = rgb(color(p.color * 2, false).1);
        match i {
            0 => { ui.painter().circle_stroke(c, 11.0, Stroke::new(2.0_f32, th().dim)); }
            1 => for k in 0..6 {
                let a = k as f32 / 6.0 * TAU;
                let [x, y, z] = PAD_COLORS[k % 7].1;
                ui.painter().circle_filled(c + 10.0 * vec2(a.cos(), a.sin()), 3.5, Color32::from_rgb(x, y, z));
            },
            2 => { ui.painter().circle_filled(c, 12.0, tint); }
            _ => for (radius, mix) in [(13.0, 0.25), (9.0, 0.55), (5.0, 1.0)] { ui.painter().circle_filled(c, radius, lerp(shade, tint, mix)); },
        }
        label(ui.painter(), pos2(body.center().x, body.bottom() - 15.0), Align2::CENTER_CENTER, name, 13.0, ink, body.width() - 8.0);
        if resp.on_hover_text(tip).clicked() { p.ring = i as u8; changed = true; }
    }
    changed
}

fn tab_content(ui: &mut Ui, s: &mut Shared, view: &mut View, cmds: &mut Vec<Cmd>) {
    let w = ui.available_width();
    let p = &mut s.p;
    let mut device = false;
    match view.tab {
        0 => {
            ui.label(egui::RichText::new("Effet").size(12.5).color(th().dim));
            device |= effects(ui, p);
            ui.add_space(6.0);
            if p.ring >= 2 {
                let mut value = p.color * 2;
                if colors(ui, "ring-color", "Couleur", &RING, &mut value, false, false) { p.color = value / 2; device = true; }
            } else {
                let text = if p.ring == 0 { "L'anneau est éteint." } else { "La table choisit les couleurs en suivant le son. L'aperçu est indicatif." };
                ui.add(egui::Label::new(egui::RichText::new(text).size(12.5).color(th().dim)).wrap(true));
            }
        }
        1 => for i in 0..4 {
            let (r, _) = ui.allocate_exact_size(vec2(w, 62.0), Sense::hover());
            if view.focus == 10 + i { ui.painter().rect_filled(r, 10.0, th().btn); }
            let chosen = PAD_COLORS.iter().position(|c| c.1 == p.pads[i].color);
            label(ui.painter(), r.min + vec2(10.0, 16.0), Align2::LEFT_CENTER, &format!("Pad {}", i + 1), 14.0, th().text, w - 90.0);
            note(ui, pos2(r.right() - 10.0, r.top() + 16.0), Align2::RIGHT_CENTER, chosen.map_or("Pas réglée", |k| PAD_COLORS[k].0), 80.0);
            let line = Rect::from_min_max(pos2(r.left() + 10.0, r.top() + 29.0), pos2(r.right() - 10.0, r.bottom() - 5.0));
            let list: Vec<(&str, u32)> = PAD_COLORS.iter().map(|&(n, c)| (n, (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32)).collect();
            if let Some(k) = dots(ui, line, ["pad1", "pad2", "pad3", "pad4"][i], &list, chosen, ((line.width() - 20.0) / 8.0).min(26.0)) {
                p.pads[i].color = PAD_COLORS[k].1;
                view.focus = 10 + i;
                cmds.push(Cmd::PadColors);
            }
        },
        2 => {
            device |= colors(ui, "unmuted", "Piste active", &ON, &mut p.unmuted, true, false);
            device |= colors(ui, "muted", "Piste coupée", &OFF, &mut p.muted, false, false);
            let (r, resp) = ui.allocate_exact_size(vec2(w, 40.0), Sense::click());
            label(ui.painter(), pos2(r.left() + 10.0, r.center().y), Align2::LEFT_CENTER, "Voyant des pistes coupées", 14.0, th().text, w - 64.0);
            switch_shape(ui, Rect::from_min_size(pos2(r.right() - 50.0, r.center().y - 11.0), vec2(42.0, 22.0)), Id::new("mute-light"), p.mute_light);
            if resp.on_hover_text("Voyant rouge sur la table quand une piste est coupée").clicked() {
                p.mute_light = !p.mute_light;
                cmds.push(if p.mute_light { Cmd::Device } else { Cmd::LedTest(None) });
            }
            ui.add(egui::Label::new(egui::RichText::new("Clique un bouton Mute sur la table pour voir son autre état. La piste n'est pas coupée.").size(12.5).color(th().dim)).wrap(true));
        }
        3 => for (k, (value, title)) in [(&mut p.live, "Mix live"), (&mut p.personal, "Mix perso"), (&mut p.chat, "Mix chat")].into_iter().enumerate() {
            device |= colors(ui, title, title, &[0, 1, 2, 3, 4, 5, 6, 7], value, false, view.focus == 1 + k);
        },
        _ => {
            ui.label(egui::RichText::new("Bruit et retour casque").size(14.0));
            ui.add(egui::Label::new(egui::RichText::new("Couleur de ces deux touches quand elles sont éteintes.").size(12.5).color(th().dim)).wrap(true));
            let (r, _) = ui.allocate_exact_size(vec2(w, 90.0), Sense::hover());
            let width = (w - 8.0) / 2.0;
            for (i, (name, white)) in [("Blanches", true), ("Sombres", false)].into_iter().enumerate() {
                let tile = Rect::from_min_size(r.min + vec2(i as f32 * (width + 8.0), 0.0), vec2(width, 90.0));
                let on = p.keys_white == white;
                let id = Id::new(("keys", i));
                let resp = ui.interact(tile, id, Sense::click());
                let (body, shade, ink) = pressable(ui, &resp, tile, id, if on { th().accent_bg } else { well() }, th().text);
                ui.painter().rect(body, 12.0, shade, Stroke::new(2.0_f32, if on { th().accent } else { th().line }));
                let key = Rect::from_center_size(body.center() - vec2(0.0, 13.0), vec2(36.0, 30.0));
                ui.painter().rect(key, 8.0, if white { Color32::WHITE } else { Color32::from_rgb(38, 40, 48) }, Stroke::new(1.0_f32, th().off));
                label(ui.painter(), pos2(body.center().x, body.bottom() - 16.0), Align2::CENTER_CENTER, name, 13.0, ink, width - 8.0);
                if resp.clicked() { p.keys_white = white; device = true; }
            }
        }
    }
    if device { cmds.push(Cmd::Device); }
}

pub(super) fn page(ui: &mut Ui, body: Rect, s: &mut Shared, view: &mut View, assets: &mut Assets, cmds: &mut Vec<Cmd>, motion: bool) {
    let side = (body.width() * 0.33).clamp(316.0, 372.0);
    let picture = Rect::from_min_max(body.min, pos2(body.right() - side - 12.0, body.bottom()));
    fx::group(ui, 0, |ui| preview(ui, picture, s, view, assets, motion));

    let x = picture.right() + 12.0;
    let tabs = Rect::from_min_size(pos2(x, body.top()), vec2(side, 66.0));
    let w = (side - 8.0) / 5.0;
    fx::group(ui, 1, |ui| {
    card(ui.painter(), tabs);
    // La pastille et son trait glissent d'un onglet à l'autre
    let x = ui.ctx().animate_value_with_time(Id::new("tab-x"), view.tab as f32 * w, ui.ctx().style().animation_time);
    let slot = Rect::from_min_size(tabs.min + vec2(4.0 + x, 4.0), vec2(w, 58.0)).shrink(2.0);
    fx::glow(ui.painter(), slot, 12.0, th().accent, 0.45, 8.0);
    ui.painter().rect_filled(slot, 12.0, th().accent_bg);
    let [from, to] = th().gradient();
    gradient(ui.painter(), Rect::from_center_size(pos2(slot.center().x, slot.bottom() - 2.0), vec2(w * 0.5, 3.0)), 1.5, from, to);
    for (i, (name, icon)) in TABS.iter().enumerate() {
        let r = Rect::from_min_size(tabs.min + vec2(4.0 + i as f32 * w, 4.0), vec2(w, 58.0));
        let on = view.tab == i;
        let id = Id::new(("tab", i));
        let resp = ui.interact(r, id, Sense::click());
        let hover = ui.ctx().animate_bool_with_time(id.with("h"), resp.hovered(), ui.ctx().style().animation_time);
        let lit = ui.ctx().animate_bool_with_time(id.with("on"), on, ui.ctx().style().animation_time);
        if hover > 0.0 && !on { ui.painter().rect_filled(r.shrink(2.0), 12.0, Color32::from_white_alpha((hover * 16.0) as u8)); }
        let color = lerp(th().dim, th().text, lit.max(hover));
        let pop = 1.0 + 0.3 * (PI * fx::since(ui.ctx(), id.with("pop"), on, 0.22)).sin() * if on { 1.0 } else { 0.0 };
        draw_icon(ui.painter(), *icon, pos2(r.center().x, r.top() + 19.0 - 1.5 * hover), 20.0 * pop, color);
        fx::ripple(ui, &resp, r.shrink(2.0), 12.0, th().accent);
        label(ui.painter(), pos2(r.center().x, r.top() + 41.0), Align2::CENTER_CENTER, name, 12.5, color, w - 4.0);
        if resp.clicked() { view.tab = i; view.focus = FIRST[i]; assets.flash = ui.input(|x| x.time); }
    }
    });

    let light = Rect::from_min_max(pos2(x, body.bottom() - 66.0), body.max);
    let middle = Rect::from_min_max(pos2(x, tabs.bottom() + 10.0), pos2(body.right(), light.top() - 10.0));
    fx::group(ui, 2, |ui| {
        card(ui.painter(), middle);
        let shown = fx::ease(fx::since(ui.ctx(), Id::new("tab-content"), view.tab, 0.22));
        fx::slide(ui, shown, vec2(0.0, 18.0), |ui| area(ui, middle.shrink2(vec2(10.0, 10.0)), "light-tab", |ui| {
            egui::ScrollArea::vertical().id_source(("tab", view.tab)).auto_shrink([false, false]).show(ui, |ui| {
                ui.set_width(ui.available_width() - 4.0);
                tab_content(ui, s, view, cmds);
            });
        }));
    });

    fx::group(ui, 3, |ui| {
    card(ui.painter(), light);
    area(ui, light.shrink2(vec2(14.0, 9.0)), "brightness", |ui| {
        let w = ui.available_width();
        ui.label(egui::RichText::new("Luminosité").size(14.0));
        let slider = egui::Slider::new(&mut s.p.brightness, 0..=100).custom_formatter(|v, _| format!("{v:.0} %"))
            .custom_parser(|t| t.trim().trim_end_matches('%').trim().parse().ok());
        if bar(ui, slider, w).changed() { cmds.push(Cmd::Device); }
    });
    });
}
