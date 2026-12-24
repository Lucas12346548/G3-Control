//! Page Soundboard : les 4 pads, les réglages du pad choisi, et le chemin vers Discord.
use super::*;

const HEAD: f32 = 50.0;

fn title(ui: &mut Ui, text: &str) { ui.label(egui::RichText::new(text).size(17.0).color(th().text)); }
fn small(ui: &mut Ui, text: &str) { ui.label(egui::RichText::new(text).size(12.5).color(th().dim)); }
/// Nom d'un réglage, avec de l'air au-dessus
fn field(ui: &mut Ui, text: &str) { ui.add_space(6.0); small(ui, text); }

/// Carte avec son bandeau : icône, titre et trait
fn panel(ui: &Ui, r: Rect, icon: Icon, text: &str) {
    let p = ui.painter();
    card(p, r);
    let badge = Rect::from_min_size(r.min + vec2(14.0, 11.0), Vec2::splat(30.0));
    let [from, to] = th().gradient();
    gradient(p, badge, 9.0, from, to);
    draw_icon(p, icon, badge.center(), 17.0, th().on_accent);
    label(p, pos2(badge.right() + 12.0, badge.center().y), Align2::LEFT_CENTER, text, 16.5, th().text, r.width() - 72.0);
    p.line_segment([pos2(r.left() + 1.0, r.top() + HEAD), pos2(r.right() - 1.0, r.top() + HEAD)], Stroke::new(1.0_f32, th().line));
}

/// Contenu d'une carte, qui défile si la fenêtre est petite
fn column(ui: &mut Ui, r: Rect, id: &str, content: impl FnOnce(&mut Ui)) {
    area(ui, r.shrink2(vec2(16.0, 10.0)), id, |ui| {
        egui::ScrollArea::vertical().id_source(id).auto_shrink([false, false]).show(ui, |ui| {
            ui.set_width(ui.available_width() - 4.0);
            ui.spacing_mut().item_spacing.y = 7.0;
            // Champs et listes : plus hauts, arrondis, avec un contour
            ui.spacing_mut().interact_size.y = 36.0;
            ui.spacing_mut().button_padding = vec2(12.0, 9.0);
            let v = ui.visuals_mut();
            v.extreme_bg_color = well();
            for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] { w.rounding = 11.0.into(); }
            v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, th().line);
            v.widgets.inactive.weak_bg_fill = well();
            content(ui);
        });
    });
}

/// Ligne : icône et nom à gauche, interrupteur à droite. Toute la ligne se clique.
fn toggle(ui: &mut Ui, icon: Icon, value: &mut bool, text: &str, tip: &str) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click());
    let resp = resp.on_hover_text(tip);
    if resp.clicked() { *value = !*value; }
    draw_icon(ui.painter(), icon, pos2(r.left() + 10.0, r.center().y), 18.0, if *value { th().accent } else { th().dim });
    label(ui.painter(), pos2(r.left() + 28.0, r.center().y), Align2::LEFT_CENTER, text, 13.5, th().text, r.width() - 78.0);
    switch_shape(ui, Rect::from_min_size(pos2(r.right() - 44.0, r.center().y - 12.0), vec2(44.0, 24.0)), resp.id, *value);
    resp.clicked()
}

/// Curseur de volume : nom et valeur au-dessus (la valeur se tape aussi), piste aux couleurs du thème
fn volume(ui: &mut Ui, icon: Option<Icon>, text: &str, value: &mut f32, max: f32) -> bool {
    let before = *value;
    let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
    let left = if let Some(i) = icon { draw_icon(ui.painter(), i, pos2(head.left() + 10.0, head.center().y), 18.0, th().accent); head.left() + 28.0 } else { head.left() };
    label(ui.painter(), pos2(left, head.center().y), Align2::LEFT_CENTER, text, if icon.is_some() { 13.5 } else { 12.5 }, if icon.is_some() { th().text } else { th().dim }, head.right() - 62.0 - left);
    ui.scope(|ui| {
        ui.spacing_mut().interact_size.y = 22.0;
        ui.spacing_mut().button_padding = vec2(4.0, 2.0);
        let v = ui.visuals_mut();
        v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
        v.widgets.inactive.bg_stroke = Stroke::NONE;
        let at = Rect::from_min_max(pos2(head.right() - 60.0, head.top()), head.max);
        ui.put(at, egui::DragValue::new(value).clamp_range(0.0..=max).speed(max / 250.0)
            .custom_formatter(|v, _| format!("{:.0} %", v * 100.0))
            .custom_parser(|t| t.trim().trim_end_matches('%').trim().parse::<f64>().ok().map(|v| v / 100.0)));
    });
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::click_and_drag());
    let (from_x, span) = (r.left() + 10.0, r.width() - 20.0);
    if resp.clicked() || resp.dragged() {
        if let Some(p) = resp.interact_pointer_pos() { *value = ((p.x - from_x) / span).clamp(0.0, 1.0) * max; }
    }
    let hover = fx::hover(ui.ctx(), resp.id.with("h"), resp.hovered() || resp.dragged());
    let knob = pos2(from_x + span * (*value / max).clamp(0.0, 1.0), r.center().y);
    let track = Rect::from_min_max(pos2(r.left() + 2.0, r.center().y - 3.5), pos2(r.right() - 2.0, r.center().y + 3.5));
    let p = ui.painter();
    p.rect_filled(track, 3.5, lerp(well(), th().text, 0.1));
    let [dark, light] = th().gradient();
    gradient(p, Rect::from_min_max(track.min, pos2(knob.x.max(track.left() + 7.0), track.bottom())), 3.5, dark, light);
    fx::glow(p, Rect::from_center_size(knob, Vec2::splat(18.0)), 9.0, th().accent, 0.35 + 0.35 * hover, 7.0);
    p.circle_filled(knob, 9.0 + 1.0 * hover, Color32::WHITE);
    *value != before
}

/// Un bouton sur toute la largeur disponible
fn wide(ui: &mut Ui, width: f32, text: &str, id: &str, main: bool, icon: Option<Icon>) -> Response {
    let (r, _) = ui.allocate_exact_size(vec2(width, 42.0), Sense::hover());
    if main { return primary(ui, r, Id::new(id), icon, text); }
    let resp = button(ui, r, Id::new(id), th().btn, icon, text, th().text);
    ui.painter().rect_stroke(r, 10.0, Stroke::new(1.0_f32, th().line));
    resp
}

/// Choix d'un périphérique : son nom au-dessus de la liste
fn device(ui: &mut Ui, name: &str, value: &mut String, list: &[String], tip: &str) -> bool {
    let mut changed = false;
    small(ui, name);
    let width = ui.available_width() - 4.0;
    egui::ComboBox::from_id_source(name).width(width).wrap(true).selected_text(value.as_str()).show_ui(ui, |ui| {
        for n in list { changed |= ui.selectable_value(value, n.clone(), n).changed(); }
    }).response.on_hover_text(tip);
    changed
}

/// Une phrase qui dit si Discord reçoit bien les sons, et quoi faire sinon
fn discord_state(s: &Shared, view: &View) -> (Color32, &'static str) {
    let p = &s.p;
    if !view.outputs.iter().any(|n| is_virtual(n)) {
        (WARN, "Aucun câble virtuel détecté. Discord ne peut pas recevoir les sons.")
    } else if !is_virtual(&p.output) {
        (WARN, "Cette destination n'est pas un câble virtuel. Discord ne recevra rien.")
    } else if s.discord == Some(false) {
        (WARN, "Discord écoute ton micro directement : le volume de G3 ne sert à rien. Dans Discord, choisis CABLE Output.")
    } else if s.discord == Some(true) {
        (GREEN, "Discord écoute bien G3. Coupe le gain automatique et la suppression du bruit dans Discord.")
    } else if p.wired {
        (GREEN, "Tout est prêt. Dans Discord, laisse le micro sur Par défaut et coupe le gain automatique.")
    } else if p.discord_auto && !view.auto {
        (WARN, "Active Démarrer avec Windows dans Réglages pour le réglage automatique.")
    } else {
        (th().accent, "Dans Discord, choisis CABLE Output comme périphérique d'entrée.")
    }
}

/// Les réglages du pad choisi
fn editor(ui: &mut Ui, s: &mut Shared, view: &mut View, cmds: &mut Vec<Cmd>) {
    let i = view.sel.min(3);
    let w = ui.available_width();
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
        let [a, b, c] = s.p.pads[i].color;
        fx::glow(ui.painter(), r.shrink(2.0), 9.0, Color32::from_rgb(a, b, c), 0.6, 7.0);
        ui.painter().circle_filled(r.center(), 9.0, Color32::from_rgb(a, b, c));
        title(ui, &format!("Pad {}", i + 1));
    });
    field(ui, "Nom");
    let name = egui::TextEdit::singleline(&mut s.p.pads[i].name).id(Id::new(("name", i))).desired_width(w - 24.0).margin(egui::Margin::symmetric(12.0, 10.0));
    ui.add(name).on_hover_text("Nom affiché sur le pad");
    ui.add_space(6.0);
    if volume(ui, None, "Volume de ce son", &mut s.p.pads[i].volume, 1.0) { cmds.push(Cmd::Volumes); }
    field(ui, "Touche du clavier");
    let keys = egui::ComboBox::from_id_source(("key", i)).width(w - 4.0).selected_text(key_name(s.p.keys[i])).show_ui(ui, |ui| {
        ui.selectable_value(&mut s.p.keys[i], 0, "Aucune");
        for k in 1..=12u8 { ui.selectable_value(&mut s.p.keys[i], k, format!("F{k}")); }
    });
    // Bulle d'aide seulement menu fermé, sinon elle cache "Aucune"
    if keys.inner.is_none() { keys.response.on_hover_text("Touche du clavier, quand la fenêtre est active"); }
    field(ui, "Couleur, à l'écran et sur la table");
    let (r, _) = ui.allocate_exact_size(vec2(w, 38.0), Sense::hover());
    let colors: Vec<(&str, u32)> = PAD_COLORS.iter().map(|&(n, c)| (n, (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32)).collect();
    let chosen = PAD_COLORS.iter().position(|c| c.1 == s.p.pads[i].color);
    if let Some(k) = dots(ui, r.shrink2(vec2(3.0, 0.0)), "padcolor", &colors, chosen, ((w - 44.0) / 8.0).min(28.0)) {
        s.p.pads[i].color = PAD_COLORS[k].1;
        cmds.push(Cmd::PadColors);
    }
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        let half = (w - 10.0) / 2.0;
        if wide(ui, half, "Choisir un fichier", "import", true, Some(Icon::Folder)).on_hover_text("Choisir un fichier WAV, MP3, OGG ou FLAC").clicked() { view.dialog = Some(Dialog::Sound(i)); }
        if wide(ui, half, "Retirer le son", "remove", false, Some(Icon::Trash)).on_hover_text("Retirer le son de ce pad").clicked() { if s.playing[i] { cmds.push(Cmd::Play(i)); } s.p.pads[i].file = None; }
    });
    let file = s.p.pads[i].file.as_ref().and_then(|f| f.file_name()).map(|f| f.to_string_lossy().into_owned()).unwrap_or("Aucun fichier".into());
    let (r, resp) = ui.allocate_exact_size(vec2(w, 18.0), Sense::hover());
    note(ui, r.left_center(), Align2::LEFT_CENTER, &file, w);
    resp.on_hover_text(file);
    small(ui, "WAV, MP3, OGG ou FLAC");
}

fn discord(ui: &mut Ui, s: &mut Shared, view: &mut View, cmds: &mut Vec<Cmd>) {
    let mut re = false;
    let w = ui.available_width();
    // Plus serré que les autres colonnes : tout doit tenir sans défiler
    ui.spacing_mut().item_spacing.y = 4.0;
    ui.spacing_mut().interact_size.y = 32.0;
    ui.spacing_mut().button_padding = vec2(12.0, 7.0);
    {
        let p = &mut s.p;
        // Le câble n'est pas un micro : il ne figure pas dans la liste
        let mics: Vec<String> = view.inputs.iter().filter(|n| !is_virtual(n)).cloned().collect();
        // Choisir un micro suffit : la voix est alors mélangée aux sons
        let picked = device(ui, "Mon micro", &mut p.input, &mics, "Ta voix part vers Discord avec les sons");
        if picked { p.mic_on = true; }
        re |= picked;
        let phones: Vec<String> = view.outputs.iter().filter(|n| !is_virtual(n)).cloned().collect();
        re |= device(ui, "Mon casque (retour)", &mut p.monitor_dev, &phones, "Sortie où tu entends les sons");
        re |= device(ui, "Vers Discord (câble virtuel)", &mut p.output, &view.outputs, "Sortie qui reçoit les sons pour Discord");
    }
    let cable = view.outputs.iter().any(|n| is_virtual(n));
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        let width = if cable { w } else { (w - 8.0) * 0.4 };
        if wide(ui, width, "Actualiser", "refresh", false, Some(Icon::Refresh)).on_hover_text("Chercher à nouveau les sorties et les micros").clicked() {
            view.outputs = names(false); view.inputs = names(true); use_cable(&mut s.p, &view.outputs); re = true;
        }
        if !cable && wide(ui, w - width - 8.0, "Installer le câble", "cable", true, None).on_hover_text("Télécharge VB-CABLE sur le site officiel et lance son installation").clicked() { view.dialog = Some(Dialog::Cable); }
    });
    if !cable { small(ui, "Après l'installation, redémarre le PC. Si tu n'entends plus rien, remets ton casque dans les réglages de son de Windows."); }
    re |= toggle(ui, Icon::Mic, &mut s.p.mic_on, "Envoyer ma voix avec les sons", "Envoie ta voix avec les sons");
    // Jusqu'à dix fois la voix : au-delà de 100 % elle peut saturer.
    // Même nombre que sur la piste du micro : le niveau de son fader compte dedans.
    let track = voice_track(s);
    let name = match track { Some(t) => format!("Volume de ma voix (piste {})", t + 1), None => "Volume de ma voix".into() };
    let mut voice = s.p.mic_volume * track.map_or(1.0, |t| s.level[t] as f32 / 100.0);
    if volume(ui, None, &name, &mut voice, 10.0) {
        s.p.mic_volume = voice;
        // Le fader de la piste repasse à fond : les deux affichent la valeur choisie
        if let Some(t) = track { if s.level[t] != 100 { s.level[t] = 100; cmds.push(Cmd::Level(t, 100)); } }
        cmds.push(Cmd::Volumes);
    }
    // Niveau réellement envoyé : plein, la voix est au maximum
    let (r, resp) = ui.allocate_exact_size(vec2(w, 8.0), Sense::hover());
    ui.painter().rect_filled(r, 4.0, well());
    if s.voice > 0.0 { ui.painter().rect_filled(Rect::from_min_size(r.min, vec2(r.width() * s.voice.min(1.0), r.height())), 4.0, if s.voice > 0.9 { WARN } else { GREEN }); }
    resp.on_hover_text("Ce que Discord reçoit de ta voix en ce moment");
    re |= toggle(ui, Icon::Refresh, &mut s.p.discord_auto, "Micro Discord automatique", "Met le câble en micro par défaut de Windows tant que G3 Control tourne");
    // L'état, dans un encadré à sa couleur
    let (color, text) = discord_state(s, view);
    egui::Frame::none().fill(lerp(th().card, color, 0.1)).stroke(Stroke::new(1.0_f32, lerp(th().card, color, 0.4))).rounding(12.0).inner_margin(10.0).show(ui, |ui| {
        ui.set_width(w - 26.0);
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(10.0, 16.0), Sense::hover());
            ui.painter().circle_filled(r.center(), 4.5, color);
            ui.add(egui::Label::new(egui::RichText::new(text).size(12.5)).wrap(true));
        });
        ui.hyperlink_to(egui::RichText::new("VB-CABLE, de VB-Audio, donationware : vb-cable.com").size(11.5), "https://vb-cable.com").on_hover_text("Ouvre le site de VB-CABLE");
    });
    if re { cmds.push(Cmd::Reopen); }
}

pub(super) fn page(ui: &mut Ui, body: Rect, s: &mut Shared, view: &mut View, cmds: &mut Vec<Cmd>, motion: bool) {
    const GAP: f32 = 14.0;
    let left = (body.width() * 0.265).clamp(232.0, 290.0);
    let right = (body.width() * 0.325).clamp(278.0, 350.0);

    // Les 4 pads, puis le volume et l'arrêt
    let cell = (left - 28.0 - 12.0) / 2.0;
    let tall = cell.min(((body.height() - 336.0) / 2.0).max(64.0));
    let pads = Rect::from_min_size(body.min, vec2(left, HEAD + 2.0 * tall + 12.0 + 48.0));
    fx::group(ui, 0, |ui| panel(ui, pads, Icon::Grid, "Pads"));
    for i in 0..4 {
        let at = pads.min + vec2(14.0, HEAD + 14.0) + vec2((i % 2) as f32 * (cell + 12.0), (i / 2) as f32 * (tall + 12.0));
        fx::group(ui, i, |ui| mix::pad(ui, Rect::from_min_size(at, vec2(cell, tall)), i, s, view, cmds, motion));
    }
    fx::group(ui, 1, |ui| note(ui, pos2(pads.center().x, pads.bottom() - 15.0), Align2::CENTER_CENTER, if left >= 270.0 { "Un clic joue le son. Un second clic l'arrête." } else { "Un clic joue, un autre arrête." }, left - 16.0));
    let under = Rect::from_min_max(pos2(body.left(), pads.bottom() + GAP), pos2(pads.right(), body.bottom()));
    fx::group(ui, 1, |ui| {
        card(ui.painter(), under);
        column(ui, under, "board-volume", |ui| {
            let w = ui.available_width();
            if volume(ui, Some(Icon::Speaker), "Volume des sons", &mut s.p.board_volume, 1.5) { cmds.push(Cmd::Volumes); }
            if toggle(ui, Icon::Headphones, &mut s.p.monitor_on, "Entendre les sons", "Joue aussi les sons dans ton casque") { cmds.push(Cmd::Reopen); }
            if toggle(ui, Icon::MicOff, &mut s.p.board_mute, "Couper les sons", "Coupe le son de tous les pads") { cmds.push(Cmd::Volumes); }
            if wide(ui, w, "Arrêter les sons", "stop", false, Some(Icon::Stop)).clicked() { cmds.push(Cmd::Stop); }
            let text = status(s);
            if !text.is_empty() { small(ui, &text); }
        });
    });

    let middle = Rect::from_min_max(pos2(pads.right() + GAP, body.top()), pos2(body.right() - right - GAP, body.bottom()));
    fx::group(ui, 2, |ui| {
        panel(ui, middle, Icon::Sliders, "Réglages du pad");
        column(ui, Rect::from_min_max(middle.min + vec2(0.0, HEAD), middle.max), "board-pad", |ui| {
            // Les réglages glissent quand on change de pad
            let shown = fx::ease(fx::since(ui.ctx(), Id::new("board-sel"), view.sel, 0.2));
            fx::slide(ui, shown, vec2(0.0, 14.0), |ui| editor(ui, s, view, cmds));
        });
    });
    let third = Rect::from_min_max(pos2(body.right() - right, body.top()), body.max);
    fx::group(ui, 3, |ui| {
        panel(ui, third, Icon::Mic, "Mon micro et Discord");
        column(ui, Rect::from_min_max(third.min + vec2(0.0, HEAD), third.max), "board-discord", |ui| discord(ui, s, view, cmds));
    });
}
