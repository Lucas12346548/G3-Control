//! Le menu rapide ouvert près de l'horloge : sons, pistes, lumières et réglages sans ouvrir la fenêtre.
use super::*;

pub const WIDTH: f32 = 316.0;

enum End { Nothing, Toggle(bool), Fold(bool) }

fn row(ui: &mut Ui, icon: Icon, text: &str, end: End) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
    let hover = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), ui.ctx().style().animation_time);
    ui.painter().rect_filled(r, 8.0, lerp(th().card, th().btn, hover));
    fx::ripple(ui, &resp, r, 8.0, th().accent);
    let shift = if fx::motion() { 3.0 * hover } else { 0.0 };
    draw_icon(ui.painter(), icon, pos2(r.left() + 17.0 + shift, r.center().y), 17.0, lerp(th().dim, th().accent, hover));
    label(ui.painter(), pos2(r.left() + 34.0 + shift, r.center().y), Align2::LEFT_CENTER, text, 14.0, th().text, r.width() - 82.0);
    match end {
        End::Nothing => {}
        End::Toggle(on) => switch_shape(ui, Rect::from_min_size(pos2(r.right() - 42.0, r.center().y - 9.0), vec2(34.0, 18.0)), resp.id, on),
        End::Fold(open) => {
            let c = pos2(r.right() - 16.0, r.center().y);
            let pts = if open { vec![c + vec2(-4.0, -2.0), c + vec2(0.0, 2.0), c + vec2(4.0, -2.0)] } else { vec![c + vec2(-2.0, -4.0), c + vec2(2.0, 0.0), c + vec2(-2.0, 4.0)] };
            ui.painter().add(Shape::line(pts, Stroke::new(1.6_f32, th().dim)));
        }
    }
    resp.clicked()
}
fn line(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 7.0), Sense::hover());
    ui.painter().hline(r.x_range().shrink(6.0), r.center().y, Stroke::new(1.0_f32, th().line));
}
/// Quatre cases sur une ligne
fn four(ui: &mut Ui, height: f32) -> [Rect; 4] {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let w = (r.width() - 18.0) / 4.0;
    std::array::from_fn(|i| Rect::from_min_size(pos2(r.left() + i as f32 * (w + 6.0), r.top()), vec2(w, height)))
}

fn lights(ui: &mut Ui, s: &mut Shared, cmds: &mut Vec<Cmd>) {
    let p = &mut s.p;
    let mut changed = false;
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::hover());
    let choices = [("Éteint", "Anneau éteint"), ("Son", "L'anneau suit le son"), ("Fixe", "Couleur fixe"), ("Respire", "La lumière monte et descend")];
    if let Some(v) = segmented(ui, r, "m-ring", &choices, p.ring.min(3) as usize) { p.ring = v as u8; changed = true; }
    for (i, cell) in four(ui, 26.0).into_iter().enumerate() {
        let hex = PALETTE[i * 2].1;
        let resp = ui.interact(cell, Id::new(("m-color", i)), Sense::click());
        ui.painter().circle_filled(cell.center(), if resp.hovered() { 10.0 } else { 9.0 }, Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8));
        if p.color as usize == i { ui.painter().circle_stroke(cell.center(), 12.0, Stroke::new(2.0_f32, th().text)); }
        if resp.on_hover_text(format!("Anneau : {}", PALETTE[i * 2].0)).clicked() { p.color = i as u8; changed = true; }
    }
    ui.spacing_mut().slider_width = ui.available_width() - 70.0;
    changed |= ui.add(egui::Slider::new(&mut p.brightness, 0..=100).trailing_fill(true)).on_hover_text("Intensité des lumières").changed();
    if row(ui, Icon::Bulb, "Touches en blanc", End::Toggle(p.keys_white)) { p.keys_white = !p.keys_white; changed = true; }
    if row(ui, Icon::MicOff, "Voyant rouge des pistes coupées", End::Toggle(p.mute_light)) {
        p.mute_light = !p.mute_light;
        cmds.push(if p.mute_light { Cmd::Device } else { Cmd::LedTest(None) });
    }
    if changed { cmds.push(Cmd::Device); }
}

/// Dessine le menu et rend la hauteur qu'il lui faut
pub fn draw(ctx: &egui::Context, s: &mut Shared, view: &mut View, assets: &mut Assets, cmds: &mut Vec<Cmd>) -> f32 {
    prepare(ctx, s, view, assets);
    let now = ctx.input(|x| x.time);
    let start = *assets.page_time.get_or_insert(now);
    fx::begin(!s.p.reduce_motion && !view.still, now, start, 0.0);
    let mut height = 0.0;
    egui::CentralPanel::default().frame(egui::Frame::none().fill(th().card)).show(ctx, |ui| {
        let all = ui.max_rect();
        ui.painter().rect_stroke(all.shrink(0.5), 12.0, Stroke::new(1.0_f32, th().line));
        let area = Rect::from_min_size(all.min + vec2(10.0, 10.0), vec2(all.width() - 20.0, 2000.0));
        let mut ui = ui.child_ui(area, egui::Layout::top_down(egui::Align::Min));
        let ui = &mut ui;
        ui.spacing_mut().item_spacing = vec2(6.0, 4.0);

        // Le menu se remplit de haut en bas
        let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
        let [from, to] = th().head;
        gradient(ui.painter(), head.expand2(vec2(2.0, 2.0)), 10.0, from, to);
        assets.draw_logo(ui.painter(), Rect::from_min_size(head.min + vec2(2.0, 3.0), Vec2::splat(34.0)));
        label(ui.painter(), head.min + vec2(46.0, 3.0), Align2::LEFT_TOP, concat!("G3 Control ", env!("CARGO_PKG_VERSION")), 15.0, Color32::WHITE, head.width() - 46.0);
        let dot = if s.connected { GREEN } else { WARN };
        ui.painter().circle_filled(head.min + vec2(50.0, 30.0), 4.0, dot);
        label(ui.painter(), head.min + vec2(60.0, 30.0), Align2::LEFT_CENTER, if s.connected { "G3 connectée" } else { "G3 absente : branche le câble USB" }, 12.5, Color32::from_white_alpha(215), head.width() - 60.0);

        // Les quatre sons
        fx::group(ui, 1, |ui| for (i, cell) in four(ui, 52.0).into_iter().enumerate() {
            let pad = &s.p.pads[i];
            let [a, b, c] = pad.color;
            let color = Color32::from_rgb(a, b, c);
            let empty = pad.file.is_none();
            let resp = ui.interact(cell, Id::new(("m-pad", i)), Sense::click());
            let hover = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), ui.ctx().style().animation_time);
            if !empty { fx::glow(ui.painter(), cell, 10.0, color, if s.playing[i] { 0.8 } else { 0.5 * hover }, 7.0); }
            let fill = if empty { lerp(th().btn, th().accent_bg, hover) } else { lerp(th().card, color, 0.3 + 0.15 * hover) };
            ui.painter().rect(cell, 10.0, fill, Stroke::new(if s.playing[i] { 3.0_f32 } else { 1.0 }, if s.playing[i] { th().accent } else if empty { th().line } else { color }));
            if empty { draw_icon(ui.painter(), Icon::Plus, cell.center(), 16.0, th().dim); }
            else { label_two_lines(ui.painter(), cell.center(), &pad_title(pad, i), 12.0, th().text, cell.width() - 8.0); }
            let tip = if empty { format!("Choisir le son du pad {}", i + 1) } else { format!("Jouer ou arrêter le son du pad {}", i + 1) };
            fx::shockwave(ui, &resp, cell, 10.0, if empty { th().accent } else { color });
            if resp.on_hover_text(tip).clicked() { if empty { view.action = Some(Action::Open(1)); } else { cmds.push(Cmd::Play(i)); } }
        });
        // Les quatre boutons Mute
        fx::group(ui, 2, |ui| for (i, cell) in four(ui, 40.0).into_iter().enumerate() {
            let muted = s.p.mutes[i];
            let used = !s.p.assign[i].is_empty();
            let resp = ui.interact(cell, Id::new(("m-mute", i)), Sense::click());
            let hover = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered() && used, ui.ctx().style().animation_time);
            let red = ui.ctx().animate_bool_with_time(resp.id.with("m"), muted, ui.ctx().style().animation_time);
            fx::glow(ui.painter(), cell, 10.0, RED, 0.5 * red, 6.0);
            ui.painter().rect_filled(cell, 10.0, lerp(lerp(th().btn, th().text, 0.1 * hover), RED, red));
            fx::shockwave(ui, &resp, cell, 10.0, RED);
            let color = if muted { Color32::WHITE } else if used { th().text } else { th().off };
            draw_icon(ui.painter(), if muted { Icon::MicOff } else { Icon::Mic }, pos2(cell.center().x, cell.top() + 14.0), 15.0, color);
            let name = s.p.assign[i].first().map(|a| short_name(a)).unwrap_or_else(|| format!("Piste {}", i + 1));
            label(ui.painter(), pos2(cell.center().x, cell.bottom() - 9.0), Align2::CENTER_CENTER, &name, 11.0, color, cell.width() - 6.0);
            if used && resp.on_hover_text(format!("Couper ou réactiver la piste {}", i + 1)).clicked() { cmds.push(Cmd::Mute(i)); }
        });
        fx::group(ui, 3, |ui| {
        line(ui);
        if row(ui, Icon::Bulb, "Lumières de la table", End::Fold(view.lights)) { view.lights = !view.lights; }
        if view.lights { lights(ui, s, cmds); }
        if row(ui, Icon::Stop, "Arrêter les sons", End::Nothing) { cmds.push(Cmd::Stop); }
        if row(ui, Icon::Speaker, "Couper le soundboard", End::Toggle(s.p.board_mute)) { s.p.board_mute = !s.p.board_mute; cmds.push(Cmd::Volumes); }
        });
        fx::group(ui, 4, |ui| {
        line(ui);
        if row(ui, Icon::Game, "Mode jeu", End::Toggle(s.p.game_mode)) { s.p.game_mode = !s.p.game_mode; }
        if row(ui, Icon::Power, "Démarrer avec Windows", End::Toggle(view.auto)) { view.auto = !view.auto; tray::set_autostart(view.auto); }
        line(ui);
        if row(ui, Icon::Window, "Ouvrir G3 Control", End::Nothing) { view.action = Some(Action::Open(0)); }
        if view.window && row(ui, Icon::Stop, "Masquer la fenêtre", End::Nothing) { view.action = Some(Action::Hide); }
        if row(ui, Icon::Refresh, "Redémarrer la connexion à la G3", End::Nothing) { cmds.push(Cmd::Reconnect); }
        if update::enabled() {
            let (text, ready) = match update::state() {
                update::State::Available(v) => (format!("Installer la version {v}"), true),
                update::State::Checking => ("Recherche en cours…".into(), false),
                update::State::Installing(v) => (format!("Installation de la {v}…"), false),
                update::State::UpToDate => ("Tu as la dernière version".into(), false),
                update::State::Failed => ("Mise à jour impossible. Réessayer".into(), false),
                update::State::Idle => ("Chercher une mise à jour".into(), false),
            };
            if row(ui, Icon::Download, &text, End::Nothing) { if ready { update::install(); } else { update::look(); } }
        }
        if row(ui, Icon::Power, "Quitter", End::Nothing) { view.action = Some(Action::Quit); }
        });
        height = ui.min_rect().height() + 20.0;
    });
    height
}
