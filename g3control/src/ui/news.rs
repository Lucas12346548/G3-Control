//! La fenêtre des nouveautés, au milieu de la fenêtre principale, et l'historique des versions.
//! Les notes ne sont en mémoire que pendant qu'elle est ouverte.
use super::*;
use crate::notes::{self, Kind, Release};

pub struct News {
    releases: Vec<Release>,
    /// Après une mise à jour : montrer les versions plus récentes que celle-ci. Vide : l'historique.
    since: Option<notes::Number>,
    /// Version choisie dans l'historique
    chosen: usize,
    opened: Option<f64>,
}
impl News {
    pub fn after_update(since: notes::Number) -> Self { Self { releases: notes::all(), since: Some(since), chosen: 0, opened: None } }
    pub fn history() -> Self { Self { releases: notes::all(), since: None, chosen: 0, opened: None } }
}

fn look(kind: Kind) -> (Icon, Color32) {
    match kind {
        Kind::New => (Icon::Sparkle, Color32::from_rgb(244, 180, 50)),
        Kind::Better => (Icon::Wrench, th().accent),
        Kind::Fix => (Icon::Bug, Color32::from_rgb(235, 86, 108)),
        Kind::Speed => (Icon::Bolt, Color32::from_rgb(38, 178, 104)),
        Kind::Look => (Icon::Palette, Color32::from_rgb(160, 112, 240)),
    }
}

fn line(ui: &mut Ui, text: &str, size: f32, color: Color32) {
    ui.add(egui::Label::new(egui::RichText::new(text).size(size).color(color)).wrap(true));
}

/// Les notes d'une version, catégorie par catégorie
fn details(ui: &mut Ui, release: &Release) {
    for kind in Kind::ALL {
        let Some((_, items)) = release.groups.iter().find(|g| g.0 == kind) else { continue };
        let (icon, color) = look(kind);
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::hover());
        let chip = Rect::from_min_size(r.min + vec2(0.0, 1.0), Vec2::splat(26.0));
        ui.painter().rect_filled(chip, 8.0, Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 40));
        draw_icon(ui.painter(), icon, chip.center(), 16.0, color);
        label(ui.painter(), pos2(chip.right() + 10.0, chip.center().y), Align2::LEFT_CENTER, kind.title(), 15.0, th().text, r.width() - 40.0);
        ui.add_space(4.0);
        for item in items {
            ui.horizontal_top(|ui| {
                ui.add_space(36.0);
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width() - 6.0);
                    ui.spacing_mut().item_spacing.y = 1.0;
                    if !item.title.is_empty() { line(ui, item.title, 14.0, th().text); }
                    // Seule à l'écran, l'explication commence par une majuscule
                    let mut letters = item.text.chars();
                    let text: String = letters.next().into_iter().flat_map(char::to_uppercase).chain(letters).collect();
                    line(ui, &text, 13.0, th().dim);
                });
            });
            ui.add_space(8.0);
        }
        ui.add_space(4.0);
    }
    for remark in &release.remarks { line(ui, remark, 12.5, th().dim); }
}

fn scroll(ui: &mut Ui, r: Rect, id: impl std::hash::Hash, content: impl FnOnce(&mut Ui)) {
    area(ui, r, "news-scroll", |ui| {
        ui.spacing_mut().scroll = egui::style::ScrollStyle::solid();
        egui::ScrollArea::vertical().id_source(id).auto_shrink([false, false]).show(ui, |ui| {
            ui.set_width(ui.available_width() - 4.0);
            content(ui);
        });
    });
}

pub(super) fn draw(ctx: &egui::Context, view: &mut View, motion: bool) {
    let Some(news) = view.news.as_mut() else { return };
    let now = ctx.input(|x| x.time);
    let opened = *news.opened.get_or_insert_with(|| {
        // Les notes sont à l'écran : elles sont notées comme lues
        if news.since.is_some() { notes::mark_seen(&data_dir()); }
        ctx.request_repaint();
        now
    });
    // La carte monte de quelques points en s'ouvrant, puis plus rien ne bouge
    let k = if motion { ((now - opened) / 0.18).clamp(0.0, 1.0) as f32 } else { 1.0 };
    if k < 1.0 { ctx.request_repaint(); }
    let mut close = ctx.input(|x| x.key_pressed(egui::Key::Escape));
    let mut history = false;
    let screen = ctx.screen_rect();
    egui::Area::new(Id::new("news")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
        // Toute la fenêtre est prise : rien derrière ne se clique
        ui.allocate_rect(screen, Sense::click_and_drag());
        ui.painter().rect_filled(screen, 0.0, Color32::from_black_alpha(if th().light { 110 } else { 160 }));
        let size = vec2((screen.width() - 40.0).min(600.0), (screen.height() - 40.0).min(500.0));
        let card = Rect::from_center_size(screen.center() + vec2(0.0, 18.0 * (1.0 - k) * (1.0 - k)), size);
        fx::glow(ui.painter(), card, 18.0, th().accent, 0.28, 20.0);
        ui.painter().rect(card, 18.0, th().side, Stroke::new(1.0_f32, th().line));
        let inner = card.shrink(22.0);

        let badge = Rect::from_min_size(inner.min, Vec2::splat(46.0));
        let [from, to] = th().gradient();
        gradient(ui.painter(), badge, 13.0, from, to);
        draw_icon(ui.painter(), if news.since.is_some() { Icon::Sparkle } else { Icon::Note }, badge.center(), 24.0, th().on_accent);
        let x = badge.right() + 14.0;
        let current = notes::installed();
        let (title, subtitle) = match news.since {
            Some(_) => ("Quoi de neuf", format!("G3 Control est passé à la version {}", news.releases.first().map_or("", |r| r.name))),
            None => ("Historique des mises à jour", format!("De la plus récente à la plus ancienne. Installée : {}.{}", current.0, current.1)),
        };
        label(ui.painter(), pos2(x, inner.top() + 1.0), Align2::LEFT_TOP, title, 22.0, th().text, inner.right() - x - 40.0);
        label(ui.painter(), pos2(x, inner.top() + 29.0), Align2::LEFT_TOP, &subtitle, 13.0, th().dim, inner.right() - x - 40.0);
        let cross = Rect::from_min_size(pos2(inner.right() - 30.0, inner.top()), Vec2::splat(30.0));
        if button(ui, cross, Id::new("news-x"), th().btn, Some(Icon::Close), "", th().text).on_hover_text("Fermer").clicked() { close = true; }

        let footer = inner.bottom() - 36.0;
        let body = Rect::from_min_max(pos2(inner.left(), inner.top() + 62.0), pos2(inner.right(), footer - 14.0));
        ui.painter().hline(inner.x_range(), body.top() - 8.0, Stroke::new(1.0_f32, th().line));
        ui.painter().hline(inner.x_range(), body.bottom() + 7.0, Stroke::new(1.0_f32, th().line));
        match news.since {
            Some(since) => {
                let fresh: Vec<&Release> = news.releases.iter().filter(|r| r.number > since && r.number <= current).collect();
                let several = fresh.len() > 1;
                scroll(ui, body, "new", |ui| for release in fresh {
                    if several { line(ui, &format!("Version {}", release.name), 17.0, th().accent); ui.add_space(6.0); }
                    details(ui, release);
                    ui.add_space(10.0);
                });
            }
            None => {
                let list = Rect::from_min_size(body.min, vec2(116.0, body.height()));
                let chosen = news.chosen.min(news.releases.len().saturating_sub(1));
                let mut picked = None;
                scroll(ui, list, "versions", |ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    for (i, release) in news.releases.iter().enumerate() {
                        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
                        let (fill, ink) = if i == chosen { (th().accent, th().on_accent) } else { (th().btn, th().text) };
                        if button(ui, r, Id::new(("version", i)), fill, None, &format!("Version {}", release.name), ink).clicked() { picked = Some(i); }
                    }
                });
                if let Some(release) = news.releases.get(chosen) {
                    let right = Rect::from_min_max(pos2(list.right() + 16.0, body.top()), body.max);
                    scroll(ui, right, release.number, |ui| details(ui, release));
                }
                if let Some(i) = picked { news.chosen = i; ui.ctx().request_repaint(); }
            }
        }

        let done = Rect::from_min_size(pos2(inner.right() - 150.0, footer), vec2(150.0, 36.0));
        let text = if news.since.is_some() { "J'ai compris" } else { "Fermer" };
        if primary(ui, done, Id::new("news-ok"), None, text).clicked() { close = true; }
        if news.since.is_some() {
            let older = Rect::from_min_size(pos2(inner.left(), footer), vec2(130.0, 36.0));
            if button(ui, older, Id::new("news-old"), th().btn, None, "Historique", th().text).on_hover_text("Les notes des anciennes versions").clicked() { history = true; }
        }
    });
    if history { view.news = Some(News::history()); ctx.request_repaint(); }
    if close { view.news = None; ctx.request_repaint(); }
}
