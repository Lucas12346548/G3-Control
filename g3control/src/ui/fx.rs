//! Les effets : petites animations, halos et fond de la fenêtre.
//! Règle : seul le petit élément touché bouge (interrupteur, onglet, survol). Les pages, elles, ne sont jamais
//! recalculées pour s'animer : le dessin mélange deux images toutes faites (voir `Renderer::slide`).
use super::*;
use std::cell::Cell;

thread_local! {
    static MOTION: Cell<bool> = Cell::new(false);
    static CALM: Cell<bool> = Cell::new(false);
    static BACK: std::cell::RefCell<Vec<Shape>> = Default::default();
    static ZONES: Cell<Zones> = Cell::new([None; 2]);
}
/// Début d'une image : animations permises ou non
pub fn begin(motion: bool) { MOTION.with(|m| m.set(motion)); CALM.with(|c| c.set(false)); ZONES.with(|z| z.set([None; 2])); }

/// Ce qui est montré dans une zone : son numéro, sa place, et le chemin que fait le contenu suivant pour arriver
#[derive(Clone, Copy)]
pub struct Zone { pub index: usize, pub rect: Rect, pub shift: Vec2 }
/// La page (0), puis la partie qui change à l'intérieur d'une page (1)
pub type Zones = [Option<Zone>; 2];
pub fn zone(level: usize, index: usize, rect: Rect, shift: Vec2) { ZONES.with(|z| { let mut all = z.get(); all[level] = Some(Zone { index, rect, shift }); z.set(all); }); }
pub fn zones() -> Zones { ZONES.with(Cell::get) }
/// Le passage à montrer quand le contenu d'une zone a changé. La page passe avant ce qu'elle contient.
pub fn change(before: &Zones, now: &Zones) -> Option<(Rect, Vec2, bool)> {
    for level in 0..2 {
        if let (Some(a), Some(b)) = (before[level], now[level]) {
            if a.index != b.index { return Some((b.rect, if b.index > a.index { b.shift } else { -b.shift }, level == 1)); }
        }
    }
    None
}
/// Une image sans aucun effet, pour le menu près de l'horloge
pub fn calm() { begin(false); CALM.with(|c| c.set(true)); }

/// Va de l'ancienne valeur à la nouvelle en `duration` secondes, sans jamais la dépasser.
/// La position ne dépend que de l'heure : une image en retard ne fait ni saut ni rebond.
pub fn slide_to(ctx: &egui::Context, id: Id, target: f32, duration: f64) -> f32 {
    if !MOTION.with(Cell::get) { ctx.data_mut(|d| d.remove::<(f32, f32, f64)>(id)); return target; }
    let now = ctx.input(|x| x.time);
    let (mut from, mut to, mut start) = ctx.data_mut(|d| d.get_temp::<(f32, f32, f64)>(id)).unwrap_or((target, target, f64::MIN));
    let at = |from: f32, to: f32, start: f64| { let k = 1.0 - ((now - start) / duration).clamp(0.0, 1.0) as f32; to + (from - to) * k * k };
    // La cible change en route : on repart de l'endroit où l'on est
    if to != target { (from, to, start) = (at(from, to, start), target, now); }
    ctx.data_mut(|d| d.insert_temp(id, (from, to, start)));
    if now - start < duration && from != to { ctx.request_repaint(); }
    at(from, to, start)
}
/// Se déclenche quand `on` passe de faux à vrai, puis avance de 0 à 1. Vide le reste du temps :
/// rien n'est redessiné. La valeur déjà vraie à la première image ne déclenche rien.
pub fn pulse(ctx: &egui::Context, id: Id, on: bool, duration: f64) -> Option<f32> {
    let id = id.with("pulse");
    let now = ctx.input(|x| x.time);
    let (before, mut start) = ctx.data_mut(|d| d.get_temp::<(bool, f64)>(id)).unwrap_or((on, f64::MIN));
    if on && !before { start = now; }
    ctx.data_mut(|d| d.insert_temp(id, (on, start)));
    let t = (now - start) / duration;
    if !MOTION.with(Cell::get) || !(0.0..1.0).contains(&t) { return None; }
    ctx.request_repaint();
    Some(t as f32)
}
/// L'anneau qui part d'un élément et s'efface en s'élargissant de `reach` points
pub fn ring(p: &egui::Painter, r: Rect, radius: f32, color: Color32, t: f32, reach: f32) {
    let out = 1.0 - (1.0 - t) * (1.0 - t);
    let grow = 1.0 + reach * out;
    p.add(Shape::closed_line(outline(r.expand(grow), radius + grow), Stroke::new(0.5 + 2.0 * (1.0 - t), fade(color, 0.85 * (1.0 - t)))));
}
/// Survol d'un élément
pub fn hover(ctx: &egui::Context, id: Id, on: bool) -> f32 { slide_to(ctx, id, on as u8 as f32, 0.09) }
/// Interrupteur ou choix
pub fn switch(ctx: &egui::Context, id: Id, on: bool) -> f32 { slide_to(ctx, id, on as u8 as f32, 0.12) }

fn fade(c: Color32, alpha: f32) -> Color32 { Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (alpha.clamp(0.0, 1.0) * 255.0) as u8) }
/// Halo doux autour d'un rectangle arrondi
pub fn glow(p: &egui::Painter, r: Rect, radius: f32, color: Color32, alpha: f32, size: f32) {
    if alpha <= 0.01 || size < 1.0 || CALM.with(Cell::get) { return; }
    let radius = radius.max(1.0);
    let (inner, outer) = (outline(r, radius), outline(r.expand(size), radius + size));
    let n = inner.len().min(outer.len()) as u32;
    let mut mesh = Mesh::default();
    for i in 0..n as usize {
        mesh.vertices.push(Vertex { pos: inner[i], uv: WHITE_UV, color: fade(color, alpha) });
        mesh.vertices.push(Vertex { pos: outer[i], uv: WHITE_UV, color: Color32::TRANSPARENT });
    }
    for i in 0..n {
        let (a, b) = (2 * i, 2 * ((i + 1) % n));
        mesh.indices.extend([a, a + 1, b + 1, a, b + 1, b]);
    }
    p.add(Shape::mesh(mesh));
}
/// Tache de lumière ronde, forte au centre et nulle au bord
pub fn spot(p: &egui::Painter, c: egui::Pos2, radius: f32, color: Color32, alpha: f32) { p.add(spot_shape(c, radius, color, alpha)); }
fn spot_shape(c: egui::Pos2, radius: f32, color: Color32, alpha: f32) -> Shape {
    let mut mesh = Mesh::default();
    mesh.vertices.push(Vertex { pos: c, uv: WHITE_UV, color: fade(color, alpha) });
    const N: u32 = 32;
    for i in 0..N { let a = i as f32 / N as f32 * TAU; mesh.vertices.push(Vertex { pos: c + radius * vec2(a.cos(), a.sin()), uv: WHITE_UV, color: Color32::TRANSPARENT }); }
    for i in 0..N { mesh.indices.extend([0, 1 + i, 1 + (i + 1) % N]); }
    Shape::mesh(mesh)
}

/// Le fond de la fenêtre : un dégradé et deux taches de lumière aux couleurs du thème. Il ne bouge pas.
pub fn backdrop(r: Rect) {
    let t = th();
    let mut mesh = Mesh::default();
    for (pos, color) in [(r.left_top(), t.bg), (r.right_top(), t.bg), (r.right_bottom(), t.bg2), (r.left_bottom(), t.bg2)] {
        mesh.vertices.push(Vertex { pos, uv: WHITE_UV, color });
    }
    mesh.indices.extend([0, 1, 2, 0, 2, 3]);
    let strength = if t.light { 0.16 } else { 0.2 };
    let shapes = vec![
        Shape::mesh(mesh),
        spot_shape(pos2(r.right() - r.width() * 0.08, r.top() + 40.0), r.width() * 0.42, t.accent2, strength),
        spot_shape(pos2(r.left() + r.width() * 0.1, r.bottom()), r.width() * 0.38, t.accent, strength),
    ];
    BACK.with(|b| *b.borrow_mut() = shapes);
}
/// Le fond demandé par la page : dessiné une seule fois à part, puis seulement recopié
pub fn take_backdrop() -> Vec<Shape> { BACK.with(|b| std::mem::take(&mut *b.borrow_mut())) }
