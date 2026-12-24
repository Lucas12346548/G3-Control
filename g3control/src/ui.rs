//! L'interface : pages, boutons, faders et animations.
use crate::update;
use crate::engine::{self, Cmd, Shared};
use crate::sound::*;
use crate::theme::{self, th};
use crate::{icons, tray};
use egui::epaint::{PathShape, TextShape};
use egui::{pos2, vec2, Align2, Color32, FontId, Id, Rect, Response, Rounding, Sense, Shape, Stroke, TextureHandle, Ui, Vec2};
use std::{collections::HashMap, f32::consts::{PI, TAU}};

pub mod menu;
mod welcome;

/// Ce que le menu près de l'horloge demande à la boucle principale
pub enum Action { Open(usize), Hide, Quit }

const RED: Color32 = Color32::from_rgb(208, 48, 68);
const PALETTE: [(&str, u32); 8] = [("Orange", 0xFFA959), ("Jaune", 0xFFDD00), ("Vert", 0x00F87C), ("Bleu", 0x0077FF),
    ("Violet", 0x7B5EFF), ("Rose", 0xFF2EE7), ("Rouge", 0xFF3062), ("Cyan", 0x01FFF7)];
const FKEYS: [egui::Key; 12] = [egui::Key::F1, egui::Key::F2, egui::Key::F3, egui::Key::F4, egui::Key::F5, egui::Key::F6,
    egui::Key::F7, egui::Key::F8, egui::Key::F9, egui::Key::F10, egui::Key::F11, egui::Key::F12];
const PAGES: [(&str, Icon); 5] = [("Accueil", Icon::Home), ("Soundboard", Icon::Grid), ("RGB", Icon::Palette), ("Profils", Icon::Folder), ("Paramètres", Icon::Gear)];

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
    /// Menu près de l'horloge : partie « Lumières » dépliée, et fenêtre principale ouverte
    lights: bool,
    pub window: bool,
    pub action: Option<Action>,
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
    page_time: f64,
    picker: Option<usize>,
    theme: Option<u8>,
}

impl Assets {
    pub fn new(ctx: &egui::Context, logo: &[u8], page: usize) -> Self {
        let logo = ctx.load_texture("logo", egui::ColorImage::from_rgba_unmultiplied([64, 64], logo), egui::TextureOptions::LINEAR);
        Self { logo, icons: HashMap::new(), glide: [Glide { from: -1.0, to: -1.0, start: 0.0 }; 4], meter: [0.0; 4], meter_time: 0.0, page, page_time: -1.0, picker: None, theme: None }
    }
    fn icon(&mut self, ctx: &egui::Context, path: &str) -> Option<TextureHandle> {
        self.icons.entry(path.to_string()).or_insert_with(|| {
            let side = if ctx.pixels_per_point() > 1.1 { 64 } else { 40 };
            icons::exe_icon(path, side).map(|(n, px)| ctx.load_texture("app", egui::ColorImage::from_rgba_unmultiplied([n, n], &px), egui::TextureOptions::LINEAR))
        }).clone()
    }
}

/// Une seule police : celle qui est vraiment affichée
pub fn setup(ctx: &egui::Context) {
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

// ---------------------------------------------------------------- icônes dessinées

#[derive(Clone, Copy, PartialEq)]
pub enum Icon { Link, Home, Grid, Palette, Folder, Gear, Mic, MicOff, Plus, Stop, Speaker, Bell, Headphones, Bulb, Power, Refresh, Download, Window, Game }

fn draw_icon(p: &egui::Painter, icon: Icon, c: egui::Pos2, s: f32, color: Color32) {
    let at = |x: f32, y: f32| pos2(c.x + x * s, c.y + y * s);
    let w = Stroke::new((s / 11.0).max(1.4), color);
    let rect = |a: f32, b: f32, x: f32, y: f32| Rect::from_min_max(at(a, b), at(x, y));
    let arc = |cx: f32, cy: f32, r: f32, from: f32, to: f32| {
        let pts: Vec<_> = (0..=10).map(|i| { let a = from + (to - from) * i as f32 / 10.0; at(cx + r * a.cos(), cy + r * a.sin()) }).collect();
        p.add(Shape::line(pts, w));
    };
    match icon {
        Icon::Home => {
            p.add(Shape::line(vec![at(-0.45, -0.02), at(0.0, -0.42), at(0.45, -0.02)], w));
            p.add(Shape::line(vec![at(-0.3, -0.1), at(-0.3, 0.4), at(0.3, 0.4), at(0.3, -0.1)], w));
        }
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
    let size = if longest > max_width { (size * max_width / longest * 0.94).floor().max(10.0) } else { size };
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
    let ctx = ui.ctx().clone();
    let time = ctx.style().animation_time;
    let hover = ctx.animate_bool_with_time(id.with("h"), resp.hovered(), time);
    let down = ctx.animate_bool_with_time(id.with("d"), resp.is_pointer_button_down_on(), time);
    // La couleur de base change aussi en douceur (Mute, sélection)
    let base: [f32; 3] = std::array::from_fn(|i| ctx.animate_value_with_time(id.with(i), fill[i] as f32, time));
    let base = Color32::from_rgb(base[0] as u8, base[1] as u8, base[2] as u8);
    let shade = lerp(lerp(base, th().text, 0.1 * hover), Color32::BLACK, 0.16 * down);
    ui.painter().rect_filled(rect, 9.0, shade);
    let icon_size = 17.0_f32.min(rect.height() * 0.6);
    let room = rect.width() - 10.0;
    match (icon, text.is_empty()) {
        (Some(i), true) => draw_icon(ui.painter(), i, rect.center(), icon_size, color),
        (Some(i), false) => {
            let w = text_width(ui, text, 13.0).min(room - icon_size - 6.0);
            let x = rect.center().x - (icon_size + 6.0 + w) / 2.0;
            draw_icon(ui.painter(), i, pos2(x + icon_size / 2.0, rect.center().y), icon_size, color);
            label(ui.painter(), pos2(x + icon_size + 6.0, rect.center().y), Align2::LEFT_CENTER, text, 13.0, color, room - icon_size - 6.0);
        }
        (None, _) => label(ui.painter(), rect.center(), Align2::CENTER_CENTER, text, 13.0, color, room),
    }
    resp
}
/// Bouton dans une page qui défile, à sa taille naturelle
fn flow_button(ui: &mut Ui, text: &str, tip: &str) -> bool {
    let (rect, place) = ui.allocate_exact_size(vec2(text_width(ui, text, 13.0) + 26.0, 30.0), Sense::hover());
    // Identifiant stable : avec la position, chaque cran de défilement gardait un état de plus en mémoire
    button(ui, rect, place.id.with("btn"), th().btn, None, text, th().text).on_hover_text(tip).clicked()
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
    let t = ui.ctx().animate_bool_with_time(id, on, ui.ctx().style().animation_time);
    let p = ui.painter();
    p.rect_filled(rect, rect.height() / 2.0, lerp(th().off, th().accent, t));
    let r = rect.height() / 2.0 - 3.0;
    p.circle_filled(pos2(rect.left() + 3.0 + r + (rect.width() - 6.0 - 2.0 * r) * t, rect.center().y), r, Color32::WHITE);
}
/// Interrupteur avec son texte ; retourne vrai s'il vient de changer
fn switch(ui: &mut Ui, value: &mut bool, text: &str, tip: &str) -> bool {
    let w = 48.0 + text_width(ui, text, 14.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 26.0), Sense::click());
    let resp = resp.on_hover_text(tip);
    if resp.clicked() { *value = !*value; }
    switch_shape(ui, Rect::from_min_size(pos2(rect.left(), rect.center().y - 10.0), vec2(36.0, 20.0)), resp.id, *value);
    label(ui.painter(), pos2(rect.left() + 46.0, rect.center().y), Align2::LEFT_CENTER, text, 14.0, th().text, w);
    resp.clicked()
}
/// Curseur de volume affiché en pourcentage
fn percent(value: &mut f32, max: f32) -> egui::Slider<'_> {
    egui::Slider::new(value, 0.0..=max).custom_formatter(|v, _| format!("{:.0} %", v * 100.0))
        .custom_parser(|t| t.trim().trim_end_matches('%').trim().parse::<f64>().ok().map(|v| v / 100.0))
}
fn card() -> egui::Frame { egui::Frame::none().fill(th().card).rounding(14.0).stroke(Stroke::new(1.0_f32, th().line)).inner_margin(14.0) }

// ---------------------------------------------------------------- page d'accueil

fn is_mic(name: &str) -> bool { name == engine::MICRO || name.starts_with(engine::MIC_PREFIX) }
/// « Micro : Microphone (TONOR TD510) » s'affiche « TONOR TD510 »
fn short_name(name: &str) -> String {
    let Some(device) = name.strip_prefix(engine::MIC_PREFIX) else { return name.into() };
    match (device.find('('), device.rfind(')')) { (Some(a), Some(b)) if b > a + 1 => device[a + 1..b].into(), _ => device.into() }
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

/// Fader et niveau audio. `shown` est la position dessinée (elle glisse), la valeur retournée est celle choisie.
fn fader(ui: &mut Ui, rect: Rect, id: Id, shown: f32, meter: f32, enabled: bool) -> (Option<u8>, Response) {
    let resp = ui.interact(rect, id, if enabled { Sense::click_and_drag() } else { Sense::hover() });
    let (top, bottom) = (rect.top() + 10.0, rect.bottom() - 10.0);
    let y = |f: f32| bottom - f.clamp(0.0, 1.0) * (bottom - top);
    let picked = if enabled { resp.interact_pointer_pos().map(|p| (((bottom - p.y) / (bottom - top)).clamp(0.0, 1.0) * 100.0).round() as u8) } else { None };
    let hover = ui.ctx().animate_bool_with_time(id.with("h"), enabled && (resp.hovered() || resp.dragged()), ui.ctx().style().animation_time);
    let x = rect.center().x - 7.0;
    let shown = picked.map_or(shown, |v| v as f32);
    let p = ui.painter();
    let bar = |cx: f32, w: f32, from: f32, to: f32| Rect::from_min_max(pos2(cx - w / 2.0, y(to)), pos2(cx + w / 2.0, y(from)));
    p.rect_filled(bar(x, 8.0, 0.0, 1.0), 4.0, th().bg);
    p.rect_filled(bar(x, 8.0, 0.0, shown / 100.0), 4.0, if enabled { th().accent } else { th().off });
    p.rect_filled(bar(x + 27.0, 5.0, 0.0, 1.0), 2.0, th().bg);
    if enabled && meter > 0.005 { p.rect_filled(bar(x + 27.0, 5.0, 0.0, meter), 2.0, if meter > 0.9 { RED } else { th().accent }); }
    let knob = Rect::from_center_size(pos2(x, y(shown / 100.0)), vec2(36.0, 17.0));
    let fill = if enabled { lerp(th().knob, th().text, hover) } else { th().off };
    p.rect_filled(knob, 5.0, fill);
    p.hline(knob.x_range().shrink(8.0), knob.center().y, Stroke::new(2.0_f32, th().bg));
    (picked, resp)
}

fn track(ui: &mut Ui, r: Rect, i: usize, s: &mut Shared, assets: &mut Assets, cmds: &mut Vec<Cmd>, motion: bool) {
    let p = ui.painter();
    p.rect(r, 14.0, th().card, Stroke::new(1.0_f32, th().line));
    let inner = r.shrink(10.0);
    let cx = inner.center().x;
    let apps = s.p.assign[i].clone();
    let empty = apps.is_empty();
    label(ui.painter(), pos2(cx, inner.top()), Align2::CENTER_TOP, &format!("Piste {}", i + 1), 13.0, th().dim, inner.width());
    let head = Rect::from_min_size(pos2(inner.left(), inner.top() + 22.0), vec2(inner.width(), 68.0));
    if empty {
        let resp = button(ui, head, Id::new(("add", i)), th().accent_bg, None, "", th().accent).on_hover_text(format!("Choisir les applications de la piste {}", i + 1));
        draw_icon(ui.painter(), Icon::Plus, pos2(cx, head.top() + 22.0), 22.0, th().accent);
        label(ui.painter(), pos2(cx, head.bottom() - 18.0), Align2::CENTER_CENTER, "Ajouter une appli", 12.5, th().text, head.width() - 6.0);
        if resp.clicked() { assets.picker = Some(i); }
    } else {
        let resp = ui.interact(head, Id::new(("head", i)), Sense::click());
        let hover = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), ui.ctx().style().animation_time);
        ui.painter().rect_filled(head, 10.0, lerp(th().card, th().btn, hover));
        let icon = Rect::from_center_size(pos2(cx, head.top() + 24.0), Vec2::splat(40.0));
        app_icon(ui, assets, icon, &apps[0], s.paths.get(&apps[0]).or(s.p.paths.get(&apps[0])));
        if apps.len() > 1 {
            let c = icon.right_bottom() + vec2(4.0, -6.0);
            ui.painter().circle_filled(c, 9.0, th().btn);
            label(ui.painter(), c, Align2::CENTER_CENTER, &format!("+{}", apps.len() - 1), 11.0, th().text, 18.0);
        }
        label(ui.painter(), pos2(cx, head.bottom() - 11.0), Align2::CENTER_CENTER, &short_name(&apps[0]), 13.0, th().text, head.width() - 4.0);
        if resp.on_hover_text(format!("{}\nClique pour changer", apps.join(", "))).clicked() { assets.picker = Some(i); }
    }

    // Le bouton "lien" envoie le son de la piste dans le micro ; une piste de micros seuls n'en a pas besoin
    let shareable = apps.iter().any(|a| !is_mic(a));
    let link = if shareable { 42.0 } else { 0.0 };
    let mute_rect = Rect::from_min_max(pos2(inner.left(), inner.bottom() - 38.0), pos2(inner.right() - link, inner.bottom()));
    if shareable {
        let r = Rect::from_min_max(pos2(inner.right() - 36.0, mute_rect.top()), inner.right_bottom());
        let on = s.p.to_mic[i];
        let tip = if on { format!("Le son de la piste {} part dans ton micro. Clique pour arrêter.", i + 1) }
            else if apps.iter().any(|a| a.to_lowercase().contains("discord")) { "Envoyer le son de cette piste dans ton micro. Attention : avec Discord, tes amis vont s'entendre.".into() }
            else if apps.iter().any(|a| a == engine::MASTER) { "Envoyer tout le son du PC dans ton micro, sauf Discord".into() }
            else { format!("Envoyer le son de la piste {} dans ton micro", i + 1) };
        if button(ui, r, Id::new(("tomic", i)), if on { th().accent } else { th().btn }, Some(Icon::Link), "", if on { th().on_accent } else { th().text }).on_hover_text(tip).clicked() { cmds.push(Cmd::ToMic(i)); }
    }
    let value_y = mute_rect.top() - 18.0;
    let fader_rect = Rect::from_min_max(pos2(inner.left(), head.bottom() + 6.0), pos2(inner.right(), value_y - 16.0));

    // Glissement de 100 ms quand la valeur vient de la table ; immédiat à la souris
    let now = ui.input(|x| x.time);
    let target = s.level[i] as f32;
    let dragging = ui.ctx().is_being_dragged(Id::new(("fader", i)));
    let g = &mut assets.glide[i];
    let t = if motion { ((now - g.start) / 0.1).clamp(0.0, 1.0) as f32 } else { 1.0 };
    let current = g.from + (g.to - g.from) * t;
    if g.to != target {
        let from = if g.to < 0.0 || dragging || !motion { target } else { current };
        *g = Glide { from, to: target, start: now };
    }
    let shown = if dragging || !motion { target } else { g.from + (g.to - g.from) * ((now - g.start) / 0.1).clamp(0.0, 1.0) as f32 };
    if shown != target { ui.ctx().request_repaint(); }
    let (picked, resp) = fader(ui, fader_rect, Id::new(("fader", i)), shown, assets.meter[i], !empty);
    if !empty { resp.on_hover_text(format!("Volume de la piste {}. Fais glisser pour régler.", i + 1)); }
    if let Some(v) = picked {
        if v != s.level[i] { s.level[i] = v; cmds.push(Cmd::Level(i, v)); }
        assets.glide[i] = Glide { from: v as f32, to: v as f32, start: now };
    }
    label(ui.painter(), pos2(cx, value_y), Align2::CENTER_CENTER, &format!("{} %", s.level[i]), 21.0, if empty { th().off } else { th().text }, inner.width());

    let muted = s.p.mutes[i];
    if empty {
        ui.painter().rect_filled(mute_rect, 9.0, lerp(th().card, th().btn, 0.45));
        draw_icon(ui.painter(), if muted { Icon::MicOff } else { Icon::Mic }, mute_rect.center(), 17.0, th().off);
    } else {
        let (fill, icon, text) = if muted { (RED, Icon::MicOff, "Muet") } else { (th().btn, Icon::Mic, "Mute") };
        let what = if apps.iter().all(|a| is_mic(a)) { "le micro" } else { "le son" };
        let tip = if muted { format!("Réactiver {what} de la piste {}", i + 1) } else { format!("Couper {what} de la piste {}", i + 1) };
        if button(ui, mute_rect, Id::new(("mute", i)), fill, Some(icon), text, th().text).on_hover_text(tip).clicked() { cmds.push(Cmd::Mute(i)); }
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

fn pad(ui: &mut Ui, r: Rect, i: usize, s: &Shared, view: &mut View, cmds: &mut Vec<Cmd>, motion: bool) {
    let pad = &s.p.pads[i];
    let empty = pad.file.is_none();
    let id = Id::new(("pad", i, view.page));
    let resp = ui.interact(r, id, Sense::click());
    let time = ui.ctx().style().animation_time;
    let hover = ui.ctx().animate_bool_with_time(id.with("h"), resp.hovered(), time);
    let down = ui.ctx().animate_bool_with_time(id.with("d"), resp.is_pointer_button_down_on(), time);
    let [a, b, c] = pad.color;
    let color = Color32::from_rgb(a, b, c);
    let fill = if empty { th().card } else { lerp(th().card, color, 0.3) };
    let fill = lerp(lerp(fill, Color32::WHITE, 0.08 * hover), Color32::BLACK, 0.2 * down);
    let body = r.shrink(2.0);
    ui.painter().rect(body, 13.0, fill, Stroke::new(1.5_f32, if empty { th().line } else { lerp(color, Color32::WHITE, 0.2 * hover) }));
    let badge = pos2(body.left() + 15.0, body.top() + 15.0);
    ui.painter().circle_filled(badge, 9.5, th().bg);
    label(ui.painter(), badge, Align2::CENTER_CENTER, &(i + 1).to_string(), 12.0, th().accent, 18.0);
    let center = body.center() + vec2(0.0, if body.height() < 80.0 { 4.0 } else { 0.0 });
    if empty {
        draw_icon(ui.painter(), Icon::Plus, center - vec2(0.0, 10.0), 18.0, th().dim);
        label(ui.painter(), center + vec2(0.0, 12.0), Align2::CENTER_CENTER, "Ajouter un son", 12.5, th().dim, body.width() - 8.0);
    } else {
        label_two_lines(ui.painter(), center, &pad_title(pad, i), 15.0, th().text, body.width() - 14.0);
    }
    if s.playing[i] {
        let total = pad.file.as_ref().and_then(|f| s.durations.get(f)).copied();
        match (s.started[i], total) {
            (Some(start), Some(total)) if motion && total > 0.0 => {
                progress_border(ui.painter(), body, 13.0, start.elapsed().as_secs_f32() / total, Stroke::new(3.0_f32, th().accent));
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(50));
            }
            _ => { ui.painter().rect_stroke(body, 13.0, Stroke::new(3.0_f32, th().accent)); }
        }
    }
    let tip = if empty { format!("Choisir le son du pad {}", i + 1) } else { format!("Jouer ou arrêter le son du pad {} ({})", i + 1, key_name(s.p.keys[i]).replacen('T', "t", 1).replacen('A', "a", 1)) };
    if resp.on_hover_text(tip).clicked() { if empty { view.dialog = Some(Dialog::Sound(i)); } else { cmds.push(Cmd::Play(i)); } }
}

fn home(ui: &mut Ui, area: Rect, s: &mut Shared, view: &mut View, assets: &mut Assets, cmds: &mut Vec<Cmd>, motion: bool) {
    let area = area.shrink(12.0);
    let side = (area.width() * 0.3).clamp(228.0, 330.0);
    let gap = 10.0;
    let w = (area.width() - side - 12.0 - 3.0 * gap) / 4.0;
    for i in 0..4 {
        let r = Rect::from_min_size(pos2(area.left() + i as f32 * (w + gap), area.top()), vec2(w, area.height()));
        track(ui, r, i, s, assets, cmds, motion);
    }
    let x = area.right() - side;

    // Réduction du bruit
    let noise = Rect::from_min_size(pos2(x, area.top()), vec2(side, 76.0));
    let on = s.p.noise > 0;
    ui.painter().rect(noise, 14.0, th().card, Stroke::new(1.0_f32, if on { th().accent } else { th().line }));
    label(ui.painter(), noise.min + vec2(14.0, 10.0), Align2::LEFT_TOP, "Réduction du bruit", 13.5, th().text, side - 100.0);
    let state = if on { format!("Niveau {}", s.p.noise.min(2)) } else { "Désactivée".into() };
    label(ui.painter(), pos2(noise.right() - 14.0, noise.top() + 10.0), Align2::RIGHT_TOP, &state, 13.0, if on { th().accent } else { th().dim }, 80.0);
    let seg = Rect::from_min_max(noise.min + vec2(10.0, 36.0), noise.max - vec2(10.0, 10.0));
    let choices = [("Arrêt", "Couper la réduction du bruit"), ("Niveau 1", "Réduction du bruit légère"), ("Niveau 2", "Réduction du bruit forte")];
    if let Some(v) = segmented(ui, seg, "noise", &choices, s.p.noise.min(2) as usize) {
        if v as u8 != s.p.noise { s.p.noise = v as u8; cmds.push(Cmd::Device); }
    }

    // Monitoring
    let mon = Rect::from_min_size(pos2(x, noise.bottom() + gap), vec2(side, 54.0));
    let resp = ui.interact(mon, Id::new("monitor"), Sense::click());
    let hover = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), ui.ctx().style().animation_time);
    ui.painter().rect(mon, 14.0, lerp(th().card, th().btn, hover), Stroke::new(1.0_f32, if s.p.monitor { th().accent } else { th().line }));
    draw_icon(ui.painter(), Icon::Headphones, pos2(mon.left() + 27.0, mon.center().y), 22.0, if s.p.monitor { th().accent } else { th().dim });
    label(ui.painter(), pos2(mon.left() + 48.0, mon.center().y - 9.0), Align2::LEFT_CENTER, "Monitoring", 13.5, th().text, side - 110.0);
    label(ui.painter(), pos2(mon.left() + 48.0, mon.center().y + 9.0), Align2::LEFT_CENTER, if s.p.monitor { "Activé" } else { "Désactivé" }, 12.5, if s.p.monitor { th().accent } else { th().dim }, side - 110.0);
    switch_shape(ui, Rect::from_min_size(pos2(mon.right() - 54.0, mon.center().y - 11.0), vec2(40.0, 22.0)), Id::new("mon-sw"), s.p.monitor);
    if resp.on_hover_text("Entendre ton micro directement dans le casque de la G3").clicked() { s.p.monitor = !s.p.monitor; cmds.push(Cmd::Device); }

    // Les 4 pads occupent le reste de la hauteur
    let grid = Rect::from_min_max(pos2(x, mon.bottom() + gap), area.right_bottom());
    let (pw, ph) = ((grid.width() - gap) / 2.0, (grid.height() - gap) / 2.0);
    for i in 0..4 {
        let at = grid.min + vec2((i % 2) as f32 * (pw + gap), (i / 2) as f32 * (ph + gap));
        pad(ui, Rect::from_min_size(at, vec2(pw, ph)), i, s, view, cmds, motion);
    }
}

/// Une ligne du choix d'une piste : application ou micro
fn choice(ui: &mut Ui, s: &mut Shared, assets: &mut Assets, cmds: &mut Vec<Cmd>, i: usize, a: String) {
    let mine = s.p.assign[i].contains(&a);
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
    let hover = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), ui.ctx().style().animation_time);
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

/// Fenêtre de choix des applications d'une piste
fn picker(ctx: &egui::Context, s: &mut Shared, assets: &mut Assets, cmds: &mut Vec<Cmd>) {
    let Some(i) = assets.picker else { return };
    let mut close = ctx.input(|x| x.key_pressed(egui::Key::Escape));
    egui::Window::new(format!("Piste {} : applis et micros", i + 1)).id(Id::new("picker")).collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| {
        ui.set_width(300.0);
        let mut all = s.apps.clone();
        for a in &s.p.assign[i] { if !all.contains(a) { all.push(a.clone()); } }
        let (mics, apps): (Vec<String>, Vec<String>) = all.into_iter().partition(|a| is_mic(a));
        egui::ScrollArea::vertical().max_height(330.0).show(ui, |ui| {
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
            ui.colored_label(Color32::from_rgb(240, 130, 95), format!("Discord reçoit « {used} ». Pour le couper dans Discord, choisis le sur la piste."));
        }
        ui.add_space(6.0);
        if flow_button(ui, "Terminé", "Fermer la liste") { close = true; }
    });
    if close { assets.picker = None; }
}

// ---------------------------------------------------------------- autres pages

// ---------------------------------------------------------------- briques des pages de réglages

const WARN: Color32 = Color32::from_rgb(240, 130, 95);

/// Carte avec un titre, sur toute la largeur de sa colonne
fn section(ui: &mut Ui, title: &str, content: impl FnOnce(&mut Ui)) {
    card().inner_margin(14.0).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(egui::RichText::new(title).size(16.0).color(th().text));
        ui.add_space(6.0);
        content(ui);
    });
}
fn small(ui: &mut Ui, text: &str) { ui.label(egui::RichText::new(text).size(12.5).color(th().dim)); }
fn divider(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 9.0), Sense::hover());
    ui.painter().hline(r.x_range(), r.center().y, Stroke::new(1.0_f32, th().line));
}
/// Ligne de réglage : nom et explication à gauche, interrupteur à droite. Toute la ligne se clique.
fn setting(ui: &mut Ui, value: &mut bool, title: &str, detail: &str, tip: &str) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 42.0), Sense::click());
    let resp = resp.on_hover_text(tip);
    if resp.clicked() { *value = !*value; }
    let hover = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), ui.ctx().style().animation_time);
    ui.painter().rect_filled(r.expand2(vec2(8.0, 1.0)), 9.0, lerp(th().card, th().btn, 0.7 * hover));
    let room = r.width() - 50.0;
    label(ui.painter(), pos2(r.left(), r.center().y - 9.0), Align2::LEFT_CENTER, title, 14.0, th().text, room);
    label(ui.painter(), pos2(r.left(), r.center().y + 10.0), Align2::LEFT_CENTER, detail, 12.0, th().dim, room);
    switch_shape(ui, Rect::from_min_size(pos2(r.right() - 38.0, r.center().y - 10.0), vec2(38.0, 20.0)), resp.id, *value);
    resp.clicked()
}
/// Interrupteur avec son nom seul, pour les endroits serrés : l'explication est dans la bulle
fn toggle(ui: &mut Ui, value: &mut bool, title: &str, tip: &str) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::click());
    let resp = resp.on_hover_text(tip);
    if resp.clicked() { *value = !*value; }
    switch_shape(ui, Rect::from_min_size(pos2(r.left(), r.center().y - 10.0), vec2(38.0, 20.0)), resp.id, *value);
    label(ui.painter(), pos2(r.left() + 46.0, r.center().y), Align2::LEFT_CENTER, title, 13.0, if *value || resp.hovered() { th().text } else { th().dim }, r.width() - 46.0);
    resp.clicked()
}
/// Curseur rempli jusqu'à sa valeur ; la valeur à droite peut aussi se taper
fn bar(ui: &mut Ui, slider: egui::Slider<'_>, width: f32) -> Response {
    ui.scope(|ui| {
        ui.spacing_mut().slider_width = (width - 58.0).max(50.0);
        let v = ui.visuals_mut();
        v.selection.bg_fill = th().accent;
        v.widgets.inactive.fg_stroke = Stroke::new(2.0_f32, th().knob);
        ui.add(slider.trailing_fill(true))
    }).inner
}

// ---------------------------------------------------------------- soundboard

/// Choix d'un périphérique : son nom au-dessus de la liste
fn device(ui: &mut Ui, title: &str, value: &mut String, list: &[String], tip: &str) -> bool {
    let mut changed = false;
    small(ui, title);
    let width = ui.available_width() - 8.0;
    egui::ComboBox::from_id_source(title).width(width).wrap(true).selected_text(value.as_str()).show_ui(ui, |ui| {
        for n in list { changed |= ui.selectable_value(value, n.clone(), n).changed(); }
    }).response.on_hover_text(tip);
    ui.add_space(3.0);
    changed
}

/// Une ligne qui dit si Discord reçoit bien les sons, et quoi faire sinon
fn discord_state(ui: &mut Ui, s: &Shared, view: &mut View) {
    let p = &s.p;
    let cable = view.outputs.iter().any(|n| is_virtual(n));
    let (color, text) = if !cable {
        (WARN, "Aucun câble virtuel détecté. Discord ne peut pas recevoir les sons.")
    } else if !is_virtual(&p.output) {
        (WARN, "Cette destination n'est pas un câble virtuel. Discord ne recevra rien.")
    } else if s.discord == Some(false) {
        (WARN, "Discord écoute ton micro directement : le volume de G3 ne sert à rien. Dans Discord, choisis CABLE Output.")
    } else if s.discord == Some(true) {
        (th().accent, "Discord écoute bien G3. Coupe le gain automatique et la suppression du bruit dans Discord.")
    } else if p.wired {
        (th().accent, "Tout est prêt. Dans Discord, laisse le micro sur Par défaut et coupe le gain automatique.")
    } else if p.discord_auto && !view.auto {
        (WARN, "Coche Démarrer avec Windows dans Paramètres pour le réglage automatique.")
    } else {
        (th().accent, "Dans Discord, choisis CABLE Output comme périphérique d'entrée.")
    };
    egui::Frame::none().fill(lerp(th().card, color, 0.09)).rounding(10.0).stroke(Stroke::new(1.0_f32, lerp(th().card, color, 0.45))).inner_margin(egui::Margin::symmetric(14.0, 9.0)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(10.0, 16.0), Sense::hover());
            ui.painter().circle_filled(r.center(), 4.5, color);
            ui.add(egui::Label::new(text).wrap(true));
        });
        if !cable {
            ui.add_space(4.0);
            if flow_button(ui, "Installer le câble virtuel", "Télécharge VB-CABLE sur le site officiel et lance son installation") { view.dialog = Some(Dialog::Cable); }
            small(ui, "Après l'installation, redémarre le PC. Si tu n'entends plus rien, remets ton casque dans les réglages de son de Windows.");
        }
    });
}

/// Un pad et tous ses réglages
fn pad_card(ui: &mut Ui, i: usize, s: &mut Shared, view: &mut View, cmds: &mut Vec<Cmd>, motion: bool) {
    card().inner_margin(10.0).show(ui, |ui| {
        let w = ui.available_width();
        ui.set_width(w);
        ui.spacing_mut().item_spacing = vec2(6.0, 7.0);
        let (r, _) = ui.allocate_exact_size(vec2(w, 96.0), Sense::hover());
        pad(ui, r, i, s, view, cmds, motion);
        let name = egui::TextEdit::singleline(&mut s.p.pads[i].name).desired_width(w - 16.0).margin(egui::Margin::symmetric(8.0, 5.0)).horizontal_align(egui::Align::Center);
        ui.add(name).on_hover_text("Nom affiché sur le pad");
        ui.horizontal(|ui| {
            let (r, resp) = ui.allocate_exact_size(vec2(16.0, 20.0), Sense::hover());
            draw_icon(ui.painter(), Icon::Speaker, r.center(), 16.0, th().dim);
            resp.on_hover_text("Volume de ce pad");
            if bar(ui, percent(&mut s.p.pads[i].volume, 1.0), w - 22.0).on_hover_text("Volume de ce pad").changed() { cmds.push(Cmd::Volumes); }
        });
        ui.horizontal(|ui| {
            if pad_color(ui, i, &mut s.p.pads[i].color) { cmds.push(Cmd::PadColors); }
            let keys_menu = egui::ComboBox::from_id_source(("key", i)).width(ui.available_width() - 8.0).selected_text(key_name(s.p.keys[i])).show_ui(ui, |ui| {
                ui.selectable_value(&mut s.p.keys[i], 0, "Aucune");
                for k in 1..=12u8 { ui.selectable_value(&mut s.p.keys[i], k, format!("F{k}")); }
            });
            // Bulle d'aide seulement menu fermé, sinon elle cache "Aucune"
            if keys_menu.inner.is_none() { keys_menu.response.on_hover_text("Touche du clavier, quand la fenêtre est active"); }
        });
        ui.horizontal(|ui| {
            let half = vec2((w - 6.0) / 2.0, 30.0);
            let (r, _) = ui.allocate_exact_size(half, Sense::hover());
            if button(ui, r, Id::new(("import", i)), th().btn, None, "Importer", th().text).on_hover_text("Choisir un fichier WAV, MP3, OGG ou FLAC").clicked() { view.dialog = Some(Dialog::Sound(i)); }
            let (r, _) = ui.allocate_exact_size(half, Sense::hover());
            if button(ui, r, Id::new(("remove", i)), th().btn, None, "Retirer", th().text).on_hover_text("Retirer le son de ce pad").clicked() { if s.playing[i] { cmds.push(Cmd::Play(i)); } s.p.pads[i].file = None; }
        });
        let file = s.p.pads[i].file.as_ref().and_then(|f| f.file_name()).map(|f| f.to_string_lossy().into_owned()).unwrap_or("Aucun fichier".into());
        let (r, resp) = ui.allocate_exact_size(vec2(w, 15.0), Sense::hover());
        label(ui.painter(), r.center(), Align2::CENTER_CENTER, &file, 11.5, th().dim, w);
        resp.on_hover_text(file);
    });
}

fn soundboard(ui: &mut Ui, s: &mut Shared, view: &mut View, cmds: &mut Vec<Cmd>, motion: bool) {
    ui.spacing_mut().item_spacing = vec2(10.0, 5.0);
    discord_state(ui, s, view);
    ui.columns(4, |c| for i in 0..4 { pad_card(&mut c[i], i, s, view, cmds, motion); });
    let mut re = false;
    ui.columns(2, |c| {
        section(&mut c[0], "Périphériques", |ui| {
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
            if flow_button(ui, "Actualiser les périphériques", "Chercher à nouveau les sorties et les micros") { view.outputs = names(false); view.inputs = names(true); use_cable(p, &view.outputs); re = true; }
        });
        section(&mut c[1], "Son", |ui| {
            let voice = s.voice;
            let p = &mut s.p;
            let w = ui.available_width();
            small(ui, "Volume soundboard");
            if bar(ui, percent(&mut p.board_volume, 1.5), w).changed() { cmds.push(Cmd::Volumes); }
            // Jusqu'à dix fois la voix : au-delà de 100 % elle peut saturer
            small(ui, "Volume micro (ce que Discord entend)");
            if bar(ui, percent(&mut p.mic_volume, 10.0), w).changed() { cmds.push(Cmd::Volumes); }
            // Niveau réellement envoyé : plein, la voix est au maximum
            let (r, resp) = ui.allocate_exact_size(vec2(w, 6.0), Sense::hover());
            ui.painter().rect_filled(r, 3.0, th().btn);
            if voice > 0.0 { ui.painter().rect_filled(Rect::from_min_size(r.min, vec2(r.width() * voice.min(1.0), r.height())), 3.0, if voice > 0.9 { WARN } else { th().accent }); }
            resp.on_hover_text("Ce que Discord reçoit de ta voix en ce moment");
            divider(ui);
            ui.columns(2, |c| {
                re |= toggle(&mut c[0], &mut p.mic_on, "Mélanger ma voix", "Envoie ta voix avec les sons");
                re |= toggle(&mut c[1], &mut p.monitor_on, "Entendre les sons", "Joue aussi les sons dans ton casque");
                re |= toggle(&mut c[0], &mut p.discord_auto, "Micro Discord auto", "Met le câble en micro par défaut de Windows tant que G3 Control tourne");
                if toggle(&mut c[1], &mut p.board_mute, "Couper les sons", "Coupe le son de tous les pads") { cmds.push(Cmd::Volumes); }
            });
        });
    });
    ui.hyperlink_to(egui::RichText::new("VB-CABLE est un logiciel de VB-Audio, donationware : vb-cable.com").size(12.0), "https://vb-cable.com").on_hover_text("Ouvre le site de VB-CABLE");
    if re { cmds.push(Cmd::Reopen); }
}

/// Carré de couleur d'un pad : la G3 n'en affiche que 8
fn pad_color(ui: &mut Ui, i: usize, color: &mut [u8; 3]) -> bool {
    let mut changed = false;
    let popup = Id::new(("padcolor", i));
    let (r, resp) = ui.allocate_exact_size(vec2(36.0, 24.0), Sense::click());
    ui.painter().rect(r, 7.0, Color32::from_rgb(color[0], color[1], color[2]), Stroke::new(1.0_f32, if resp.hovered() { th().text } else { th().line }));
    // Pas de bulle d'aide quand le menu est ouvert : elle le cacherait
    let resp = if ui.memory(|m| m.is_popup_open(popup)) { resp } else { resp.on_hover_text("Couleur du pad à l'écran et sur la table") };
    if resp.clicked() { ui.memory_mut(|m| m.toggle_popup(popup)); }
    // Le menu s'accroche au bouton, sinon le clic qui l'ouvre le referme aussitôt
    egui::popup_below_widget(ui, popup, &resp, |ui| {
        ui.set_min_width(132.0);
        for row in PAD_COLORS.chunks(4) {
            ui.horizontal(|ui| for &(name, rgb) in row {
                let (r, resp) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
                ui.painter().circle_filled(r.center(), if resp.hovered() { 12.0 } else { 10.0 }, Color32::from_rgb(rgb[0], rgb[1], rgb[2]));
                if *color == rgb { ui.painter().circle_stroke(r.center(), 13.0, Stroke::new(2.0_f32, th().text)); }
                if resp.on_hover_text(name).clicked() { *color = rgb; changed = true; ui.memory_mut(|m| m.close_popup()); }
            });
        }
    });
    changed
}

/// 0 veut dire aucune touche du clavier
fn key_name(k: u8) -> String { if k == 0 { "Aucune touche".into() } else { format!("Touche F{k}") } }

fn swatches(ui: &mut Ui, text: &str, value: &mut u8, allowed: &[u8], white7: bool) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(130.0, 30.0), Sense::hover());
        label(ui.painter(), r.left_center(), Align2::LEFT_CENTER, text, 14.0, th().text, r.width());
        for &i in allowed {
            let (name, hex) = if white7 && i == 7 { ("Blanc", 0xFFFFFF) } else { PALETTE[i as usize] };
            let (r, resp) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::click());
            let color = Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8);
            let hover = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), ui.ctx().style().animation_time);
            ui.painter().circle_filled(r.center(), 10.0 + 2.0 * hover, color);
            if *value == i { ui.painter().circle_stroke(r.center(), 14.0, Stroke::new(2.0_f32, th().text)); }
            if resp.on_hover_text(format!("{text} : {name}")).clicked() { *value = i; changed = true; }
        }
    });
    changed
}

fn rgb(ui: &mut Ui, s: &mut Shared, cmds: &mut Vec<Cmd>) {
    card().show(ui, |ui| {
        let p = &mut s.p;
        let mut c = false;
        ui.label("Effet de l'anneau");
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width().min(520.0), 34.0), Sense::hover());
        let choices = [("Éteint", "Anneau éteint"), ("Réactif au son", "L'anneau suit le son"), ("Fixe", "Couleur fixe"), ("Respiration", "La lumière monte et descend")];
        if let Some(v) = segmented(ui, r, "ring", &choices, p.ring.min(3) as usize) { p.ring = v as u8; c = true; }
        ui.add_space(8.0);
        let all = [0, 1, 2, 3, 4, 5, 6, 7];
        let mut ring = p.color * 2;
        if swatches(ui, "Anneau", &mut ring, &[0, 2, 4, 6], false) { p.color = ring / 2; c = true; }
        c |= swatches(ui, "Mix live", &mut p.live, &all, false);
        c |= swatches(ui, "Mix perso", &mut p.personal, &all, false);
        c |= swatches(ui, "Mix chat", &mut p.chat, &all, false);
        c |= swatches(ui, "Bouton muet", &mut p.muted, &[0, 1, 5, 6], false);
        c |= swatches(ui, "Bouton actif", &mut p.unmuted, &[2, 4, 3, 7], true);
        ui.add_space(8.0);
        c |= switch(ui, &mut p.keys_white, "Touches en blanc", "Éclaire les touches de la table en blanc");
        c |= ui.add(egui::Slider::new(&mut p.brightness, 0..=100).text("Intensité")).changed();
        if c { cmds.push(Cmd::Device); }
    });
}

fn profiles(ui: &mut Ui, view: &mut View) {
    let width = ui.available_width();
    card().show(ui, |ui| {
        ui.set_width(width - 30.0);
        ui.label("Sauvegarder tous tes réglages et tes sons dans un fichier, pour une clé USB.");
        if flow_button(ui, "Exporter", "Choisir où créer le fichier MonG3.g3profil") { view.dialog = Some(Dialog::Export); }
        ui.add_space(12.0);
        ui.label("Reprendre un fichier MonG3.g3profil sur ce PC.");
        if flow_button(ui, "Importer", "Choisir le fichier .g3profil") { view.dialog = Some(Dialog::Import); }
    });
}

fn settings(ui: &mut Ui, s: &mut Shared, view: &mut View, cmds: &mut Vec<Cmd>) {
    ui.spacing_mut().item_spacing = vec2(12.0, 6.0);
    ui.columns(2, |c| {
        section(&mut c[0], "Démarrage et fenêtre", |ui| {
            if setting(ui, &mut view.auto, "Démarrer avec Windows", "Sans fenêtre, à l'ouverture de session", "Lance G3 Control à l'ouverture de session") { tray::set_autostart(view.auto); }
            setting(ui, &mut s.p.reduce_motion, "Réduire les animations", "Sans glissements ni fondus", "Supprime les glissements, fondus et pulsations");
            setting(ui, &mut s.p.game_mode, "Mode jeu", "Un jeu en plein écran ferme la fenêtre", "La fenêtre de G3 se ferme quand un jeu passe en plein écran, et la mémoire est rendue à Windows");
            divider(ui);
            ui.label("Quand je clique sur la croix");
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover());
            let choices = [("Réduire près de l'horloge", "Le programme continue sans fenêtre"), ("Fermer complètement", "Le programme s'arrête")];
            if let Some(v) = segmented(ui, r.expand2(vec2(2.0, 0.0)), "close", &choices, s.p.quit_on_close as usize) { s.p.quit_on_close = v == 1; }
        });
        c[0].add_space(6.0);
        section(&mut c[0], "Apparence", |ui| {
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
            let w = r.width() / theme::THEMES.len() as f32;
            for (i, theme) in theme::THEMES.iter().enumerate() {
                let c = pos2(r.left() + (i as f32 + 0.5) * w, r.center().y);
                let resp = ui.interact(Rect::from_center_size(c, Vec2::splat(30.0)), Id::new(("set-theme", i)), Sense::click());
                ui.painter().circle_filled(c, if resp.hovered() { 12.0 } else { 11.0 }, theme.bg);
                ui.painter().circle_filled(c, 5.5, theme.accent);
                ui.painter().circle_stroke(c, 12.5, Stroke::new(if s.p.theme as usize == i { 2.0_f32 } else { 1.0 }, if s.p.theme as usize == i { th().text } else { th().line }));
                if resp.on_hover_text(format!("Thème {}", theme.name)).clicked() { s.p.theme = i as u8; }
            }
            ui.add_space(4.0);
            if flow_button(ui, "Revoir la présentation", "Affiche à nouveau la visite du logiciel") { s.p.welcome = true; view.step = 0; }
        });
        c[0].add_space(6.0);
        section(&mut c[0], "Table MAONO G3", |ui| {
            if setting(ui, &mut s.p.mute_light, "Voyant rouge des pistes coupées", "Allumé sur la table quand tu coupes", "Voyant rouge sur la table quand une piste est coupée") {
                cmds.push(if s.p.mute_light { Cmd::Device } else { Cmd::LedTest(None) });
            }
            divider(ui);
            ui.collapsing("Diagnostic des voyants", |ui| match view.diag {
                None => if flow_button(ui, "Commencer (6 étapes)", "Teste les voyants Mute un par un") {
                    (view.diag, view.seen) = (Some(0), [false; 4]);
                    cmds.push(Cmd::Diag(0));
                },
                Some(step) => {
                    ui.colored_label(th().accent, format!("Étape {} sur 6 : coche les voyants rouges sur la table.", step + 1));
                    ui.horizontal_wrapped(|ui| for i in 0..4 { ui.checkbox(&mut view.seen[i], format!("Voyant {}", i + 1)); });
                    if flow_button(ui, "Valider et continuer", "Enregistre la réponse dans le journal") {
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
            });
        });
        section(&mut c[1], "Mises à jour", |ui| {
            ui.label(concat!("Version ", env!("CARGO_PKG_VERSION")));
            if update::enabled() {
                let state = update::state();
                let (text, action) = match &state {
                    update::State::Idle => ("Vérifie s'il y a une nouvelle version.".to_string(), "Rechercher"),
                    update::State::Checking => ("Recherche en cours…".into(), ""),
                    update::State::UpToDate => ("Tu as la dernière version.".into(), "Rechercher"),
                    update::State::Available(v) => (format!("La version {v} est disponible."), "Installer"),
                    update::State::Installing(v) => (format!("Installation de la version {v}…"), ""),
                    update::State::Failed => ("Mise à jour impossible. Regarde ta connexion Internet.".into(), "Rechercher"),
                };
                small(ui, &text);
                ui.add_space(4.0);
                if !action.is_empty() && flow_button(ui, action, "Version publiée sur GitHub") {
                    if matches!(state, update::State::Available(_)) { update::install(); } else { update::look(); }
                }
            }
        });
        c[1].add_space(6.0);
        section(&mut c[1], "Utilisation du PC", |ui| {
            ui.columns(2, |m| {
                small(&mut m[0], "Processeur");
                m[0].label(egui::RichText::new(format!("{:.1} %", s.cpu)).size(22.0));
                small(&mut m[1], "Mémoire");
                m[1].label(egui::RichText::new(format!("{:.1} Mo", s.ram)).size(22.0));
            });
            small(ui, "Mesuré toutes les 10 secondes.");
            divider(ui);
            if flow_button(ui, "Ouvrir le dossier du journal", "Ouvre le dossier des réglages et des journaux") { let _ = std::process::Command::new("explorer").arg(data_dir()).spawn(); }
        });
        c[1].add_space(6.0);
        small(&mut c[1], "Sans lien avec MAONO. Ferme MAONO Arena et les autres applis G3 avant d'utiliser G3 Control.");
    });
}

// ---------------------------------------------------------------- cadre

fn sidebar(ui: &mut Ui, s: &Shared, view: &mut View, assets: &Assets, compact: bool, motion: bool) {
    let r = ui.max_rect();
    ui.painter().image(assets.logo.id(), Rect::from_min_size(pos2(if compact { r.center().x - 17.0 } else { r.left() + 12.0 }, r.top() + 14.0), Vec2::splat(34.0)),
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    if !compact { label(ui.painter(), pos2(r.left() + 56.0, r.top() + 31.0), Align2::LEFT_CENTER, "G3 Control", 17.0, th().text, r.width() - 58.0); }
    for (i, (name, icon)) in PAGES.iter().enumerate() {
        let item = Rect::from_min_size(pos2(r.left() + 8.0, r.top() + 66.0 + i as f32 * 42.0), vec2(r.width() - 16.0, 36.0));
        let on = view.page == i;
        let fill = if on { th().accent_bg } else { th().side };
        let resp = button(ui, item, Id::new(("nav", i)), fill, None, "", th().text);
        let color = if on { th().accent } else { th().dim };
        let ix = if compact { item.center().x } else { item.left() + 19.0 };
        draw_icon(ui.painter(), *icon, pos2(ix, item.center().y), 19.0, color);
        if !compact { label(ui.painter(), pos2(item.left() + 38.0, item.center().y), Align2::LEFT_CENTER, name, 14.0, if on { th().text } else { th().dim }, item.width() - 42.0); }
        if resp.on_hover_text(format!("Page {name}")).clicked() { view.page = i; }
    }
    // Voyant de connexion : il pulse pendant la recherche, puis reste fixe
    let c = pos2(if compact { r.center().x } else { r.left() + 20.0 }, r.bottom() - 20.0);
    let alpha = if s.connected || !motion { 1.0 } else {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(66));
        0.3 + 0.7 * (ui.input(|x| x.time) as f32 * 3.0).sin().abs()
    };
    let dot = if s.connected { th().accent } else { Color32::from_rgb(245, 160, 70) };
    ui.painter().circle_filled(c, 5.0, lerp(th().side, dot, alpha));
    let text = if s.connected { "G3 connectée" } else { "Recherche de la G3" };
    if !compact { label(ui.painter(), c + vec2(14.0, 0.0), Align2::LEFT_CENTER, text, 13.0, th().dim, r.width() - 40.0); }
    ui.interact(Rect::from_center_size(c, Vec2::splat(20.0)), Id::new("g3dot"), Sense::hover())
        .on_hover_text(if s.connected { "La MAONO G3 est connectée" } else { "Branche la MAONO G3 en USB" });
}

/// Thème et durée des animations, pour la fenêtre comme pour le menu
fn prepare(ctx: &egui::Context, s: &Shared, assets: &mut Assets) {
    theme::set(s.p.theme);
    if assets.theme != Some(s.p.theme) { assets.theme = Some(s.p.theme); apply(ctx); ctx.request_repaint(); }
    let time = if s.p.reduce_motion { 0.0 } else { 0.12 };
    if ctx.style().animation_time != time { let mut st = (*ctx.style()).clone(); st.animation_time = time; ctx.set_style(st); }
}

pub fn draw(ctx: &egui::Context, s: &mut Shared, view: &mut View, assets: &mut Assets, cmds: &mut Vec<Cmd>) {
    let motion = !s.p.reduce_motion;
    prepare(ctx, s, assets);
    if s.p.welcome { return welcome::draw(ctx, s, view, assets); }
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
        // 30 images par seconde suffisent pour un niveau et coûtent deux fois moins que 60
        if (*m - target).abs() > 0.004 && view.page == 0 { ctx.request_repaint_after(std::time::Duration::from_millis(50)); }
    }

    let compact = ctx.screen_rect().width() < 960.0;
    egui::SidePanel::left("nav").exact_width(if compact { 56.0 } else { 160.0 }).resizable(false)
        .frame(egui::Frame::none().fill(th().side)).show(ctx, |ui| sidebar(ui, s, view, assets, compact, motion));
    egui::TopBottomPanel::bottom("status").exact_height(38.0).frame(egui::Frame::none().fill(th().bg)).show(ctx, |ui| {
        let r = ui.max_rect().shrink2(vec2(12.0, 5.0));
        let stop = Rect::from_min_size(r.min, vec2(78.0, r.height()));
        if button(ui, stop, Id::new("stop"), th().btn, Some(Icon::Stop), "Stop", th().text).on_hover_text("Arrêter tous les sons").clicked() { cmds.push(Cmd::Stop); }
        let playing: Vec<_> = (0..4).filter(|&i| s.playing[i]).map(|i| pad_title(&s.p.pads[i], i)).collect();
        let text = if playing.is_empty() { s.msg.clone() } else { format!("Lecture : {}", playing.join(", ")) };
        // À droite, seulement quand une nouvelle version existe
        let state = update::state();
        let news = match &state { update::State::Available(v) => Some(format!("Installer la {v}")), update::State::Installing(v) => Some(format!("Installation de la {v}…")), _ => None };
        let mut room = r.right() - stop.right() - 14.0;
        if let Some(news) = news {
            let b = Rect::from_min_size(pos2(r.right() - 190.0, r.top()), vec2(190.0, r.height()));
            if button(ui, b, Id::new("maj"), th().accent_bg, None, &news, th().accent).on_hover_text("Télécharge la nouvelle version, puis relance G3 Control").clicked() { update::install(); }
            room -= 200.0;
        }
        label(ui.painter(), pos2(stop.right() + 12.0, r.center().y), Align2::LEFT_CENTER, &text, 13.0, th().dim, room);
    });
    egui::CentralPanel::default().frame(egui::Frame::none().fill(th().bg)).show(ctx, |ui| {
        let area = ui.max_rect();
        if assets.page != view.page { assets.page = view.page; assets.page_time = now; assets.picker = None; }
        if view.page == 0 {
            home(ui, area, s, view, assets, cmds, motion);
        } else {
            egui::Frame::none().inner_margin(12.0).show(ui, |ui| egui::ScrollArea::vertical().id_source(view.page).auto_shrink([false, false]).show(ui, |ui| match view.page {
                1 => soundboard(ui, s, view, cmds, motion),
                2 => rgb(ui, s, cmds),
                3 => profiles(ui, view),
                _ => settings(ui, s, view, cmds),
            }));
        }
        // Fondu de 150 ms au changement de page
        let t = ((now - assets.page_time) / 0.15) as f32;
        if motion && t < 1.0 {
            ui.painter().rect_filled(area, Rounding::ZERO, Color32::from_rgba_unmultiplied(th().bg.r(), th().bg.g(), th().bg.b(), (255.0 * (1.0 - t.max(0.0))) as u8));
            ui.ctx().request_repaint();
        }
    });
    picker(ctx, s, assets, cmds);
}
