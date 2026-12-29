//! Pages Profils et Réglages. Les réglages sont rangés par catégorie, avec des lignes toutes pareilles :
//! le nom et son explication à gauche, la commande à droite.
use super::*;

const SECTIONS: [(&str, Icon, &str); 5] = [
    ("Démarrage", Icon::Power, "Quand G3 Control s'ouvre et se ferme."),
    ("Apparence", Icon::Palette, "Les couleurs et les animations."),
    ("Table G3", Icon::Sliders, "La connexion et les voyants de la table."),
    ("Mise à jour", Icon::Download, "La version installée sur ce PC."),
    ("Utilisation du PC", Icon::Window, "Ce que G3 Control consomme."),
];
const ROW: f32 = 58.0;

/// Une ligne de réglage. Rend la ligne entière et la place laissée à la commande.
fn row(ui: &mut Ui, control: f32, title: &str, detail: &str) -> (Rect, Rect) {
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
fn switch_row(ui: &mut Ui, value: &mut bool, title: &str, detail: &str, tip: &str) -> bool {
    let top = ui.cursor().min;
    let whole = Rect::from_min_size(top, vec2(ui.available_width(), ROW));
    let resp = ui.interact(whole, Id::new(("row", title)), Sense::click());
    let hover = fx::hover(ui.ctx(), resp.id.with("h"), resp.hovered());
    ui.painter().rect_filled(whole.shrink2(vec2(0.0, 2.0)), 10.0, lerp(th().card, th().btn, 0.6 * hover));
    let (_, place) = row(ui, 46.0, title, detail);
    let resp = resp.on_hover_text(tip);
    if resp.clicked() { *value = !*value; }
    switch_shape(ui, Rect::from_center_size(place.center(), vec2(44.0, 24.0)), resp.id, *value);
    resp.clicked()
}
/// Ligne avec un bouton à droite
fn button_row(ui: &mut Ui, title: &str, detail: &str, text: &str, id: &str, main: bool) -> bool {
    let (_, place) = row(ui, 170.0, title, detail);
    let resp = if main { primary(ui, place, Id::new(id), None, text) } else { button(ui, place, Id::new(id), th().btn, None, text, th().text) };
    resp.clicked()
}

fn startup(ui: &mut Ui, s: &mut Shared, view: &mut View) {
    if switch_row(ui, &mut view.auto, "Démarrer avec Windows", "Sans fenêtre, à l'ouverture de session", "Lance G3 Control à l'ouverture de session") { tray::set_autostart(view.auto); }
    switch_row(ui, &mut s.p.game_mode, "Mode jeu", "Un jeu en plein écran ferme la fenêtre", "La fenêtre de G3 se ferme quand un jeu passe en plein écran, et la mémoire est rendue à Windows");
    let narrow = ui.available_width() < 600.0;
    let (_, place) = row(ui, if narrow { 270.0 } else { 340.0 }, "La croix de la fenêtre", "Ce qu'elle fait quand tu cliques");
    let choices = if narrow { [("Garder ouvert", "Le programme continue près de l'horloge"), ("Quitter", "Le programme s'arrête")] }
        else { [("Près de l'horloge", "Le programme continue sans fenêtre"), ("Fermer complètement", "Le programme s'arrête")] };
    if let Some(v) = segmented(ui, place.expand2(vec2(2.0, 0.0)), "close", &choices, s.p.quit_on_close as usize) { s.p.quit_on_close = v == 1; }
}

fn appearance(ui: &mut Ui, s: &mut Shared, view: &mut View) {
    ui.add_space(6.0);
    ui.label(egui::RichText::new(format!("Thème : {}", theme::THEMES[(s.p.theme as usize).min(theme::THEMES.len() - 1)].name)).size(14.0));
    ui.add_space(8.0);
    let width = ui.available_width();
    let columns = ((width / 112.0) as usize).clamp(4, 8);
    let at = ui.cursor().min + vec2(3.0, 0.0);
    let used = swatches(ui, at, width - 8.0, columns, 56.0, s);
    let (r, _) = ui.allocate_exact_size(vec2(width, used), Sense::hover());
    ui.painter().hline(r.x_range(), r.bottom() + 6.0, Stroke::new(1.0_f32, th().line));
    ui.add_space(8.0);
    let detail = if view.still { "Déjà coupées : Windows les désactive" } else { "Aussi coupées si Windows les désactive" };
    switch_row(ui, &mut s.p.reduce_motion, "Réduire les animations", detail, "Supprime les glissements, fondus et pulsations");
    if button_row(ui, "Présentation du logiciel", "La visite montrée à la première ouverture", "Revoir", "welcome", false) { s.p.welcome = true; view.step = 0; }
}

fn hardware(ui: &mut Ui, s: &mut Shared, view: &mut View, cmds: &mut Vec<Cmd>) {
    let state = if s.connected { "La table est connectée" } else { "Branche la table en USB" };
    if button_row(ui, "Connexion à la table", state, "Redémarrer", "reconnect", false) { cmds.push(Cmd::Reconnect); }
    if switch_row(ui, &mut s.p.mute_light, "Voyant rouge des pistes coupées", "Allumé sur la table quand tu coupes", "Voyant rouge sur la table quand une piste est coupée") {
        cmds.push(if s.p.mute_light { Cmd::Device } else { Cmd::LedTest(None) });
    }
    match view.diag {
        None => if button_row(ui, "Diagnostic des voyants", "Teste les voyants Mute un par un, en 6 étapes", "Commencer", "diag", false) {
            (view.diag, view.seen) = (Some(0), [false; 4]);
            cmds.push(Cmd::Diag(0));
        },
        Some(step) => {
            ui.add_space(10.0);
            ui.colored_label(th().text, format!("Étape {} sur 6 : coche les voyants rouges allumés sur la table.", step + 1));
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                // Cases à cocher bien visibles sur la carte
                let w = &mut ui.visuals_mut().widgets;
                (w.inactive.bg_fill, w.inactive.bg_stroke) = (well(), Stroke::new(1.5_f32, th().dim));
                ui.spacing_mut().item_spacing.x = 20.0;
                for i in 0..4 { ui.checkbox(&mut view.seen[i], format!("Voyant {}", i + 1)); }
            });
            ui.add_space(10.0);
            let (r, _) = ui.allocate_exact_size(vec2(220.0, 36.0), Sense::hover());
            if primary(ui, r, Id::new("diag-next"), None, "Valider et continuer").on_hover_text("Enregistre la réponse dans le journal").clicked() {
                cmds.push(Cmd::DiagSeen(step, view.seen));
                view.seen = [false; 4];
                if step + 1 < engine::DIAG.len() {
                    view.diag = Some(step + 1);
                    cmds.push(Cmd::Diag(step + 1));
                } else {
                    view.diag = None;
                    cmds.extend([Cmd::Device, Cmd::LedTest(None)]);
                    s.msg = "Diagnostic terminé. Envoie journal_hid.txt".into();
                }
            }
        }
    }
    if s.msg.starts_with("Diagnostic") { ui.add_space(8.0); ui.colored_label(th().dim, s.msg.as_str()); }
}

fn updates(ui: &mut Ui, view: &mut View) {
    let version = concat!("Version ", env!("CARGO_PKG_VERSION"));
    if !update::enabled() {
        row(ui, 0.0, version, "");
    } else {
        let (text, action, ready) = update_state();
        if action.is_empty() { row(ui, 0.0, version, &text); }
        else if button_row(ui, version, &text, action, "update", ready) { if ready { update::install(); } else { update::look(); } }
    }
    if button_row(ui, "Historique des mises à jour", "Les nouveautés de chaque version", "Voir", "history", false) { view.news = Some(News::history()); ui.ctx().request_repaint(); }
}

fn usage(ui: &mut Ui, s: &Shared) {
    for (title, value) in [("Processeur", format!("{:.1} %", s.cpu)), ("Mémoire", format!("{:.1} Mo", s.ram))] {
        let (_, place) = row(ui, 120.0, title, "Mesuré toutes les 10 secondes");
        label(ui.painter(), place.right_center(), Align2::RIGHT_CENTER, &value, 20.0, th().text, place.width());
    }
    if button_row(ui, "Journal", "Le dossier des réglages et des journaux", "Ouvrir le dossier", "folder", false) { let _ = std::process::Command::new("explorer").arg(data_dir()).spawn(); }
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
                label(ui.painter(), pos2(r.left() + 40.0, r.center().y), Align2::LEFT_CENTER, name, 14.0, ink, r.width() - 46.0);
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
        ui.add(egui::Label::new(egui::RichText::new("Sans lien avec MAONO. Ferme MAONO Arena et les autres applis G3 avant d'utiliser G3 Control.").size(12.0).color(th().dim)).wrap(true));
    });

    let panel = Rect::from_min_max(pos2(menu.right() + 12.0, body.top()), body.max);
    {
        card(ui.painter(), panel);
        // Le contenu monte ou descend à chaque changement de catégorie
        fx::zone(1, chosen, panel.shrink(2.0), vec2(0.0, 36.0));
        {
            let inner = panel.shrink2(vec2(20.0, 16.0));
            label(ui.painter(), inner.min, Align2::LEFT_TOP, SECTIONS[chosen].0, 20.0, th().text, inner.width());
            note(ui, inner.min + vec2(0.0, 28.0), Align2::LEFT_TOP, SECTIONS[chosen].2, inner.width());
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
                        _ => usage(ui, s),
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
    label(ui.painter(), pos2(cx, r.top() + 40.0), Align2::CENTER_CENTER, "Tes réglages dans un seul fichier", 22.0, th().text, r.width() - 40.0);
    note(ui, pos2(cx, r.top() + 72.0), Align2::CENTER_CENTER, "Mets le fichier sur une clé USB, puis reprends-le sur l'autre PC.", r.width() - 40.0);
    let chips = ["Tes 4 pistes", "Tes lumières", "Tes sons", "Le volume du micro", "Le thème"];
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
    if primary(ui, export, Id::new("export"), Some(Icon::Upload), "Exporter").on_hover_text("Choisir où créer le fichier MonG3.g3profil").clicked() { view.dialog = Some(Dialog::Export); }
    let import = export.translate(vec2(width + 12.0, 0.0));
    if button(ui, import, Id::new("import"), th().btn, Some(Icon::Download), "Importer", th().text).on_hover_text("Choisir le fichier .g3profil").clicked() { view.dialog = Some(Dialog::Import); }
    note(ui, pos2(cx, r.top() + 250.0), Align2::CENTER_CENTER, "Fichier MonG3.g3profil", r.width() - 40.0);
    if !s.msg.is_empty() { label(ui.painter(), pos2(cx, r.top() + 284.0), Align2::CENTER_CENTER, &s.msg, 14.0, th().text, r.width() - 40.0); }
}
