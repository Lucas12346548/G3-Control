//! Page Mixage, disposée comme la table : les 4 pistes à gauche, les 2 touches et les 4 pads à droite.
use super::*;

/// Capuchon d'un fader, en métal clair
fn cap(p: &egui::Painter, c: egui::Pos2, h: f32, enabled: bool, hover: f32) {
    let body = Rect::from_center_size(c, vec2(44.0, h));
    let tone = |v: u32| if enabled { lerp(rgb(v), Color32::WHITE, 0.25 * hover) } else { lerp(rgb(v), th().off, 0.6) };
    p.rect_filled(body.translate(vec2(0.0, 4.0)), 8.0, Color32::from_black_alpha(70));
    p.rect_filled(body, 8.0, tone(0xC7CDDA));
    p.rect_filled(Rect::from_min_max(body.min + vec2(3.0, 3.0), pos2(body.right() - 3.0, body.top() + h * 0.3)), 5.0, tone(0xEEF1F7));
    p.rect_filled(Rect::from_min_max(pos2(body.left() + 3.0, body.bottom() - h * 0.3), body.max - vec2(3.0, 3.0)), 5.0, tone(0xDDE1EA));
    for k in -1..=1 { p.rect_filled(Rect::from_center_size(c + vec2(0.0, k as f32 * 6.0), vec2(28.0, 2.0)), 1.0, tone(0x4A5266)); }
}

/// Fader et niveau audio. `shown` est la position dessinée (elle glisse), la valeur retournée est celle choisie.
fn fader(ui: &mut Ui, rect: Rect, id: Id, shown: f32, meter: f32, enabled: bool, muted: bool) -> (Option<u8>, Response) {
    let resp = ui.interact(rect, id, if enabled { Sense::click_and_drag() } else { Sense::hover() });
    let h = (rect.height() * 0.2).clamp(30.0, 52.0);
    let (top, bottom) = (rect.top() + h / 2.0, rect.bottom() - h / 2.0 - 4.0);
    let y = |f: f32| bottom - f.clamp(0.0, 1.0) * (bottom - top);
    let picked = if enabled { resp.interact_pointer_pos().map(|p| (((bottom - p.y) / (bottom - top)).clamp(0.0, 1.0) * 100.0).round() as u8) } else { None };
    let hover = fx::hover(ui.ctx(), id.with("h"), enabled && (resp.hovered() || resp.dragged()));
    let x = rect.center().x - 12.0;
    let shown = picked.map_or(shown, |v| v as f32);
    // La piste s'éteint en douceur quand elle est coupée
    let dim = fx::flip(ui.ctx(), id.with("m"), !enabled || muted);
    let held = fx::flip(ui.ctx(), id.with("g"), resp.dragged());
    let [from, to] = th().gradient();
    let p = ui.painter();
    let groove = |from: f32, to: f32| Rect::from_min_max(pos2(x - 4.0, y(to)), pos2(x + 4.0, y(from)));
    p.rect_filled(groove(0.0, 1.0).expand(1.0), 5.0, lerp(th().bg, Color32::BLACK, if th().light { 0.08 } else { 0.35 }));
    let fill = groove(0.0, shown / 100.0);
    fx::glow(p, fill, 4.0, th().accent, 0.45 * (1.0 - dim), 6.0 + 4.0 * held);
    if fill.height() > 1.0 { gradient(p, fill, 4.0, lerp(from, th().off, dim), lerp(to, th().off, dim)); }
    // Niveau audio en 10 voyants, comme sur la table
    let lit = if enabled && !muted { (meter * 10.0).ceil() as usize } else { 0 };
    for k in 0..10 {
        let c = pos2(x + 40.0, bottom - (bottom - top) * k as f32 / 9.0);
        let color = if k >= lit || meter < 0.01 { lerp(th().card, th().off, 0.55) } else if k >= 9 { RED } else { lerp(lerp(th().accent, th().accent2, k as f32 / 8.0), Color32::WHITE, 0.2) };
        // Le voyant le plus haut allumé rayonne
        if meter >= 0.01 && k + 1 == lit { fx::spot(p, c, 11.0, color, 0.7); }
        p.circle_filled(c, 3.6, color);
    }
    let at = pos2(x, y(shown / 100.0));
    let h = h * (1.0 + 0.08 * held);
    fx::glow(p, Rect::from_center_size(at, vec2(44.0, h)), 8.0, th().accent, 0.5 * hover + 0.35 * held, 11.0);
    cap(p, at, h, enabled, hover);
    (picked, resp)
}

/// Bouton en haut d'une piste : ce qu'elle règle, et le moyen de le changer
fn head(ui: &mut Ui, r: Rect, i: usize, s: &Shared, assets: &mut Assets) -> bool {
    let apps = &s.p.assign[i];
    let empty = apps.is_empty();
    let id = Id::new(("head", i));
    let resp = ui.interact(r, id, Sense::click());
    let (body, shade, color) = pressable(ui, &resp, r, id, if empty { th().accent_bg } else { th().btn }, th().text);
    ui.painter().rect_filled(body, 12.0, shade);
    let name = match apps.len() { 0 => "Ajouter".to_string(), 1 => short_name(&apps[0]), n => format!("{} +{}", short_name(&apps[0]), n - 1) };
    // L'icône s'efface quand le nom a besoin de toute la largeur
    let room_for_icon = text_width(ui, &name, 14.5) <= body.width() - 50.0;
    let left = if room_for_icon && !empty { 42.0 } else { 6.0 };
    let middle = (body.left() + left + body.right() - 6.0) / 2.0;
    if !empty && room_for_icon {
        let icon = Rect::from_center_size(pos2(body.left() + 23.0, body.center().y), Vec2::splat(28.0));
        let path = s.paths.get(&apps[0]).or(s.p.paths.get(&apps[0])).cloned();
        app_icon(ui, assets, icon, &apps[0], path.as_ref());
    }
    let width = body.width() - left - 3.0;
    label(ui.painter(), pos2(middle, body.center().y - 9.0), Align2::CENTER_CENTER, &name, 14.5, color, width);
    let long = format!("Piste {} · Changer", i + 1);
    let under = if empty || text_width(ui, &long, 12.5) > width { format!("Piste {}", i + 1) } else { long };
    note(ui, pos2(middle, body.center().y + 11.0), Align2::CENTER_CENTER, &under, width);
    let tip = if empty { format!("Choisir les applications de la piste {}", i + 1) } else { format!("{}\nClique pour changer", apps.join(", ")) };
    resp.on_hover_text(tip).clicked()
}

fn track(ui: &mut Ui, r: Rect, i: usize, s: &mut Shared, assets: &mut Assets, cmds: &mut Vec<Cmd>, motion: bool, anchor: &mut egui::Pos2) {
    ui.painter().rect_filled(r, 12.0, well());
    let inner = r.shrink(8.0);
    let cx = inner.center().x;
    let top = Rect::from_min_size(inner.min, vec2(inner.width(), 54.0));
    if head(ui, top, i, s, assets) { assets.picker = if assets.picker == Some(i) { None } else { Some(i) }; }
    if assets.picker == Some(i) { *anchor = top.left_bottom() + vec2(0.0, 8.0); }

    let apps = s.p.assign[i].clone();
    let empty = apps.is_empty();
    let muted = s.p.mutes[i];
    // Le bouton "Vers micro" envoie le son de la piste dans le micro ; une piste de micros seuls n'en a pas besoin
    let shareable = apps.iter().any(|a| !is_mic(a));
    let link_rect = Rect::from_min_max(pos2(inner.left(), inner.bottom() - 34.0), inner.right_bottom());
    let mute_rect = Rect::from_min_max(pos2(inner.left(), link_rect.top() - 50.0), pos2(inner.right(), link_rect.top() - 6.0));
    if shareable {
        let on = s.p.to_mic[i];
        let tip = if on { format!("Le son de la piste {} part dans ton micro. Clique pour arrêter.", i + 1) }
            else if apps.iter().any(|a| a.to_lowercase().contains("discord")) { "Envoyer le son de cette piste dans ton micro. Attention : avec Discord, tes amis vont s'entendre.".into() }
            else if apps.iter().any(|a| a == engine::MASTER) { "Envoyer tout le son du PC dans ton micro, sauf Discord".into() }
            else { format!("Envoyer le son de la piste {} dans ton micro", i + 1) };
        let resp = if on { primary(ui, link_rect, Id::new(("tomic", i)), Some(Icon::Link), "Vers micro") }
            else { button(ui, link_rect, Id::new(("tomic", i)), th().btn, Some(Icon::Link), "Vers micro", th().text) };
        if resp.on_hover_text(tip).clicked() { cmds.push(Cmd::ToMic(i)); }
    }
    let value_y = mute_rect.top() - 18.0;
    let fader_rect = Rect::from_min_max(pos2(inner.left(), top.bottom() + 12.0), pos2(inner.right(), value_y - 18.0));

    // Glissement quand la valeur vient de la table ; immédiat à la souris
    let now = ui.input(|x| x.time);
    let target = s.level[i] as f32;
    let dragging = ui.ctx().is_being_dragged(Id::new(("fader", i)));
    let g = &mut assets.glide[i];
    let eased = |g: &Glide| { let t = ((now - g.start) / GLIDE).clamp(0.0, 1.0) as f32; g.from + (g.to - g.from) * t * (2.0 - t) };
    if g.to != target {
        let from = if g.to < 0.0 || dragging || !motion { target } else { eased(g) };
        *g = Glide { from, to: target, start: now };
    }
    let shown = if dragging || !motion { target } else { eased(g) };
    if shown != target { ui.ctx().request_repaint(); }
    let (picked, resp) = fader(ui, fader_rect, Id::new(("fader", i)), shown, assets.meter[i], !empty, muted);
    let voice = voice_track(s) == Some(i);
    if voice { resp.on_hover_text("Volume de ta voix, le même que dans la page Soundboard. Pour monter plus fort, règle-le là-bas."); }
    else if !empty { resp.on_hover_text(format!("Volume de la piste {}. Fais glisser pour régler.", i + 1)); }
    if let Some(v) = picked {
        if v != s.level[i] { s.level[i] = v; cmds.push(Cmd::Level(i, v)); }
        assets.glide[i] = Glide { from: v as f32, to: v as f32, start: now };
    }
    // Piste de la voix : le nombre affiché est ce que Discord reçoit, pas seulement le niveau Windows
    let shown_value = if voice { (s.level[i] as f32 * s.p.mic_volume).round() as u32 } else { s.level[i] as u32 };
    label(ui.painter(), pos2(cx, value_y), Align2::CENTER_CENTER, &format!("{shown_value} %"), 22.0, if empty { th().off } else { th().text }, inner.width());

    if empty {
        ui.painter().rect_filled(mute_rect, 12.0, lerp(well(), th().btn, 0.45));
        content(ui, mute_rect, Some(if muted { Icon::MicOff } else { Icon::Speaker }), "Mute", 14.0, th().off);
    } else {
        let mics = apps.iter().all(|a| is_mic(a));
        let icon = match (mics, muted) { (true, true) => Icon::MicOff, (true, false) => Icon::Mic, _ => Icon::Speaker };
        let (fill, text, color) = if muted { (RED, "Muet", Color32::WHITE) } else { (th().btn, "Mute", th().text) };
        let what = if mics { "le micro" } else { "le son" };
        let tip = if muted { format!("Réactiver {what} de la piste {}", i + 1) } else { format!("Couper {what} de la piste {}", i + 1) };
        // Au changement : un anneau s'échappe du bouton ; coupée, la piste garde un halo rouge
        let t = fx::since(ui.ctx(), Id::new(("mute-fx", i)), muted, 0.25);
        let red = fx::flip(ui.ctx(), Id::new(("mute-red", i)), muted);
        fx::glow(ui.painter(), mute_rect, 10.0, RED, 0.55 * red, 8.0);
        if button(ui, mute_rect, Id::new(("mute", i)), fill, Some(icon), text, color).on_hover_text(tip).clicked() { cmds.push(Cmd::Mute(i)); }
        if t < 1.0 {
            let e = fx::ease(t);
            let tone = if muted { RED } else { th().accent };
            let ring = outline(mute_rect.expand(12.0 * e), 10.0 + 12.0 * e);
            ui.painter().add(Shape::closed_line(ring, Stroke::new(3.0 * (1.0 - t), tone)));
        }
    }
}

/// Touche carrée de la table : réduction du bruit, retour casque
fn key(ui: &mut Ui, r: Rect, id: &str, on: bool, icon: Icon, title: &str, state: &str) -> Response {
    let id = Id::new(id);
    let resp = ui.interact(r, id, Sense::click());
    let (body, shade, color) = pressable(ui, &resp, r, id, if on { th().accent_bg } else { well() }, th().text);
    let lit = fx::flip(ui.ctx(), id.with("on"), on);
    fx::glow(ui.painter(), body, 16.0, th().accent, 0.4 * lit, 9.0);
    ui.painter().rect(body, 16.0, shade, Stroke::new(2.0_f32, lerp(th().line, th().accent, lit)));
    let c = body.center();
    let tall = body.height() >= 92.0;
    if tall { draw_icon(ui.painter(), icon, c - vec2(0.0, 22.0), 22.0, if on { color } else { th().dim }); }
    let shift = if tall { 12.0 } else { 0.0 };
    label(ui.painter(), c + vec2(0.0, shift - 9.0), Align2::CENTER_CENTER, title, 14.0, color, body.width() - 10.0);
    note(ui, c + vec2(0.0, shift + 11.0), Align2::CENTER_CENTER, state, body.width() - 10.0);
    resp
}

/// Un pad : joue ou arrête son son
pub(super) fn pad(ui: &mut Ui, r: Rect, i: usize, s: &Shared, view: &mut View, cmds: &mut Vec<Cmd>, motion: bool) {
    let pad = &s.p.pads[i];
    let empty = pad.file.is_none();
    let id = Id::new(("pad", i, view.page));
    let resp = ui.interact(r, id, Sense::click());
    let [a, b, c] = pad.color;
    let color = Color32::from_rgb(a, b, c);
    let hover = fx::hover(ui.ctx(), id.with("h"), resp.hovered());
    let down = fx::press(ui.ctx(), id.with("d"), resp.is_pointer_button_down_on());
    // Un pad rempli garde sa couleur : on l'assombrit juste assez pour que le texte blanc reste lisible
    let bright = (0.3 * a as f32 + 0.59 * b as f32 + 0.11 * c as f32) / 255.0;
    let shade = |dark: f32| lerp(lerp(lerp(color, Color32::BLACK, (dark + 0.3 * bright).min(0.75)), Color32::WHITE, 0.09 * hover), Color32::BLACK, 0.18 * down);
    let fill = if empty { lerp(well(), Color32::BLACK, 0.18 * down) } else { shade(0.3) };
    let lift = if fx::motion() { 2.0 * hover * (1.0 - down) } else { 0.0 };
    let body = r.shrink(1.0 + 2.5 * down).translate(vec2(0.0, -lift));
    if view.page == 1 && view.sel == i { ui.painter().rect_stroke(r.expand(2.0), 18.0, Stroke::new(2.0_f32, th().text)); }
    // Halo de la couleur du pad : au survol, et qui respire pendant la lecture
    let playing = fx::flip(ui.ctx(), id.with("p"), s.playing[i]);
    let beat = if fx::motion() && s.playing[i] { ui.input(|x| x.time) as f32 } else { 0.0 };
    if !empty { fx::glow(ui.painter(), body, 16.0, color, (0.22 + 0.33 * hover).max(playing * (0.65 + 0.3 * (beat * 5.0).sin())), 8.0 + 5.0 * playing); }
    let edge = Stroke::new(2.0_f32, if empty { lerp(th().line, th().accent, hover) } else { lerp(color, Color32::WHITE, 0.15 + 0.25 * hover) });
    ui.painter().rect(body, 16.0, fill, edge);
    if !empty {
        gradient(ui.painter(), body.shrink(1.0), 15.0, shade(0.48), lerp(shade(0.1), color, 0.2 * playing));
        ui.painter().rect_stroke(body, 16.0, edge);
    }
    let c = body.center();
    if empty {
        draw_icon(ui.painter(), Icon::Plus, c - vec2(0.0, 11.0), 18.0, th().dim);
        note(ui, c + vec2(0.0, 12.0), Align2::CENTER_CENTER, "Ajouter un son", body.width() - 8.0);
    } else {
        let icon = body.height() >= 92.0;
        if icon { draw_icon(ui.painter(), Icon::Note, pos2(c.x, body.top() + 26.0), 24.0, Color32::WHITE); }
        label_two_lines(ui.painter(), c + vec2(0.0, if icon { 6.0 } else { -9.0 }), &pad_title(pad, i), 16.0, Color32::WHITE, body.width() - 14.0);
        let under = if s.p.keys[i] == 0 { format!("Pad {}", i + 1) } else { format!("Pad {} · F{}", i + 1, s.p.keys[i]) };
        label(ui.painter(), pos2(c.x, body.bottom() - 14.0), Align2::CENTER_CENTER, &under, 12.0, Color32::from_white_alpha(210), body.width() - 8.0);
    }
    if s.playing[i] {
        let total = pad.file.as_ref().and_then(|f| s.durations.get(f)).copied();
        match (s.started[i], total) {
            (Some(start), Some(total)) if motion && total > 0.0 => {
                progress_border(ui.painter(), body, 16.0, start.elapsed().as_secs_f32() / total, Stroke::new(4.0_f32, th().text));
                // Petit égaliseur dans le coin, seulement pendant la lecture
                for k in 0..4 {
                    let h = 4.0 + 9.0 * (beat * (7.0 + 1.7 * k as f32) + k as f32 * 2.1).sin().abs();
                    let x = body.right() - 30.0 + 5.0 * k as f32;
                    ui.painter().rect_filled(Rect::from_min_max(pos2(x, body.top() + 22.0 - h), pos2(x + 3.0, body.top() + 22.0)), 1.5, th().text);
                }
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(40));
            }
            _ => { ui.painter().rect_stroke(body, 16.0, Stroke::new(4.0_f32, th().text)); }
        }
    }
    let tip = if empty { format!("Choisir le son du pad {}", i + 1) } else { format!("Jouer ou arrêter le son du pad {} ({})", i + 1, key_name(s.p.keys[i]).replacen('T', "t", 1).replacen('A', "a", 1)) };
    if resp.on_hover_text(tip).clicked() {
        view.sel = i;
        if empty { view.dialog = Some(Dialog::Sound(i)); } else { cmds.push(Cmd::Play(i)); }
    }
}

/// Dessine la page et rend l'endroit où poser la liste des applications
pub(super) fn page(ui: &mut Ui, body: Rect, s: &mut Shared, view: &mut View, assets: &mut Assets, cmds: &mut Vec<Cmd>, motion: bool) -> egui::Pos2 {
    let mut anchor = body.left_top();
    let side = (body.width() * 0.3).clamp(244.0, 320.0);
    let tracks = Rect::from_min_max(body.min, pos2(body.right() - side - 12.0, body.bottom()));
    let inner = tracks.shrink(10.0);
    let w = (inner.width() - 3.0 * 8.0) / 4.0;
    fx::group(ui, 0, |ui| card(ui.painter(), tracks));
    for i in 0..4 {
        let r = Rect::from_min_size(pos2(inner.left() + i as f32 * (w + 8.0), inner.top()), vec2(w, inner.height()));
        fx::group(ui, i, |ui| track(ui, r, i, s, assets, cmds, motion, &mut anchor));
    }

    let x = tracks.right() + 12.0;
    let (_, button_text, ready) = update_state();
    let news = ready.then_some(button_text);
    let below = 40.0 + 26.0 + if news.is_some() { 48.0 } else { 0.0 };
    let keys = Rect::from_min_max(pos2(x, body.top()), pos2(body.right(), body.bottom() - below - 10.0));
    fx::group(ui, 4, |ui| {
        card(ui.painter(), keys);
        let grid = keys.shrink(12.0);
        let (kw, kh) = ((grid.width() - 10.0) / 2.0, (grid.height() - 20.0) / 3.0);
        let cell = |k: usize| Rect::from_min_size(grid.min + vec2((k % 2) as f32 * (kw + 10.0), (k / 2) as f32 * (kh + 10.0)), vec2(kw, kh));
        let noise = s.p.noise.min(2);
        let state = if noise == 0 { "Arrêt".to_string() } else { format!("Niveau {noise}") };
        if key(ui, cell(0), "noise", noise > 0, Icon::Mic, "Bruit", &state).on_hover_text("Réduction du bruit du micro : arrêt, niveau 1 léger, niveau 2 fort. Clique pour changer.").clicked() {
            s.p.noise = (noise + 1) % 3;
            cmds.push(Cmd::Device);
        }
        let state = if s.p.monitor { "Activé" } else { "Coupé" };
        if key(ui, cell(1), "monitor", s.p.monitor, Icon::Headphones, "Retour casque", state).on_hover_text("Entendre ton micro directement dans le casque de la G3").clicked() {
            s.p.monitor = !s.p.monitor;
            cmds.push(Cmd::Device);
        }
        for i in 0..4 { pad(ui, cell(i + 2), i, s, view, cmds, motion); }

        let stop = Rect::from_min_size(pos2(x, keys.bottom() + 10.0), vec2(side, 40.0));
        if button(ui, stop, Id::new("stop"), th().btn, Some(Icon::Stop), "Arrêter les sons", th().text).on_hover_text("Arrêter tous les sons").clicked() { cmds.push(Cmd::Stop); }
        let text = status(s);
        let line = Rect::from_min_size(pos2(x, stop.bottom() + 4.0), vec2(side, 22.0));
        note(ui, line.center(), Align2::CENTER_CENTER, &text, side);
        if !text.is_empty() { ui.interact(line, Id::new("status"), Sense::hover()).on_hover_text(text); }
        if let Some(action) = news {
            let r = Rect::from_min_size(pos2(x, line.bottom() + 6.0), vec2(side, 40.0));
            if primary(ui, r, Id::new("maj"), Some(Icon::Download), &format!("{action} la mise à jour")).on_hover_text("Télécharge la nouvelle version, puis relance G3 Control").clicked() { update::install(); }
        }
    });
    anchor
}
