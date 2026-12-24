//! Page Soundboard : les 4 pads, les réglages du pad choisi, et le chemin vers Discord.
use super::*;

fn title(ui: &mut Ui, text: &str) { ui.label(egui::RichText::new(text).size(16.0).color(th().text)); }
fn small(ui: &mut Ui, text: &str) { ui.label(egui::RichText::new(text).size(12.5).color(th().dim)); }

/// Ligne : nom à gauche, interrupteur à droite. Toute la ligne se clique.
fn toggle(ui: &mut Ui, value: &mut bool, text: &str, tip: &str) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
    let resp = resp.on_hover_text(tip);
    if resp.clicked() { *value = !*value; }
    label(ui.painter(), pos2(r.left(), r.center().y), Align2::LEFT_CENTER, text, 14.0, th().text, r.width() - 50.0);
    switch_shape(ui, Rect::from_min_size(pos2(r.right() - 42.0, r.center().y - 11.0), vec2(42.0, 22.0)), resp.id, *value);
    resp.clicked()
}

/// Un bouton sur toute la largeur disponible
fn wide(ui: &mut Ui, width: f32, text: &str, id: &str, main: bool, icon: Option<Icon>) -> Response {
    let (r, _) = ui.allocate_exact_size(vec2(width, 36.0), Sense::hover());
    if main { primary(ui, r, Id::new(id), icon, text) } else { button(ui, r, Id::new(id), th().btn, icon, text, th().text) }
}

/// Choix d'un périphérique : son nom au-dessus de la liste
fn device(ui: &mut Ui, name: &str, value: &mut String, list: &[String], tip: &str) -> bool {
    let mut changed = false;
    small(ui, name);
    let width = ui.available_width() - 8.0;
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

/// Carte d'une colonne, avec son contenu qui défile si la fenêtre est petite
fn column(ui: &mut Ui, r: Rect, id: &str, content: impl FnOnce(&mut Ui)) {
    card(ui.painter(), r);
    area(ui, r.shrink2(vec2(14.0, 12.0)), id, |ui| {
        egui::ScrollArea::vertical().id_source(id).auto_shrink([false, false]).show(ui, |ui| {
            ui.set_width(ui.available_width() - 4.0);
            content(ui);
        });
    });
}

/// Les réglages du pad choisi
fn editor(ui: &mut Ui, s: &mut Shared, view: &mut View, cmds: &mut Vec<Cmd>) {
    let i = view.sel.min(3);
    let w = ui.available_width();
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
        let [a, b, c] = s.p.pads[i].color;
        ui.painter().circle_filled(r.center(), 9.0, Color32::from_rgb(a, b, c));
        title(ui, &format!("Pad {}", i + 1));
    });
    small(ui, "Nom");
    let name = egui::TextEdit::singleline(&mut s.p.pads[i].name).id(Id::new(("name", i))).desired_width(w - 18.0).margin(egui::Margin::symmetric(9.0, 7.0));
    ui.add(name).on_hover_text("Nom affiché sur le pad");
    small(ui, "Volume de ce son");
    if bar(ui, percent(&mut s.p.pads[i].volume, 1.0), w).changed() { cmds.push(Cmd::Volumes); }
    small(ui, "Touche du clavier");
    let keys = egui::ComboBox::from_id_source(("key", i)).width(w - 8.0).selected_text(key_name(s.p.keys[i])).show_ui(ui, |ui| {
        ui.selectable_value(&mut s.p.keys[i], 0, "Aucune");
        for k in 1..=12u8 { ui.selectable_value(&mut s.p.keys[i], k, format!("F{k}")); }
    });
    // Bulle d'aide seulement menu fermé, sinon elle cache "Aucune"
    if keys.inner.is_none() { keys.response.on_hover_text("Touche du clavier, quand la fenêtre est active"); }
    small(ui, "Couleur, à l'écran et sur la table");
    let (r, _) = ui.allocate_exact_size(vec2(w, 32.0), Sense::hover());
    let colors: Vec<(&str, u32)> = PAD_COLORS.iter().map(|&(n, c)| (n, (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32)).collect();
    let chosen = PAD_COLORS.iter().position(|c| c.1 == s.p.pads[i].color);
    if let Some(k) = dots(ui, r.shrink2(vec2(3.0, 0.0)), "padcolor", &colors, chosen, ((w - 40.0) / 8.0).min(26.0)) {
        s.p.pads[i].color = PAD_COLORS[k].1;
        cmds.push(Cmd::PadColors);
    }
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let half = (w - 8.0) / 2.0;
        if wide(ui, half, "Choisir un fichier", "import", true, None).on_hover_text("Choisir un fichier WAV, MP3, OGG ou FLAC").clicked() { view.dialog = Some(Dialog::Sound(i)); }
        if wide(ui, half, "Retirer le son", "remove", false, None).on_hover_text("Retirer le son de ce pad").clicked() { if s.playing[i] { cmds.push(Cmd::Play(i)); } s.p.pads[i].file = None; }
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
    title(ui, "Mon micro et Discord");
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
    ui.horizontal(|ui| {
        let width = if cable { w } else { (w - 8.0) * 0.4 };
        if wide(ui, width, "Actualiser", "refresh", false, Some(Icon::Refresh)).on_hover_text("Chercher à nouveau les sorties et les micros").clicked() {
            view.outputs = names(false); view.inputs = names(true); use_cable(&mut s.p, &view.outputs); re = true;
        }
        if !cable && wide(ui, w - width - 8.0, "Installer le câble", "cable", true, None).on_hover_text("Télécharge VB-CABLE sur le site officiel et lance son installation").clicked() { view.dialog = Some(Dialog::Cable); }
    });
    if !cable { small(ui, "Après l'installation, redémarre le PC. Si tu n'entends plus rien, remets ton casque dans les réglages de son de Windows."); }
    re |= toggle(ui, &mut s.p.mic_on, "Envoyer ma voix avec les sons", "Envoie ta voix avec les sons");
    // Jusqu'à dix fois la voix : au-delà de 100 % elle peut saturer
    small(ui, "Volume de ma voix (ce que Discord entend)");
    if bar(ui, percent(&mut s.p.mic_volume, 10.0), w).changed() { cmds.push(Cmd::Volumes); }
    // Niveau réellement envoyé : plein, la voix est au maximum
    let (r, resp) = ui.allocate_exact_size(vec2(w, 8.0), Sense::hover());
    ui.painter().rect_filled(r, 4.0, well());
    if s.voice > 0.0 { ui.painter().rect_filled(Rect::from_min_size(r.min, vec2(r.width() * s.voice.min(1.0), r.height())), 4.0, if s.voice > 0.9 { WARN } else { GREEN }); }
    resp.on_hover_text("Ce que Discord reçoit de ta voix en ce moment");
    re |= toggle(ui, &mut s.p.discord_auto, "Micro Discord automatique", "Met le câble en micro par défaut de Windows tant que G3 Control tourne");
    let (color, text) = discord_state(s, view);
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(10.0, 16.0), Sense::hover());
        ui.painter().circle_filled(r.center(), 4.5, color);
        ui.add(egui::Label::new(egui::RichText::new(text).size(12.5)).wrap(true));
    });
    ui.hyperlink_to(egui::RichText::new("VB-CABLE, de VB-Audio, donationware : vb-cable.com").size(12.0), "https://vb-cable.com").on_hover_text("Ouvre le site de VB-CABLE");
    if re { cmds.push(Cmd::Reopen); }
}

pub(super) fn page(ui: &mut Ui, body: Rect, s: &mut Shared, view: &mut View, cmds: &mut Vec<Cmd>, motion: bool) {
    let left = (body.width() * 0.26).clamp(226.0, 272.0);
    let right = (body.width() * 0.32).clamp(270.0, 336.0);

    // Les 4 pads, puis le volume et l'arrêt
    let cell = (left - 34.0) / 2.0;
    let tall = cell.min(((body.height() - 300.0) / 2.0).max(66.0));
    let pads = Rect::from_min_size(body.min, vec2(left, 2.0 * tall + 34.0));
    fx::group(ui, 0, |ui| card(ui.painter(), pads));
    for i in 0..4 {
        let at = pads.min + vec2(12.0, 12.0) + vec2((i % 2) as f32 * (cell + 10.0), (i / 2) as f32 * (tall + 10.0));
        fx::group(ui, i, |ui| mix::pad(ui, Rect::from_min_size(at, vec2(cell, tall)), i, s, view, cmds, motion));
    }
    fx::group(ui, 1, |ui| note(ui, pos2(pads.center().x, pads.bottom() + 16.0), Align2::CENTER_CENTER, if left >= 250.0 { "Un clic joue le son. Un second clic l'arrête." } else { "Un clic joue, un autre arrête." }, left));
    let under = Rect::from_min_max(pos2(body.left(), pads.bottom() + 32.0), pos2(pads.right(), body.bottom()));
    fx::group(ui, 1, |ui| column(ui, under, "board-volume", |ui| {
        let w = ui.available_width();
        small(ui, "Volume des sons");
        if bar(ui, percent(&mut s.p.board_volume, 1.5), w).changed() { cmds.push(Cmd::Volumes); }
        if toggle(ui, &mut s.p.monitor_on, "Entendre les sons", "Joue aussi les sons dans ton casque") { cmds.push(Cmd::Reopen); }
        if toggle(ui, &mut s.p.board_mute, "Couper les sons", "Coupe le son de tous les pads") { cmds.push(Cmd::Volumes); }
        if wide(ui, w, "Arrêter les sons", "stop", false, Some(Icon::Stop)).clicked() { cmds.push(Cmd::Stop); }
        let text = status(s);
        if !text.is_empty() { small(ui, &text); }
    }));

    let middle = Rect::from_min_max(pos2(pads.right() + 12.0, body.top()), pos2(body.right() - right - 12.0, body.bottom()));
    fx::group(ui, 2, |ui| column(ui, middle, "board-pad", |ui| {
        // Les réglages glissent quand on change de pad
        let shown = fx::ease(fx::since(ui.ctx(), Id::new("board-sel"), view.sel, 0.2));
        fx::slide(ui, shown, vec2(0.0, 14.0), |ui| editor(ui, s, view, cmds));
    }));
    let third = Rect::from_min_max(pos2(body.right() - right, body.top()), body.max);
    fx::group(ui, 3, |ui| column(ui, third, "board-discord", |ui| discord(ui, s, view, cmds)));
}
