//! La présentation montrée à la première installation : choix du thème puis visite des fonctions.
//! Les dessins bougent seulement tant qu'elle est ouverte.
use super::*;

const STEPS: [(&str, &str); 6] = [
    ("Bienvenue dans G3 Control", "Il pilote ta table MAONO G3 et reste discret près de l'horloge."),
    ("Tes quatre pistes", "Une piste par fader de la table."),
    ("Ton soundboard", "Des sons que tes amis entendent sur Discord."),
    ("Les lumières de la table", "Tu choisis l'effet et les couleurs."),
    ("Près de l'horloge", "Un clic droit sur l'icône ouvre le menu rapide."),
    ("C'est prêt", "Tu peux revoir cette présentation dans Paramètres."),
];
const POINTS: [&[&str]; 6] = [
    &[],
    &["Choisis les applis de chaque piste, puis règle leur volume.", "Mute coupe le son de la piste, à l'écran et sur la table.", "Le bouton lien envoie le son de la piste dans ton micro."],
    &["Importe un son sur un pad et lance le depuis la table, un clic ou F1 à F12.", "Un deuxième appui l'arrête.", "Sur Discord, il faut le câble virtuel. La page Soundboard te dit quoi faire."],
    &["Anneau éteint, réactif au son, fixe ou en respiration.", "Couleurs des mix, des boutons et des quatre pads.", "Un voyant rouge peut signaler les pistes coupées."],
    &["Sons, lumières et mute sans ouvrir la fenêtre.", "Mode jeu : un jeu en plein écran ferme la fenêtre de G3.", "Fenêtre fermée, G3 rend sa mémoire à Windows."],
    &["La page Profils sauvegarde tes réglages sur une clé USB.", "Les nouvelles versions s'installent depuis le logiciel."],
];

fn finish(s: &mut Shared, view: &mut View) {
    s.p.welcome = false;
    view.step = 0;
}

/// Petite image d'une fenêtre aux couleurs du thème
fn preview(p: &egui::Painter, r: Rect, theme: &theme::Theme) {
    p.rect_filled(r, 8.0, theme.bg);
    let side = Rect::from_min_size(r.min + vec2(5.0, 5.0), vec2(18.0, r.height() - 10.0));
    p.rect_filled(side, 4.0, theme.side);
    p.rect_filled(Rect::from_min_size(side.min + vec2(3.0, 4.0), vec2(12.0, 4.0)), 2.0, theme.accent);
    let body = Rect::from_min_max(pos2(side.right() + 4.0, side.top()), r.max - vec2(5.0, 5.0));
    p.rect_filled(body, 4.0, theme.card);
    p.rect_filled(Rect::from_min_size(body.min + vec2(7.0, 10.0), vec2(body.width() * 0.45, 6.0)), 3.0, theme.accent);
    p.rect_filled(Rect::from_min_size(body.min + vec2(7.0, 23.0), vec2(body.width() - 14.0, 5.0)), 2.5, theme.line);
    p.rect_filled(Rect::from_min_size(body.min + vec2(7.0, 33.0), vec2(body.width() * 0.65, 5.0)), 2.5, theme.line);
}

fn themes(ui: &mut Ui, r: Rect, s: &mut Shared) {
    label(ui.painter(), r.left_top(), Align2::LEFT_TOP, "Choisis ton thème", 14.0, th().text, r.width());
    let gap = 12.0;
    let w = (r.width() - 5.0 * gap) / 6.0;
    for (i, theme) in theme::THEMES.iter().enumerate() {
        let tile = Rect::from_min_size(pos2(r.left() + i as f32 * (w + gap), r.top() + 30.0), vec2(w, w * 0.72));
        let resp = ui.interact(tile.expand2(vec2(2.0, 14.0)), Id::new(("theme", i)), Sense::click());
        preview(ui.painter(), tile, theme);
        let on = s.p.theme as usize == i;
        let edge = if on { Stroke::new(2.5_f32, th().accent) } else { Stroke::new(1.0_f32, if resp.hovered() { th().text } else { th().line }) };
        ui.painter().rect_stroke(tile.expand(2.0), 10.0, edge);
        label(ui.painter(), pos2(tile.center().x, tile.bottom() + 14.0), Align2::CENTER_CENTER, theme.name, 13.0, if on { th().text } else { th().dim }, w);
        if resp.clicked() { s.p.theme = i as u8; }
    }
}

/// Le dessin animé de chaque étape ; `time` reste à zéro quand les animations sont réduites
fn scene(p: &egui::Painter, r: Rect, step: usize, time: f32) {
    let t = th();
    match step {
        1 => {
            let w = 74.0;
            let left = r.center().x - 2.0 * w - 18.0;
            for i in 0..4 {
                let card = Rect::from_min_size(pos2(left + i as f32 * (w + 12.0), r.top()), vec2(w, r.height()));
                p.rect(card, 12.0, t.card, Stroke::new(1.0_f32, t.line));
                let (top, bottom) = (card.top() + 14.0, card.bottom() - 36.0);
                let level = 0.55 + 0.3 * (time * 1.3 + i as f32 * 1.7).sin();
                let y = bottom - level * (bottom - top);
                p.rect_filled(Rect::from_min_max(pos2(card.center().x - 3.0, top), pos2(card.center().x + 3.0, bottom)), 3.0, t.bg);
                p.rect_filled(Rect::from_min_max(pos2(card.center().x - 3.0, y), pos2(card.center().x + 3.0, bottom)), 3.0, if i == 2 { t.off } else { t.accent });
                p.rect_filled(Rect::from_center_size(pos2(card.center().x, y), vec2(26.0, 11.0)), 4.0, t.knob);
                let mute = Rect::from_center_size(pos2(card.center().x - 14.0, card.bottom() - 18.0), vec2(28.0, 22.0));
                p.rect_filled(mute, 6.0, if i == 2 { RED } else { t.btn });
                draw_icon(p, if i == 2 { Icon::MicOff } else { Icon::Mic }, mute.center(), 14.0, if i == 2 { Color32::WHITE } else { t.text });
                let link = mute.translate(vec2(30.0, 0.0));
                p.rect_filled(link, 6.0, if i == 1 { t.accent } else { t.btn });
                draw_icon(p, Icon::Link, link.center(), 14.0, if i == 1 { t.on_accent } else { t.text });
            }
        }
        2 => {
            let side = r.height().min(96.0);
            let left = r.center().x - 2.0 * side - 18.0;
            let playing = (time / 1.4) as usize % 4;
            for i in 0..4 {
                let [a, b, c] = PAD_COLORS[[3, 6, 1, 2][i]].1;
                let color = Color32::from_rgb(a, b, c);
                let pad = Rect::from_min_size(pos2(left + i as f32 * (side + 12.0), r.center().y - side / 2.0), Vec2::splat(side));
                p.rect(pad, 13.0, lerp(t.card, color, 0.3), Stroke::new(1.5_f32, color));
                label(p, pad.center(), Align2::CENTER_CENTER, ["Bravo", "Alarme", "Rire", "Tada"][i], 15.0, t.text, side - 10.0);
                if i == playing && time > 0.0 { progress_border(p, pad.expand(1.0), 13.0, (time / 1.4).fract(), Stroke::new(3.5_f32, t.accent)); }
            }
        }
        3 => {
            let radius = r.height() / 2.0 - 8.0;
            p.circle_stroke(r.center(), radius, Stroke::new(1.0_f32, t.line));
            for k in 0..24 {
                let a = k as f32 / 24.0 * TAU;
                let [x, y, z] = PAD_COLORS[(k / 3 + (time * 2.0) as usize) % 7].1;
                let breath = 0.65 + 0.35 * (time * 2.5 + a * 2.0).sin().abs();
                p.circle_filled(r.center() + radius * vec2(a.cos(), a.sin()), 6.0, lerp(t.card, Color32::from_rgb(x, y, z), breath));
            }
            draw_icon(p, Icon::Palette, r.center(), 34.0, t.accent);
        }
        4 => {
            let menu = Rect::from_center_size(r.center(), vec2(220.0, r.height()));
            p.rect(menu, 12.0, t.card, Stroke::new(1.0_f32, t.line));
            let tile = (menu.width() - 40.0) / 4.0;
            for i in 0..4 {
                let [a, b, c] = PAD_COLORS[[3, 6, 1, 2][i]].1;
                let q = Rect::from_min_size(pos2(menu.left() + 8.0 + i as f32 * (tile + 8.0), menu.top() + 10.0), vec2(tile, 30.0));
                p.rect_filled(q, 7.0, lerp(t.card, Color32::from_rgb(a, b, c), 0.45));
            }
            let lit = (time / 0.8) as usize % 3;
            for (i, (icon, text)) in [(Icon::Bulb, "Lumières"), (Icon::Game, "Mode jeu"), (Icon::Window, "Ouvrir G3 Control")].into_iter().enumerate() {
                let line = Rect::from_min_size(pos2(menu.left() + 6.0, menu.top() + 48.0 + i as f32 * 27.0), vec2(menu.width() - 12.0, 25.0));
                if line.bottom() > menu.bottom() { break; }
                if i == lit { p.rect_filled(line, 7.0, t.btn); }
                draw_icon(p, icon, pos2(line.left() + 14.0, line.center().y), 15.0, t.accent);
                label(p, pos2(line.left() + 30.0, line.center().y), Align2::LEFT_CENTER, text, 13.0, t.text, line.width() - 34.0);
            }
        }
        _ => {
            let radius = r.height() / 2.0 - 10.0;
            p.circle_filled(r.center(), radius * (1.0 + 0.04 * (time * 3.0).sin()), t.accent_bg);
            let at = |x: f32, y: f32| r.center() + radius * vec2(x, y);
            p.add(Shape::line(vec![at(-0.45, 0.02), at(-0.12, 0.34), at(0.46, -0.3)], Stroke::new(7.0_f32, t.accent)));
        }
    }
}

pub fn draw(ctx: &egui::Context, s: &mut Shared, view: &mut View, assets: &mut Assets) {
    let motion = !s.p.reduce_motion;
    let time = if motion { ctx.request_repaint_after(std::time::Duration::from_millis(50)); ctx.input(|x| x.time) as f32 } else { 0.0 };
    egui::CentralPanel::default().frame(egui::Frame::none().fill(th().bg)).show(ctx, |ui| {
        let all = ui.max_rect();
        let card = Rect::from_center_size(all.center(), vec2((all.width() - 60.0).min(700.0), (all.height() - 40.0).min(520.0)));
        ui.painter().rect(card, 18.0, th().side, Stroke::new(1.0_f32, th().line));
        let inner = card.shrink(28.0);
        let step = view.step.min(STEPS.len() - 1);
        ui.painter().image(assets.logo.id(), Rect::from_min_size(inner.min, Vec2::splat(52.0)), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        let x = inner.left() + 68.0;
        label(ui.painter(), pos2(x, inner.top() + 2.0), Align2::LEFT_TOP, STEPS[step].0, 24.0, th().text, inner.right() - x);
        label(ui.painter(), pos2(x, inner.top() + 33.0), Align2::LEFT_TOP, STEPS[step].1, 14.0, th().dim, inner.right() - x);

        let footer = inner.bottom() - 34.0;
        if step == 0 {
            themes(ui, Rect::from_min_max(pos2(inner.left(), inner.top() + 140.0), pos2(inner.right(), footer)), s);
            label(ui.painter(), pos2(inner.left(), footer - 56.0), Align2::LEFT_CENTER, "Tu peux le changer plus tard dans Paramètres.", 13.0, th().dim, inner.width());
        } else {
            let picture = Rect::from_min_size(pos2(inner.left(), inner.top() + 78.0), vec2(inner.width(), (footer - inner.top() - 190.0).clamp(90.0, 170.0)));
            scene(ui.painter(), picture, step, time);
            for (i, point) in POINTS[step].iter().enumerate() {
                let y = picture.bottom() + 28.0 + i as f32 * 26.0;
                ui.painter().circle_filled(pos2(inner.left() + 6.0, y), 3.5, th().accent);
                label(ui.painter(), pos2(inner.left() + 20.0, y), Align2::LEFT_CENTER, point, 14.0, th().text, inner.width() - 20.0);
            }
        }

        let last = step == STEPS.len() - 1;
        let next = Rect::from_min_size(pos2(inner.right() - 130.0, footer), vec2(130.0, 34.0));
        if button(ui, next, Id::new("w-next"), th().accent, None, if last { "Commencer" } else { "Suivant" }, th().on_accent).clicked() {
            if last { finish(s, view) } else { view.step = step + 1; }
        }
        if step > 0 {
            let back = next.translate(vec2(-108.0, 0.0)).with_max_x(next.left() - 8.0);
            if button(ui, back, Id::new("w-back"), th().btn, None, "Retour", th().text).clicked() { view.step = step - 1; }
        }
        if !last {
            let skip = Rect::from_min_size(pos2(inner.left(), footer), vec2(90.0, 34.0));
            if button(ui, skip, Id::new("w-skip"), th().btn, None, "Passer", th().dim).clicked() { finish(s, view); }
        }
        for i in 0..STEPS.len() {
            let c = pos2(inner.center().x - 40.0 + i as f32 * 16.0 - 20.0, footer + 17.0);
            ui.painter().circle_filled(c, if i == step { 4.5 } else { 3.0 }, if i == step { th().accent } else { th().off });
        }
    });
}
