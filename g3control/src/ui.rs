//! L'interface : en-tête, briques communes et changement de page. Chaque page a son fichier dans ui/.
use crate::update;
use crate::engine::{self, Cmd, Shared};
use crate::sound::*;
use crate::theme::{self, th};
use crate::{icons, tray};
use egui::epaint::{Mesh, PathShape, TextShape, Vertex, WHITE_UV};
use egui::{pos2, vec2, Align2, Color32, FontId, Id, Rect, Response, Sense, Shape, Stroke, TextureHandle, Ui, Vec2};
use std::{collections::HashMap, f32::consts::{PI, TAU}};

mod board;
mod fx;
pub use fx::take_backdrop;
mod lights;
pub mod menu;
mod mix;
mod news;
pub use news::News;
mod settings;
pub mod table;
mod welcome;

/// Ce que le menu près de l'horloge demande à la boucle principale
pub enum Action { Open(usize), Hide, Quit }

const RED: Color32 = Color32::from_rgb(214, 48, 74);
const WARN: Color32 = Color32::from_rgb(255, 160, 92);
const GREEN: Color32 = Color32::from_rgb(61, 220, 132);
const PALETTE: [(&str, u32); 8] = [("Orange", 0xFFA959), ("Jaune", 0xFFDD00), ("Vert", 0x00F87C), ("Bleu", 0x0077FF),
    ("Violet", 0x7B5EFF), ("Rose", 0xFF2EE7), ("Rouge", 0xFF3062), ("Cyan", 0x01FFF7)];
const FKEYS: [egui::Key; 12] = [egui::Key::F1, egui::Key::F2, egui::Key::F3, egui::Key::F4, egui::Key::F5, egui::Key::F6,
    egui::Key::F7, egui::Key::F8, egui::Key::F9, egui::Key::F10, egui::Key::F11, egui::Key::F12];
const PAGES: [(&str, Icon); 5] = [("Mixage", Icon::Sliders), ("Soundboard", Icon::Grid), ("RGB", Icon::Palette), ("Profils", Icon::Folder), ("Réglages", Icon::Gear)];
/// Durée des glissements et des fondus, en secondes
const GLIDE: f64 = 0.12;

/// Boîtes de dialogue ouvertes après le dessin, pour ne pas bloquer la table pendant le choix
pub enum Dialog { Sound(usize), Export, Import, Cable }

/// Ce qui reste en mémoire quand la fenêtre est fermée (quelques octets)
#[derive(Default)]
pub struct View {
    pub page: usize,
    pub auto: bool,
    diag: Option<usize>,
    seen: [bool; 4],
    pub outputs: Vec<String>,
    pub inputs: Vec<String>,
    pub dialog: Option<Dialog>,
    /// Étape de la présentation de bienvenue
    step: usize,
    /// Menu près de l'horloge : fenêtre principale ouverte
    pub window: bool,
    pub action: Option<Action>,
    /// Pad dont on règle le son dans la page Soundboard
    sel: usize,
    /// Page RGB : onglet, zone choisie, vue du dessus, et boutons Mute retournés dans l'aperçu
    pub tab: usize,
    focus: usize,
    top: bool,
    flip: [bool; 4],
    /// Catégorie de la page Réglages
    pub section: usize,
    /// Windows a coupé les animations
    pub still: bool,
    /// Fenêtre des nouveautés ou historique, quand elle est ouverte
    pub news: Option<News>,
    /// Passage d'une page à l'autre à montrer : zone et chemin, en points
    pub slide: Option<(Rect, Vec2, bool)>,
}

#[derive(Clone, Copy, Default)]
struct Glide { from: f32, to: f32, start: f64 }

/// Textures et états d'animation, détruits avec la fenêtre
pub struct Assets {
    logo: TextureHandle,
    icons: HashMap<String, Option<TextureHandle>>,
    glide: [Glide; 4],
    meter: [f32; 4],
    meter_time: f64,
    page: usize,
    /// Début du fondu de la page ; vide à l'ouverture de la fenêtre
    picker: Option<usize>,
    theme: Option<u8>,
    table: Option<table::Table>,
    flash: f64,
    /// Passage d'un thème à l'autre en cours
    fading: bool,
    zones: fx::Zones,
}

impl Assets {
    pub fn new(ctx: &egui::Context, logo: &[u8], page: usize) -> Self {
        let logo = ctx.load_texture("logo", egui::ColorImage::from_rgba_unmultiplied([128, 128], logo), egui::TextureOptions::LINEAR);
        Self { logo, icons: HashMap::new(), glide: [Glide { from: -1.0, to: -1.0, start: 0.0 }; 4], meter: [0.0; 4], meter_time: 0.0, page, picker: None, theme: None, table: None, flash: -1.0, fading: false, zones: [None; 2] }
    }
    fn icon(&mut self, ctx: &egui::Context, path: &str) -> Option<TextureHandle> {
        self.icons.entry(path.to_string()).or_insert_with(|| {
            let side = if ctx.pixels_per_point() > 1.1 { 64 } else { 40 };
            icons::exe_icon(path, side).map(|(n, px)| ctx.load_texture("app", egui::ColorImage::from_rgba_unmultiplied([n, n], &px), egui::TextureOptions::LINEAR))
        }).clone()
    }
    fn draw_logo(&self, p: &egui::Painter, r: Rect) {
        p.image(self.logo.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    }
}

/// La disposition est dessinée pour 1040 × 640 et tient entière jusqu'à 920 × 600 : dans une fenêtre
/// plus petite tout rétrécit, dans une plus grande tout grandit. Tailles en points de Windows.
pub fn zoom(width: f32, height: f32) -> f32 {
    let small = (width / 920.0).min(height / 600.0);
    let large = (width / 1040.0).min(height / 640.0);
    let zoom = if small < 1.0 { small } else if large > 1.0 { 1.0 + (large - 1.0) * 0.75 } else { 1.0 };
    // Par paliers : les lettres ne sont pas redessinées à chaque pixel quand on étire la fenêtre
    (zoom.clamp(0.5, 3.0) * 40.0 + 0.001).floor() / 40.0
}

/// Côté de la réserve où egui range les lettres déjà dessinées. Sur un très grand écran les lettres
/// sont grandes : trop petite, la réserve serait refaite à chaque image.
pub fn atlas(pixels_per_point: f32) -> usize { if pixels_per_point > 7.0 { 4096 } else if pixels_per_point > 3.5 { 2048 } else { 1024 } }

/// Sur un écran très large ou très haut, la page garde des proportions agréables et reste au milieu
pub fn framed(body: Rect) -> Rect {
    let size = vec2(body.width().min((body.height() * 2.2).max(1040.0)), body.height().min(body.width().max(660.0)));
    Rect::from_min_size(body.min + ((body.size() - size) / 2.0).floor(), size)
}

/// Lettre réduite quand le texte ne tient pas, plutôt que de le couper. Taille entière :
/// chaque taille différente garde une police de plus en mémoire.
fn fitted(ui: &Ui, text: &str, size: f32, room: f32) -> f32 {
    let wide = text_width(ui, text, size);
    if wide <= room { size } else { (size * room / wide).floor().max(10.0) }
}

/// Une seule police : celle qui est vraiment affichée
pub fn setup(ctx: &egui::Context) {
    // Le zoom suit la taille de la fenêtre : Ctrl + et Ctrl - ne le changent pas
    ctx.options_mut(|o| o.zoom_with_keyboard = false);
    let mut fonts = egui::FontDefinitions::empty();
    fonts.font_data.insert("ubuntu".into(), egui::FontData::from_static(include_bytes!("../assets/Ubuntu-Light.ttf")));
    for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] { fonts.families.insert(family, vec!["ubuntu".into()]); }
    ctx.set_fonts(fonts);
    apply(ctx);
}
/// Les couleurs du thème pour les éléments dessinés par egui (listes, champs, fenêtres)
pub fn apply(ctx: &egui::Context) {
    let mut v = if th().light { egui::Visuals::light() } else { egui::Visuals::dark() };
    v.panel_fill = th().bg;
    v.window_fill = th().card;
    v.window_stroke = Stroke::new(1.0_f32, th().line);
    v.override_text_color = Some(th().text);
    v.selection.bg_fill = th().accent_bg;
    v.selection.stroke = Stroke::new(1.0_f32, th().accent);
    v.hyperlink_color = th().accent;
    v.extreme_bg_color = th().bg;
    v.window_shadow = egui::epaint::Shadow::NONE;
    v.popup_shadow = egui::epaint::Shadow::NONE;
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] { w.rounding = 8.0.into(); }
    v.widgets.inactive.weak_bg_fill = th().btn;
    v.widgets.inactive.bg_fill = th().btn;
    ctx.set_visuals(v);
}

fn lerp(a: Color32, b: Color32, t: f32) -> Color32 {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t.clamp(0.0, 1.0)).round() as u8;
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}

#[derive(Clone, Copy, PartialEq)]
pub enum Icon { Link, Grid, Palette, Folder, Gear, Mic, MicOff, Plus, Stop, Speaker, Bell, Headphones, Bulb, Power, Refresh, Download, Upload, Window, Game, Sliders, Ring, Keys, Dots, Trash, Note, Sparkle, Wrench, Bug, Bolt, Close }

fn draw_icon(p: &egui::Painter, icon: Icon, c: egui::Pos2, s: f32, color: Color32) {
    let at = |x: f32, y: f32| pos2(c.x + x * s, c.y + y * s);
    let w = Stroke::new((s / 11.0).max(1.4), color);
    let rect = |a: f32, b: f32, x: f32, y: f32| Rect::from_min_max(at(a, b), at(x, y));
    let arc = |cx: f32, cy: f32, r: f32, from: f32, to: f32| {
        let pts: Vec<_> = (0..=10).map(|i| { let a = from + (to - from) * i as f32 / 10.0; at(cx + r * a.cos(), cy + r * a.sin()) }).collect();
        p.add(Shape::line(pts, w));
    };
    match icon {
        Icon::Grid => for (x, y) in [(-0.4, -0.4), (0.08, -0.4), (-0.4, 0.08), (0.08, 0.08)] { p.rect_stroke(rect(x, y, x + 0.32, y + 0.32), 1.5, w); },
        Icon::Palette => {
            p.circle_stroke(c, 0.43 * s, w);
            for (x, y) in [(-0.2, -0.08), (0.02, -0.24), (0.22, -0.06)] { p.circle_filled(at(x, y), 0.07 * s, color); }
        }
        Icon::Folder => { p.add(Shape::closed_line(vec![at(-0.44, -0.3), at(-0.12, -0.3), at(0.0, -0.17), at(0.44, -0.17), at(0.44, 0.32), at(-0.44, 0.32)], w)); }
        Icon::Gear => {
            p.circle_stroke(c, 0.27 * s, w);
            p.circle_stroke(c, 0.09 * s, w);
            for i in 0..8 { let a = i as f32 * TAU / 8.0; p.line_segment([at(0.3 * a.cos(), 0.3 * a.sin()), at(0.45 * a.cos(), 0.45 * a.sin())], w); }
        }
        Icon::Mic | Icon::MicOff => {
            p.rect_stroke(rect(-0.16, -0.46, 0.16, 0.1), 0.16 * s, w);
            arc(0.0, -0.04, 0.31, 0.0, PI);
            p.line_segment([at(0.0, 0.27), at(0.0, 0.44)], w);
            if icon == Icon::MicOff { p.line_segment([at(-0.42, -0.42), at(0.42, 0.42)], Stroke::new(w.width * 1.3, color)); }
        }
        // Deux maillons en biais
        Icon::Link => for side in [-1.0_f32, 1.0] {
            let tilt = -PI / 4.0;
            let pts: Vec<_> = (0..16).map(|k| {
                // moitié avant puis moitié arrière d'un maillon allongé
                let (end, a) = if k < 8 { (0.11, -PI / 2.0 + PI * k as f32 / 7.0) } else { (-0.11, PI / 2.0 + PI * (k - 8) as f32 / 7.0) };
                let (x, y) = (end + 0.17 * a.cos(), 0.17 * a.sin());
                let shift = 0.17 * side;
                at((x + shift) * tilt.cos() - y * tilt.sin(), (x + shift) * tilt.sin() + y * tilt.cos())
            }).collect();
            p.add(Shape::closed_line(pts, w));
        },
        Icon::Plus => { p.line_segment([at(-0.35, 0.0), at(0.35, 0.0)], w); p.line_segment([at(0.0, -0.35), at(0.0, 0.35)], w); }
        Icon::Stop => { p.rect_filled(rect(-0.28, -0.28, 0.28, 0.28), 2.0, color); }
        Icon::Speaker => {
            p.add(Shape::closed_line(vec![at(-0.42, -0.14), at(-0.2, -0.14), at(0.04, -0.36), at(0.04, 0.36), at(-0.2, 0.14), at(-0.42, 0.14)], w));
            arc(0.06, 0.0, 0.18, -PI / 3.0, PI / 3.0);
            arc(0.06, 0.0, 0.34, -PI / 3.0, PI / 3.0);
        }
        Icon::Bell => {
            arc(0.0, -0.1, 0.26, PI, TAU);
            p.add(Shape::line(vec![at(-0.26, -0.1), at(-0.26, 0.18), at(-0.38, 0.28), at(0.38, 0.28), at(0.26, 0.18), at(0.26, -0.1)], w));
            p.circle_filled(at(0.0, 0.41), 0.07 * s, color);
        }
        Icon::Bulb => {
            arc(0.0, -0.1, 0.27, PI * 0.75, PI * 2.25);
            p.line_segment([at(-0.19, 0.09), at(-0.11, 0.24)], w); p.line_segment([at(0.19, 0.09), at(0.11, 0.24)], w);
            p.line_segment([at(-0.13, 0.28), at(0.13, 0.28)], w); p.line_segment([at(-0.09, 0.42), at(0.09, 0.42)], w);
        }
        Icon::Power => {
            arc(0.0, 0.04, 0.36, -PI * 0.3, PI * 1.3);
            p.line_segment([at(0.0, -0.46), at(0.0, -0.04)], w);
        }
        Icon::Refresh => {
            arc(0.0, 0.0, 0.34, PI * 0.15, PI * 1.75);
            p.add(Shape::line(vec![at(0.38, -0.42), at(0.3, -0.16), at(0.04, -0.24)], w));
        }
        Icon::Download => {
            p.line_segment([at(0.0, -0.42), at(0.0, 0.14)], w);
            p.add(Shape::line(vec![at(-0.22, -0.08), at(0.0, 0.16), at(0.22, -0.08)], w));
            p.add(Shape::line(vec![at(-0.4, 0.2), at(-0.4, 0.4), at(0.4, 0.4), at(0.4, 0.2)], w));
        }
        Icon::Upload => {
            p.line_segment([at(0.0, -0.4), at(0.0, 0.16)], w);
            p.add(Shape::line(vec![at(-0.22, -0.18), at(0.0, -0.42), at(0.22, -0.18)], w));
            p.add(Shape::line(vec![at(-0.4, 0.2), at(-0.4, 0.4), at(0.4, 0.4), at(0.4, 0.2)], w));
        }
        Icon::Sliders => for (x, y) in [(-0.3, 0.14), (0.0, -0.16), (0.3, 0.18)] {
            p.line_segment([at(x, -0.42), at(x, 0.42)], w);
            p.line_segment([at(x - 0.12, y), at(x + 0.12, y)], Stroke::new(w.width * 2.0, color));
        }
        Icon::Trash => {
            p.line_segment([at(-0.4, -0.26), at(0.4, -0.26)], w);
            p.add(Shape::line(vec![at(-0.16, -0.26), at(-0.12, -0.44), at(0.12, -0.44), at(0.16, -0.26)], w));
            p.add(Shape::line(vec![at(-0.3, -0.26), at(-0.24, 0.42), at(0.24, 0.42), at(0.3, -0.26)], w));
        }
        Icon::Note => {
            p.circle_filled(at(-0.2, 0.28), 0.14 * s, color); p.circle_filled(at(0.3, 0.18), 0.14 * s, color);
            p.line_segment([at(-0.08, 0.28), at(-0.08, -0.32)], w); p.line_segment([at(0.42, 0.18), at(0.42, -0.42)], w);
            p.line_segment([at(-0.08, -0.32), at(0.42, -0.42)], Stroke::new(w.width * 2.0, color));
        }
        Icon::Close => { p.line_segment([at(-0.3, -0.3), at(0.3, 0.3)], w); p.line_segment([at(-0.3, 0.3), at(0.3, -0.3)], w); }
        // Une grande étoile à quatre branches et une petite
        Icon::Sparkle => for (x, y, r) in [(-0.08, 0.06, 0.4_f32), (0.3, -0.3, 0.17)] {
            let points: Vec<_> = (0..8).map(|k| { let a = k as f32 * TAU / 8.0; let d = if k % 2 == 0 { r } else { r * 0.3 }; at(x + d * a.cos(), y + d * a.sin()) }).collect();
            p.add(Shape::closed_line(points, w));
        },
        Icon::Wrench => {
            arc(-0.18, -0.18, 0.22, PI * 0.45, PI * 2.05);
            p.line_segment([at(-0.04, -0.04), at(0.34, 0.34)], Stroke::new(w.width * 2.2, color));
        }
        Icon::Bug => {
            p.rect_stroke(rect(-0.2, -0.2, 0.2, 0.42), 0.2 * s, w);
            arc(0.0, -0.22, 0.16, PI, TAU);
            for y in [-0.06, 0.12, 0.3] { p.line_segment([at(-0.44, y), at(-0.2, y)], w); p.line_segment([at(0.2, y), at(0.44, y)], w); }
        }
        Icon::Bolt => { p.add(Shape::closed_line(vec![at(0.08, -0.46), at(-0.3, 0.08), at(-0.02, 0.08), at(-0.1, 0.46), at(0.3, -0.1), at(0.02, -0.1)], w)); }
        Icon::Ring => { p.rect_stroke(rect(-0.44, -0.3, 0.44, 0.3), 0.22 * s, w); }
        Icon::Keys => { p.rect_stroke(rect(-0.44, -0.28, -0.06, 0.28), 1.5, w); p.rect_stroke(rect(0.06, -0.28, 0.44, 0.28), 1.5, w); }
        Icon::Dots => for x in [-0.32, 0.0, 0.32] { p.circle_filled(at(x, 0.0), 0.11 * s, color); }
        Icon::Window => {
            p.rect_stroke(rect(-0.44, -0.34, 0.44, 0.34), 2.0, w);
            p.line_segment([at(-0.44, -0.14), at(0.44, -0.14)], w);
        }
        Icon::Game => {
            p.rect_stroke(rect(-0.46, -0.22, 0.46, 0.28), 0.2 * s, w);
            p.line_segment([at(-0.3, 0.02), at(-0.1, 0.02)], w); p.line_segment([at(-0.2, -0.08), at(-0.2, 0.12)], w);
            p.circle_filled(at(0.16, 0.08), 0.06 * s, color); p.circle_filled(at(0.3, -0.04), 0.06 * s, color);
        }
        Icon::Headphones => {
            arc(0.0, 0.02, 0.38, PI, TAU);
            p.rect_filled(rect(-0.45, 0.0, -0.24, 0.36), 2.0, color);
            p.rect_filled(rect(0.24, 0.0, 0.45, 0.36), 2.0, color);
        }
    }
}

// ---------------------------------------------------------------- texte et boutons

/// Texte sur une ligne, coupé par « … » s'il est trop large
fn label(p: &egui::Painter, pos: egui::Pos2, anchor: Align2, text: &str, size: f32, color: Color32, max_width: f32) {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_string(), FontId::proportional(size), color);
    job.wrap = egui::text::TextWrapping { max_width, max_rows: 1, break_anywhere: true, ..Default::default() };
    let galley = p.layout_job(job);
    let rect = anchor.anchor_rect(Rect::from_min_size(pos, galley.size()));
    p.add(TextShape::new(rect.min, galley, color));
}
/// Texte centré sur deux lignes au plus
fn label_two_lines(p: &egui::Painter, center: egui::Pos2, text: &str, size: f32, color: Color32, max_width: f32) {
    // Un mot trop large pour la case : on réduit la lettre plutôt que de le couper
    let longest = text.split_whitespace().map(|w| p.layout_no_wrap(w.to_string(), FontId::proportional(size), color).size().x).fold(0.0, f32::max);
    // Taille entière : chaque taille différente garde une police de plus en mémoire
    let fitted = if longest > max_width { (size * max_width / longest * 0.94).floor().max(10.0) } else { size };
    // Encore trop large : une seule ligne coupée par « … », sinon le mot passait sur trois lignes
    if longest * fitted / size > max_width { return label(p, center, Align2::CENTER_CENTER, text, fitted, color, max_width); }
    let size = fitted;
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_string(), FontId::proportional(size), color);
    job.halign = egui::Align::Center;
    job.wrap = egui::text::TextWrapping { max_width, max_rows: 2, ..Default::default() };
    let galley = p.layout_job(job);
    // Avec un alignement centré, l'origine du texte est au milieu
    let at = pos2(center.x, center.y - galley.size().y / 2.0);
    p.add(TextShape::new(at, galley, color));
}
/// Nom du son : celui choisi, sinon le nom du fichier
fn pad_title(pad: &Pad, i: usize) -> String {
    if pad.name.is_empty() || pad.name == format!("Pad {}", i + 1) {
        if let Some(stem) = pad.file.as_ref().and_then(|f| f.file_stem()) { return stem.to_string_lossy().into_owned(); }
    }
    pad.name.clone()
}
fn text_width(ui: &Ui, text: &str, size: f32) -> f32 { ui.painter().layout_no_wrap(text.to_string(), FontId::proportional(size), th().text).size().x }

/// Bouton dont la couleur change en douceur au survol et au clic
fn button(ui: &mut Ui, rect: Rect, id: Id, fill: Color32, icon: Option<Icon>, text: &str, color: Color32) -> Response {
    let resp = ui.interact(rect, id, Sense::click());
    let (rect, shade, color) = pressable(ui, &resp, rect, id, fill, color);
    ui.painter().rect_filled(rect, 10.0, shade);
    content(ui, rect, icon, text, 13.5, color);
    resp
}
/// Survol et clic d'une surface : sa place (un peu plus petite quand on appuie) et sa couleur
fn pressable(ui: &Ui, resp: &Response, rect: Rect, id: Id, fill: Color32, color: Color32) -> (Rect, Color32, Color32) {
    let hover = fx::hover(ui.ctx(), id.with("h"), resp.hovered());
    // L'appui répond tout de suite
    let down = resp.is_pointer_button_down_on() as u8 as f32;
    let base = fill;
    let shade = lerp(lerp(base, Color32::WHITE, if th().light { 0.0 } else { 0.1 * hover }), Color32::BLACK, if th().light { 0.05 * hover + 0.1 * down } else { 0.14 * down });
    // Au survol, l'élément s'entoure d'un halo
    // Rien ne bouge au survol : un texte qui se déplace de moins d'un pixel tremble
    let rect = rect.shrink2(vec2(2.0, 1.5) * down);
    // Au clic, un anneau part du bouton
    if let Some(t) = fx::pulse(ui.ctx(), id, resp.clicked(), 0.28) { fx::ring(ui.painter(), rect, 11.0, th().accent, t, 6.0); }
    fx::glow(ui.painter(), rect, 11.0, th().accent, 0.2 * hover, 7.0);
    (rect, shade, color)
}
/// Icône et texte centrés dans un bouton
fn content(ui: &Ui, rect: Rect, icon: Option<Icon>, text: &str, size: f32, color: Color32) {
    let icon_size = 18.0_f32.min(rect.height() * 0.6);
    let room = rect.width() - 10.0;
    match (icon, text.is_empty()) {
        (Some(i), true) => draw_icon(ui.painter(), i, rect.center(), icon_size, color),
        (Some(i), false) => {
            let size = fitted(ui, text, size, room - icon_size - 6.0);
            let w = text_width(ui, text, size).min(room - icon_size - 6.0);
            let x = rect.center().x - (icon_size + 6.0 + w) / 2.0;
            draw_icon(ui.painter(), i, pos2(x + icon_size / 2.0, rect.center().y), icon_size, color);
            label(ui.painter(), pos2(x + icon_size + 6.0, rect.center().y), Align2::LEFT_CENTER, text, size, color, room - icon_size - 6.0);
        }
        (None, _) => label(ui.painter(), rect.center(), Align2::CENTER_CENTER, text, fitted(ui, text, size, room), color, room),
    }
}
/// Contour d'un rectangle arrondi, point par point
fn outline(r: Rect, radius: f32) -> Vec<egui::Pos2> {
    let radius = radius.min(r.height() / 2.0).min(r.width() / 2.0);
    if radius <= 0.0 { return vec![r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()]; }
    let corners = [(pos2(r.right() - radius, r.top() + radius), -PI / 2.0), (pos2(r.right() - radius, r.bottom() - radius), 0.0),
                   (pos2(r.left() + radius, r.bottom() - radius), PI / 2.0), (pos2(r.left() + radius, r.top() + radius), PI)];
    corners.iter().flat_map(|&(c, from)| (0..=6).map(move |k| { let a = from + k as f32 / 6.0 * PI / 2.0; c + radius * vec2(a.cos(), a.sin()) })).collect()
}
/// Rectangle aux couleurs du logo : sombre en bas à gauche, vif en haut à droite
fn gradient(p: &egui::Painter, r: Rect, radius: f32, dark: Color32, light: Color32) {
    let color = |q: egui::Pos2| lerp(dark, light, ((q.x - r.left()) / r.width() + (r.bottom() - q.y) / r.height()) / 2.0);
    let points = outline(r, radius);
    let mut mesh = Mesh::default();
    mesh.vertices.push(Vertex { pos: r.center(), uv: WHITE_UV, color: color(r.center()) });
    mesh.vertices.extend(points.iter().map(|&q| Vertex { pos: q, uv: WHITE_UV, color: color(q) }));
    let n = points.len() as u32;
    for i in 0..n { mesh.indices.extend([0, 1 + i, 1 + (i + 1) % n]); }
    p.add(Shape::mesh(mesh));
    // le trait lisse les bords du dégradé
    if radius > 0.0 { p.add(Shape::closed_line(points, Stroke::new(1.0_f32, color(r.center())))); }
}
/// Bouton principal : dégradé du logo sur le thème G3, couleur d'accent sinon
fn primary(ui: &mut Ui, rect: Rect, id: Id, icon: Option<Icon>, text: &str) -> Response {
    let resp = ui.interact(rect, id, Sense::click());
    let (rect, shade, color) = pressable(ui, &resp, rect, id, th().accent, th().on_accent);
    // Le dégradé du thème, éclairci au survol et assombri au clic comme la couleur d'accent
    let lift = shade.g() as f32 - th().accent.g() as f32;
    let shift = |c: Color32| if lift > 0.0 { lerp(c, Color32::WHITE, lift / 255.0) } else { lerp(c, Color32::BLACK, -lift / 160.0) };
    let [from, to] = th().gradient();
    gradient(ui.painter(), rect, 10.0, shift(from), shift(to));
    content(ui, rect, icon, text, 14.0, color);
    resp
}
/// Carte : un reflet de la couleur du thème descend depuis le haut
fn card(p: &egui::Painter, r: Rect) {
    let top = lerp(th().card, th().accent, if th().light { 0.04 } else { 0.09 });
    let points = outline(r, 16.0);
    let color = |q: egui::Pos2| lerp(top, th().card, (q.y - r.top()) / r.height().min(220.0));
    let mut mesh = Mesh::default();
    mesh.vertices.push(Vertex { pos: r.center(), uv: WHITE_UV, color: color(r.center()) });
    mesh.vertices.extend(points.iter().map(|&q| Vertex { pos: q, uv: WHITE_UV, color: color(q) }));
    let n = points.len() as u32;
    for i in 0..n { mesh.indices.extend([0, 1 + i, 1 + (i + 1) % n]); }
    p.add(Shape::mesh(mesh));
    p.add(Shape::closed_line(points, Stroke::new(1.0_f32, th().line)));
}
/// Creux dans une carte : pistes, touches éteintes
fn well() -> Color32 { lerp(th().card, th().bg, 0.55) }
/// Ronds de couleur sur une ligne. Retourne le rang cliqué.
fn dots(ui: &mut Ui, r: Rect, id: &str, colors: &[(&str, u32)], selected: Option<usize>, size: f32) -> Option<usize> {
    let step = if colors.len() > 1 { (r.width() - size) / (colors.len() - 1) as f32 } else { 0.0 };
    let mut picked = None;
    for (i, &(name, hex)) in colors.iter().enumerate() {
        let c = pos2(r.left() + size / 2.0 + i as f32 * step, r.center().y);
        let resp = ui.interact(Rect::from_center_size(c, Vec2::splat(size + 4.0)), Id::new((id, i)), Sense::click());
        let hover = fx::hover(ui.ctx(), resp.id.with("h"), resp.hovered());
        ui.painter().circle_filled(c, size / 2.0 - 1.0 + 1.5 * hover, rgb(hex));
        if selected == Some(i) {
            fx::glow(ui.painter(), Rect::from_center_size(c, Vec2::splat(size)), size / 2.0, rgb(hex), 0.55, 7.0);
            ui.painter().circle_stroke(c, size / 2.0 + 2.5, Stroke::new(2.0_f32, th().text));
        }
        if resp.on_hover_text(name).clicked() { picked = Some(i); }
    }
    picked
}
fn rgb(hex: u32) -> Color32 { Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8) }
/// Petite image d'une fenêtre aux couleurs d'un thème
fn preview(p: &egui::Painter, r: Rect, theme: &theme::Theme) {
    p.rect_filled(r, 8.0, theme.bg);
    let top = Rect::from_min_size(r.min + vec2(4.0, 4.0), vec2(r.width() - 8.0, r.height() * 0.26));
    gradient(p, top, 4.0, theme.head[0], theme.head[1]);
    p.rect_filled(Rect::from_center_size(top.center(), vec2(top.width() * 0.34, top.height() * 0.42)), 3.0, Color32::WHITE);
    let body = Rect::from_min_max(pos2(top.left(), top.bottom() + 3.0), r.max - vec2(4.0, 4.0));
    p.rect_filled(body, 4.0, theme.card);
    let bar = Rect::from_min_size(body.min + vec2(6.0, body.height() * 0.2), vec2(body.width() * 0.56, body.height() * 0.22));
    gradient(p, bar, bar.height() / 2.0, theme.accent, theme.accent2);
    p.rect_filled(Rect::from_min_size(pos2(bar.left(), bar.bottom() + body.height() * 0.16), vec2(body.width() - 12.0, body.height() * 0.17)), 2.0, theme.line);
}
/// Tous les thèmes en tuiles. Retourne la hauteur prise.
fn swatches(ui: &mut Ui, at: egui::Pos2, width: f32, columns: usize, picture: f32, s: &mut Shared) -> f32 {
    let gap = 10.0;
    let w = (width - (columns - 1) as f32 * gap) / columns as f32;
    let step = picture + 26.0;
    for (i, theme) in theme::THEMES.iter().enumerate() {
        let tile = Rect::from_min_size(at + vec2((i % columns) as f32 * (w + gap), (i / columns) as f32 * step), vec2(w, picture));
        let id = Id::new(("theme", i));
        let resp = ui.interact(tile.expand2(vec2(2.0, 2.0)).with_max_y(tile.bottom() + 20.0), id, Sense::click());
        let hover = fx::hover(ui.ctx(), id.with("h"), resp.hovered());
        let on = s.p.theme as usize == i;
        let lit = fx::switch(ui.ctx(), id.with("on"), on);
        fx::glow(ui.painter(), tile, 9.0, theme.accent, 0.55 * hover.max(lit), 9.0);
        preview(ui.painter(), tile, theme);
        ui.painter().add(Shape::closed_line(outline(tile.expand(1.5), 9.0), Stroke::new(1.0 + 1.5 * lit, lerp(th().line, th().text, lit.max(0.6 * hover)))));
        label(ui.painter(), pos2(tile.center().x, at.y + (i / columns) as f32 * step + picture + 11.0), Align2::CENTER_CENTER, theme.name, 12.5, lerp(th().dim, th().text, lit.max(hover)), w + 6.0);
        if resp.on_hover_text(format!("Thème {}", theme.name)).clicked() { s.p.theme = i as u8; }
    }
    theme::THEMES.len().div_ceil(columns) as f32 * step
}
/// Curseur rempli jusqu'à sa valeur ; la valeur à droite peut aussi se taper
fn bar(ui: &mut Ui, slider: egui::Slider<'_>, width: f32) -> Response {
    ui.scope(|ui| {
        ui.spacing_mut().slider_width = (width - 58.0).max(50.0);
        let v = ui.visuals_mut();
        v.selection.bg_fill = th().accent;
        v.widgets.inactive.fg_stroke = Stroke::new(2.0_f32, th().knob);
        v.widgets.inactive.bg_fill = th().knob;
        v.widgets.hovered.bg_fill = th().knob;
        v.widgets.active.bg_fill = th().knob;
        ui.add(slider.trailing_fill(true))
    }).inner
}
/// Texte discret sur une ligne, à une place précise
fn note(ui: &Ui, at: egui::Pos2, anchor: Align2, text: &str, width: f32) { label(ui.painter(), at, anchor, text, 12.5, th().dim, width); }
/// Une zone de la page, avec sa propre mise en page
fn area(ui: &mut Ui, r: Rect, id: &str, content: impl FnOnce(&mut Ui)) {
    let mut child = ui.child_ui_with_id_source(r, egui::Layout::top_down(egui::Align::Min), id);
    child.set_clip_rect(r.expand(3.0).intersect(ui.clip_rect()));
    content(&mut child);
}
/// Choix exclusif : la case choisie est pleine
fn segmented(ui: &mut Ui, rect: Rect, id: &str, choices: &[(&str, &str)], selected: usize) -> Option<usize> {
    let w = rect.width() / choices.len() as f32;
    let mut picked = None;
    for (i, (text, tip)) in choices.iter().enumerate() {
        let r = Rect::from_min_size(pos2(rect.left() + i as f32 * w, rect.top()), vec2(w, rect.height())).shrink2(vec2(2.0, 0.0));
        let on = i == selected;
        let (fill, color) = if on { (th().accent, th().on_accent) } else { (th().btn, th().dim) };
        if button(ui, r, Id::new((id, i)), fill, None, text, color).on_hover_text(*tip).clicked() { picked = Some(i); }
    }
    picked
}
fn switch_shape(ui: &Ui, rect: Rect, id: Id, on: bool) {
    let t = fx::switch(ui.ctx(), id, on);
    let p = ui.painter();
    fx::glow(p, rect, rect.height() / 2.0, th().accent, 0.35 * t, 6.0);
    p.rect_filled(rect, rect.height() / 2.0, lerp(th().off, th().accent, t));
    let r = rect.height() / 2.0 - 3.0;
    let x = rect.left() + 3.0 + r + (rect.width() - 6.0 - 2.0 * r) * t;
    let knob = Rect::from_center_size(pos2(x, rect.center().y), Vec2::splat(2.0 * r));
    p.rect_filled(knob, r, lerp(Color32::WHITE, th().on_accent, t));
}
fn is_mic(name: &str) -> bool { name == engine::MICRO || name.starts_with(engine::MIC_PREFIX) }
/// « Micro : Microphone (TONOR TD510) » s'affiche « TONOR TD510 »
fn short_name(name: &str) -> String {
    let Some(device) = name.strip_prefix(engine::MIC_PREFIX) else { return name.into() };
    match (device.find('('), device.rfind(')')) { (Some(a), Some(b)) if b > a + 1 => device[a + 1..b].into(), _ => device.into() }
}
/// Piste qui porte le micro envoyé à Discord. Son volume et « Volume de ma voix » sont alors un seul
/// réglage : niveau Windows du micro (le fader) multiplié par le renfort de G3.
fn voice_track(s: &Shared) -> Option<usize> {
    if !s.p.mic_on { return None; }
    let voice = |a: &String| a.strip_prefix(engine::MIC_PREFIX) == Some(s.p.input.as_str()) || (a == engine::MICRO && s.p.wired);
    (0..4).find(|&i| s.p.assign[i].iter().all(|a| is_mic(a)) && s.p.assign[i].iter().any(voice))
}
fn special(name: &str) -> Option<Icon> {
    if name.starts_with(engine::MIC_PREFIX) { return Some(Icon::Mic); }
    match name { n if n == engine::MASTER => Some(Icon::Speaker), n if n == engine::MICRO => Some(Icon::Mic), "Sons système" => Some(Icon::Bell), _ => None }
}
/// Icône de l'application ; à défaut, son initiale
fn app_icon(ui: &mut Ui, assets: &mut Assets, rect: Rect, name: &str, path: Option<&String>) {
    if let Some(icon) = special(name) {
        ui.painter().circle_filled(rect.center(), rect.width() / 2.0, th().accent_bg);
        return draw_icon(ui.painter(), icon, rect.center(), rect.width() * 0.6, th().accent);
    }
    if let Some(t) = path.and_then(|p| assets.icon(ui.ctx(), p)) {
        ui.painter().image(t.id(), rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    } else {
        ui.painter().circle_filled(rect.center(), rect.width() / 2.0, th().accent_bg);
        let letter: String = name.chars().take(1).flat_map(char::to_uppercase).collect();
        label(ui.painter(), rect.center(), Align2::CENTER_CENTER, &letter, rect.width() * 0.5, th().text, rect.width());
    }
}

/// Bordure qui se remplit, en partant du milieu en haut
fn progress_border(p: &egui::Painter, r: Rect, radius: f32, fraction: f32, stroke: Stroke) {
    let mut pts = vec![pos2(r.center().x, r.top())];
    let corners = [(pos2(r.right() - radius, r.top() + radius), -PI / 2.0), (pos2(r.right() - radius, r.bottom() - radius), 0.0),
                   (pos2(r.left() + radius, r.bottom() - radius), PI / 2.0), (pos2(r.left() + radius, r.top() + radius), PI)];
    for (c, from) in corners {
        for k in 0..=6 { let a = from + k as f32 / 6.0 * PI / 2.0; pts.push(c + radius * vec2(a.cos(), a.sin())); }
    }
    pts.push(pos2(r.center().x, r.top()));
    let total: f32 = pts.windows(2).map(|w| w[0].distance(w[1])).sum();
    let mut left = total * fraction.clamp(0.0, 1.0);
    let mut path = vec![pts[0]];
    for w in pts.windows(2) {
        let d = w[0].distance(w[1]);
        if d >= left { if d > 0.0 { path.push(w[0] + (w[1] - w[0]) * (left / d)); } break; }
        path.push(w[1]);
        left -= d;
    }
    p.add(Shape::Path(PathShape::line(path, stroke)));
}

/// 0 veut dire aucune touche du clavier
fn key_name(k: u8) -> String { if k == 0 { "Aucune touche".into() } else { format!("Touche F{k}") } }

/// L'état de la mise à jour, en une phrase et le texte du bouton (vide : rien à cliquer)
fn update_state() -> (String, &'static str, bool) {
    match update::state() {
        update::State::Idle => ("Vérifie s'il y a une nouvelle version.".to_string(), "Rechercher", false),
        update::State::Checking => ("Recherche en cours…".into(), "", false),
        update::State::UpToDate => ("Tu as la dernière version.".into(), "Rechercher", false),
        update::State::Available(v) => (format!("La version {v} est disponible."), "Installer", true),
        update::State::Installing(v) => (format!("Installation de la version {v}…"), "", false),
        update::State::Failed => ("Mise à jour impossible. Regarde ta connexion Internet.".into(), "Rechercher", false),
    }
}
/// Ce qui se passe en ce moment : le son joué, sinon le dernier message
fn status(s: &Shared) -> String {
    let playing: Vec<_> = (0..4).filter(|&i| s.playing[i]).map(|i| pad_title(&s.p.pads[i], i)).collect();
    if playing.is_empty() { s.msg.clone() } else { format!("Lecture : {}", playing.join(", ")) }
}
/// Une ligne du choix d'une piste : application ou micro
fn choice(ui: &mut Ui, s: &mut Shared, assets: &mut Assets, cmds: &mut Vec<Cmd>, i: usize, a: String) {
    let mine = s.p.assign[i].contains(&a);
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::click());
    let hover = fx::hover(ui.ctx(), resp.id, resp.hovered());
    ui.painter().rect_filled(r, 8.0, lerp(if mine { th().accent_bg } else { th().card }, th().btn, hover));
    let path = s.paths.get(&a).or(s.p.paths.get(&a));
    app_icon(ui, assets, Rect::from_center_size(pos2(r.left() + 22.0, r.center().y), Vec2::splat(26.0)), &a, path);
    let other = (0..4).find(|&t| t != i && s.p.assign[t].contains(&a));
    let name = short_name(&a);
    let text = match other { Some(t) => format!("{name} (piste {})", t + 1), None => name };
    label(ui.painter(), pos2(r.left() + 44.0, r.center().y), Align2::LEFT_CENTER, &text, 14.0, th().text, r.width() - 92.0);
    switch_shape(ui, Rect::from_min_size(pos2(r.right() - 44.0, r.center().y - 9.0), vec2(34.0, 18.0)), Id::new(("app", &a)), mine);
    let tip = if mine { "Retirer de cette piste" } else { "Mettre sur cette piste" };
    if resp.on_hover_text(format!("{}\n{tip}", a.strip_prefix(engine::MIC_PREFIX).unwrap_or(&a))).clicked() {
        // une appli ou un micro n'appartient qu'à une piste
        for t in 0..4 { if s.p.assign[t].contains(&a) { s.p.assign[t].retain(|x| x != &a); cmds.push(Cmd::Release(t, a.clone())); } }
        if !mine { s.p.assign[i].push(a); }
        cmds.push(Cmd::Assigned(i));
    }
}

/// Fenêtre de choix des applications d'une piste, posée sous son bouton
fn picker(ctx: &egui::Context, s: &mut Shared, assets: &mut Assets, cmds: &mut Vec<Cmd>, anchor: egui::Pos2) {
    let Some(i) = assets.picker else { return };
    let mut close = ctx.input(|x| x.key_pressed(egui::Key::Escape));
    let screen = ctx.screen_rect();
    let at = pos2(anchor.x.min(screen.right() - 340.0).max(8.0), anchor.y);
    egui::Window::new(format!("Piste {} : applis et micros", i + 1)).id(Id::new("picker")).collapsible(false).resizable(false).fixed_pos(at)
        .frame(egui::Frame::window(&ctx.style()).fill(th().card).stroke(Stroke::new(1.0_f32, th().accent)).rounding(14.0).inner_margin(12.0)).show(ctx, |ui| {
        ui.set_width(300.0);
        let mut all = s.apps.clone();
        for a in &s.p.assign[i] { if !all.contains(a) { all.push(a.clone()); } }
        let (mics, apps): (Vec<String>, Vec<String>) = all.into_iter().partition(|a| is_mic(a));
        egui::ScrollArea::vertical().max_height((screen.bottom() - at.y - 140.0).max(120.0)).show(ui, |ui| {
            if apps.is_empty() { ui.label("Lance d'abord ton application."); }
            for a in apps { choice(ui, s, assets, cmds, i, a); }
            ui.add_space(4.0);
            ui.label(egui::RichText::new("Micros").color(th().dim));
            for a in mics { choice(ui, s, assets, cmds, i, a); }
        });
        // Discord ne reçoit que le micro réglé dans Soundboard : on le dit s'il est différent
        let chosen = s.p.assign[i].iter().find_map(|a| a.strip_prefix(engine::MIC_PREFIX));
        if s.p.wired && chosen.map_or(false, |c| c != s.p.input) {
            let used = short_name(&format!("{}{}", engine::MIC_PREFIX, s.p.input));
            ui.colored_label(WARN, format!("Discord reçoit « {used} ». Pour le couper dans Discord, choisis le sur la piste."));
        }
        ui.add_space(6.0);
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover());
        if primary(ui, r, Id::new("picker-done"), None, "Terminé").on_hover_text("Fermer la liste").clicked() { close = true; }
    });
    if close { assets.picker = None; }
}

/// Logo, nom, les cinq pages et l'état de la table
fn header(ui: &mut Ui, r: Rect, s: &Shared, view: &mut View, assets: &Assets) {
    let [from, to] = th().head;
    gradient(ui.painter(), r, 0.0, from, to);
    let ink = Color32::WHITE;
    assets.draw_logo(ui.painter(), Rect::from_min_size(pos2(r.left() + 14.0, r.center().y - 17.0), Vec2::splat(34.0)));
    let narrow = r.width() < 990.0;
    if !narrow { label(ui.painter(), pos2(r.left() + 58.0, r.center().y), Align2::LEFT_CENTER, "G3 Control", 17.0, ink, 110.0); }

    // Les pages, dans une barre au milieu
    let widths: Vec<f32> = PAGES.iter().map(|(name, _)| text_width(ui, name, 14.0) + if narrow { 40.0 } else { 52.0 }).collect();
    let total: f32 = widths.iter().sum::<f32>() + 4.0 * 2.0;
    let bar = Rect::from_center_size(r.center(), vec2(total + 8.0, 42.0));
    ui.painter().rect_filled(bar, 21.0, Color32::from_black_alpha(90));
    let mut x = bar.left() + 4.0;
    let mut places = [Rect::NOTHING; 5];
    for i in 0..5 { places[i] = Rect::from_min_size(pos2(x, bar.top() + 4.0), vec2(widths[i], 34.0)); x += widths[i] + 2.0; }
    // Le clic d'abord : la pastille et les textes d'une même image parlent de la même page
    let tabs: [Response; 5] = std::array::from_fn(|i| ui.interact(places[i], Id::new(("nav", i)), Sense::click()));
    if let Some(i) = (0..5).find(|&i| tabs[i].clicked()) {
        ui.ctx().data_mut(|d| d.insert_temp(Id::new("nav-right"), i > view.page));
        view.page = i;
        ui.ctx().request_repaint();
    }
    // La pastille glisse vers la page choisie : seule cette barre est redessinée pendant le trajet
    let chosen = places[view.page.min(4)];
    let rightward = ui.ctx().data(|d| d.get_temp::<bool>(Id::new("nav-right"))).unwrap_or(true);
    let (slow, fast) = (0.34, 0.18);
    let left = fx::slide_to(ui.ctx(), Id::new("nav-l"), chosen.left() - bar.left(), if rightward { slow } else { fast });
    let right = fx::slide_to(ui.ctx(), Id::new("nav-r"), chosen.right() - bar.left(), if rightward { fast } else { slow });
    let tab = Rect::from_min_max(pos2(bar.left() + left, chosen.top()), pos2(bar.left() + right.max(left + 30.0), chosen.bottom()));
    fx::glow(ui.painter(), tab, 17.0, Color32::WHITE, 0.3, 9.0);
    ui.painter().rect_filled(tab, 17.0, Color32::WHITE);
    for (i, (name, icon)) in PAGES.iter().enumerate() {
        let resp = tabs[i].clone();
        let hover = fx::hover(ui.ctx(), resp.id.with("h"), resp.hovered() && view.page != i);
        if hover > 0.0 { ui.painter().rect_filled(places[i], 17.0, Color32::from_white_alpha((hover * 30.0) as u8)); }
        // Deux encres : blanche partout, puis celle de la pastille seulement là où la pastille se trouve.
        // Le nom reste lisible à chaque instant de son trajet.
        content(ui, places[i], (!narrow).then_some(*icon), name, 14.0, Color32::from_gray(232));
        if tab.intersects(places[i]) {
            let whole = ui.clip_rect();
            ui.set_clip_rect(tab.intersect(whole));
            content(ui, places[i], (!narrow).then_some(*icon), name, 14.0, th().pill);
            ui.set_clip_rect(whole);
        }
    }

    // La connexion : un voyant fixe, pour ne rien redessiner quand rien ne change
    let dot = if s.connected { GREEN } else { WARN };
    let text = if s.connected { "G3 connectée" } else { "G3 absente" };
    let room = if narrow { 0.0 } else { text_width(ui, text, 12.5) };
    let c = pos2(r.right() - 24.0 - room, r.center().y);
    fx::spot(ui.painter(), c, 14.0, dot, 0.45);
    ui.painter().circle_filled(c, 5.0, dot);
    if !narrow { label(ui.painter(), c + vec2(10.0, 0.0), Align2::LEFT_CENTER, text, 12.5, ink, room + 4.0); }
    ui.interact(Rect::from_min_max(c - vec2(10.0, 10.0), pos2(r.right() - 8.0, c.y + 10.0)), Id::new("g3dot"), Sense::hover())
        .on_hover_text(if s.connected { "La MAONO G3 est connectée" } else { "Branche la MAONO G3 en USB" });
}

/// Au changement de page, un trait de lumière file sous l'en-tête. Seule cette ligne est redessinée.
fn sweep(ui: &Ui, top: Rect, page: usize) {
    let mut t = None;
    for i in 0..PAGES.len() { t = t.or(fx::pulse(ui.ctx(), Id::new(("sweep", i)), page == i, 0.32)); }
    let Some(t) = t else { return };
    let out = 1.0 - (1.0 - t) * (1.0 - t) * (1.0 - t);
    let (half, y) = (top.width() / 2.0 * out, top.bottom() + 1.5);
    let c = pos2(top.center().x, y);
    let color = th().accent;
    let color = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), (255.0 * (1.0 - t * t)) as u8);
    ui.painter().line_segment([c - vec2(half, 0.0), c + vec2(half, 0.0)], Stroke::new(3.0_f32, color));
}

/// Thème et durée des animations, pour la fenêtre comme pour le menu
fn prepare(ctx: &egui::Context, s: &Shared, assets: &mut Assets) {
    // Le thème change d'un coup : un fondu redessinait toute la fenêtre à chaque image
    let fading = theme::update(s.p.theme, ctx.input(|x| x.time), false);
    if assets.theme != Some(s.p.theme) || fading || assets.fading { apply(ctx); ctx.request_repaint(); }
    (assets.theme, assets.fading) = (Some(s.p.theme), fading);
    // Les fondus d'egui (bulles d'aide, listes) sont coupés ; les animations de G3 sont dans fx
    if ctx.style().animation_time != 0.0 { let mut st = (*ctx.style()).clone(); st.animation_time = 0.0; ctx.set_style(st); }
}

pub fn draw(ctx: &egui::Context, s: &mut Shared, view: &mut View, assets: &mut Assets, cmds: &mut Vec<Cmd>) {
    let motion = !s.p.reduce_motion && !view.still;
    prepare(ctx, s, assets);
    if s.p.welcome {
        assets.table = None;
        welcome::draw(ctx, s, view, assets);
        return moved(view, assets, motion);
    }
    for i in 0..4 {
        let Some(&k) = (s.p.keys[i] as usize).checked_sub(1).and_then(|n| FKEYS.get(n)) else { continue };
        // Garder la touche enfoncée ne doit pas relancer puis couper le son en boucle
        if ctx.input(|x| x.events.iter().any(|e| matches!(e, egui::Event::Key { key, pressed: true, repeat: false, .. } if *key == k))) { cmds.push(Cmd::Play(i)); }
    }
    // Niveau audio : montée rapide, descente douce
    let now = ctx.input(|x| x.time);
    let dt = (now - assets.meter_time).clamp(0.0, 0.1) as f32;
    assets.meter_time = now;
    for i in 0..4 {
        let (target, m) = (s.peak[i], &mut assets.meter[i]);
        *m = if !motion { target } else if target > *m { *m + (target - *m) * (dt / 0.03).min(1.0) } else { (*m - dt * 1.1).max(target) };
        // 20 images par seconde suffisent pour un niveau
        if (*m - target).abs() > 0.004 && view.page == 0 && ctx.input(|x| x.focused) { ctx.request_repaint_after(std::time::Duration::from_millis(50)); }
    }

    let mut anchor = pos2(0.0, 0.0);
    egui::CentralPanel::default().frame(egui::Frame::none()).show(ctx, |ui| {
        let all = ui.max_rect();
        ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
        if assets.page != view.page { assets.page = view.page; assets.picker = None; view.flip = [false; 4]; }
        // Les images de la table ne restent en mémoire que sur sa page
        if view.page != 2 { assets.table = None; }
        fx::begin(motion);
        let top = Rect::from_min_size(all.min, vec2(all.width(), 56.0));
        let body = framed(Rect::from_min_max(pos2(all.left() + 16.0, top.bottom() + 10.0), all.max - vec2(16.0, 14.0)));
        fx::backdrop(Rect::from_min_max(pos2(all.left(), top.bottom()), all.max));
        let shown = view.page.min(PAGES.len() - 1);
        fx::zone(0, shown, Rect::from_min_max(pos2(all.left(), top.bottom() + 4.0), all.max), vec2(56.0, 0.0));
        match view.page {
            0 => anchor = mix::page(ui, body, s, view, assets, cmds, motion),
            1 => board::page(ui, body, s, view, cmds, motion),
            2 => lights::page(ui, body, s, view, assets, cmds),
            3 => settings::profiles(ui, body, s, view),
            _ => settings::page(ui, body, s, view, cmds),
        }
        header(ui, top, s, view, assets);
        sweep(ui, top, view.page);
    });
    if view.news.is_some() { assets.picker = None; }
    picker(ctx, s, assets, cmds, anchor);
    news::draw(ctx, view, motion);
    moved(view, assets, motion);
}

/// Compare ce qui vient d'être dessiné à l'image d'avant : une page ou une partie a-t-elle changé ?
fn moved(view: &mut View, assets: &mut Assets, motion: bool) {
    let now = fx::zones();
    view.slide = fx::change(&assets.zones, &now).filter(|_| motion && view.news.is_none());
    assets.zones = now;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_and_frame_follow_the_window() {
        assert_eq!(zoom(1040.0, 640.0), 1.0);
        assert_eq!(zoom(920.0, 600.0), 1.0);
        for (w, h) in [(100.0, 100.0), (520.0, 340.0), (800.0, 560.0), (911.0, 470.0), (1920.0, 1009.0), (3840.0, 2089.0), (7680.0, 4200.0)] {
            let z = zoom(w, h);
            assert!((0.5..=3.0).contains(&z), "{w}x{h}: {z}");
            // Rétréci, le dessin garde toujours la place dont il a besoin
            if z < 1.0 && z > 0.5 { assert!(w / z >= 919.9 && h / z >= 599.9, "{w}x{h}: {z}"); }
        }
        // La taille de départ n'est pas touchée ; un écran très large ou très haut est recentré
        let normal = Rect::from_min_max(pos2(16.0, 66.0), pos2(1024.0, 626.0));
        assert_eq!(framed(normal), normal);
        let wide = framed(Rect::from_min_size(pos2(16.0, 66.0), vec2(2500.0, 600.0)));
        assert_eq!((wide.width(), wide.height(), wide.center().x), (1320.0, 600.0, 1266.0));
        let tall = framed(Rect::from_min_size(pos2(16.0, 66.0), vec2(1000.0, 1700.0)));
        assert_eq!((tall.width(), tall.height()), (1000.0, 1000.0));
    }
}
