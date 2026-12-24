//! Les effets : halos, vagues au clic, reflets, arrivées en cascade.
//! Rien ne tourne au repos : un effet ne redemande une image que pendant sa durée.
use super::*;
use egui::epaint::shape_transform::adjust_colors;
use egui::layers::ShapeIdx;
use std::cell::Cell;

/// Durée d'une arrivée et décalage entre deux éléments, en secondes (0,25 s au plus en tout)
const ENTER: f64 = 0.18;
const STEP: f64 = 0.017;

thread_local! {
    /// Animations permises, heure de l'image, et début de l'arrivée de la page
    static FRAME: Cell<(bool, f64, f64)> = Cell::new((false, 0.0, f64::MIN));
    /// Sens de l'arrivée : 1 depuis la droite, -1 depuis la gauche, 0 depuis le bas
    static SIDE: Cell<f32> = Cell::new(0.0);
}
pub fn begin(motion: bool, now: f64, start: f64, side: f32) { FRAME.with(|f| f.set((motion, now, start))); SIDE.with(|s| s.set(side)); }
pub fn motion() -> bool { FRAME.with(Cell::get).0 }
/// Départ vif, arrivée douce
pub fn ease(t: f32) -> f32 { let k = 1.0 - t.clamp(0.0, 1.0); 1.0 - k * k * k }

/// Arrivée du k-ième élément de la page : de 0 (invisible) à 1 (en place)
pub fn enter(ctx: &egui::Context, k: usize) -> f32 {
    let (motion, now, start) = FRAME.with(Cell::get);
    if !motion { return 1.0; }
    let t = (now - start - k.min(4) as f64 * STEP) / ENTER;
    if t < 1.0 { ctx.request_repaint(); }
    ease(t as f32)
}
/// Temps écoulé depuis que `value` a changé, de 0 à 1 ; 1 si elle n'a jamais changé
pub fn since<T: PartialEq + Copy + Send + Sync + 'static>(ctx: &egui::Context, id: Id, value: T, duration: f64) -> f32 {
    let (motion, now, _) = FRAME.with(Cell::get);
    let (old, start) = ctx.data_mut(|d| d.get_temp::<(T, f64)>(id)).unwrap_or((value, f64::MIN));
    let start = if old != value { now } else { start };
    ctx.data_mut(|d| d.insert_temp(id, (value, start)));
    let t = ((now - start) / duration) as f32;
    if motion && t < 1.0 { ctx.request_repaint(); t.max(0.0) } else { 1.0 }
}

/// Dessine un bloc qui arrive : tout ce qu'il trace glisse depuis `from` et se révèle quand `shown` monte vers 1
pub fn slide<R>(ui: &mut Ui, shown: f32, from: Vec2, content: impl FnOnce(&mut Ui) -> R) -> R {
    if shown >= 1.0 { return content(ui); }
    let layer = ui.layer_id();
    let start = ui.ctx().graphics_mut(|g| g.entry(layer).all_entries().len());
    let out = content(ui);
    let offset = from * (1.0 - shown);
    ui.ctx().graphics_mut(|g| {
        let list = g.entry(layer);
        let moved: Vec<_> = list.all_entries().skip(start).cloned().collect();
        for (i, mut entry) in moved.into_iter().enumerate() {
            entry.shape.translate(offset);
            dim(&mut entry.shape, shown);
            list.set(ShapeIdx(start + i), entry.clip_rect.translate(offset), entry.shape);
        }
    });
    out
}
/// Le k-ième bloc de la page : ils arrivent l'un après l'autre
pub fn group<R>(ui: &mut Ui, k: usize, content: impl FnOnce(&mut Ui) -> R) -> R {
    let shown = enter(ui.ctx(), k);
    let side = SIDE.with(Cell::get);
    slide(ui, shown, if side == 0.0 { vec2(0.0, 18.0) } else { vec2(34.0 * side, 6.0) }, content)
}
fn dim(shape: &mut Shape, alpha: f32) {
    match shape {
        Shape::Vec(list) => list.iter_mut().for_each(|s| dim(s, alpha)),
        Shape::Text(t) => t.opacity_factor *= alpha,
        other => adjust_colors(other, &|c| *c = c.gamma_multiply(alpha)),
    }
}

fn fade(c: Color32, alpha: f32) -> Color32 { Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (alpha.clamp(0.0, 1.0) * 255.0) as u8) }
/// Halo doux autour d'un rectangle arrondi
pub fn glow(p: &egui::Painter, r: Rect, radius: f32, color: Color32, alpha: f32, size: f32) {
    if alpha <= 0.01 || size < 1.0 { return; }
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
pub fn spot(p: &egui::Painter, c: egui::Pos2, radius: f32, color: Color32, alpha: f32) {
    let mut mesh = Mesh::default();
    mesh.vertices.push(Vertex { pos: c, uv: WHITE_UV, color: fade(color, alpha) });
    const N: u32 = 32;
    for i in 0..N { let a = i as f32 / N as f32 * TAU; mesh.vertices.push(Vertex { pos: c + radius * vec2(a.cos(), a.sin()), uv: WHITE_UV, color: Color32::TRANSPARENT }); }
    for i in 0..N { mesh.indices.extend([0, 1 + i, 1 + (i + 1) % N]); }
    p.add(Shape::mesh(mesh));
}

/// Partie d'une forme convexe qui reste à l'intérieur d'une autre
fn clip(mut shape: Vec<egui::Pos2>, window: &[egui::Pos2]) -> Vec<egui::Pos2> {
    for i in 0..window.len() {
        let (a, b) = (window[i], window[(i + 1) % window.len()]);
        if a.distance_sq(b) < 0.01 { continue; }
        let side = |q: egui::Pos2| (b.x - a.x) * (q.y - a.y) - (b.y - a.y) * (q.x - a.x);
        let input = std::mem::take(&mut shape);
        for j in 0..input.len() {
            let (from, to) = (input[j], input[(j + 1) % input.len()]);
            let (s, t) = (side(from), side(to));
            if s >= 0.0 { shape.push(from); }
            if (s >= 0.0) != (t >= 0.0) { shape.push(from + (to - from) * (s / (s - t))); }
        }
        if shape.is_empty() { break; }
    }
    shape
}

/// Vague qui part du point cliqué et remplit le bouton
pub fn ripple(ui: &Ui, resp: &Response, r: Rect, radius: f32, color: Color32) {
    let (motion, now, _) = FRAME.with(Cell::get);
    if !motion { return; }
    let id = resp.id.with("ripple");
    if resp.clicked() {
        let at = resp.interact_pointer_pos().unwrap_or(r.center());
        ui.ctx().data_mut(|d| d.insert_temp(id, (at, now)));
    }
    let Some((at, start)) = ui.ctx().data_mut(|d| d.get_temp::<(egui::Pos2, f64)>(id)) else { return };
    let t = ((now - start) / 0.25) as f32;
    if !(0.0..1.0).contains(&t) { ui.ctx().data_mut(|d| d.remove::<(egui::Pos2, f64)>(id)); return; }
    let reach = [r.left_top(), r.right_top(), r.left_bottom(), r.right_bottom()].iter().map(|c| c.distance(at)).fold(0.0, f32::max);
    let size = reach * ease(t);
    let circle: Vec<_> = (0..36).map(|i| { let a = i as f32 / 36.0 * TAU; at + size * vec2(a.cos(), a.sin()) }).collect();
    let part = clip(circle, &outline(r, radius));
    if part.len() > 2 { ui.painter().add(Shape::convex_polygon(part, fade(color, 0.38 * (1.0 - t)), Stroke::NONE)); }
    ui.ctx().request_repaint();
}

/// Reflet qui traverse un bouton quand la souris arrive dessus
pub fn shine(ui: &Ui, resp: &Response, r: Rect, radius: f32) {
    if !motion() { return; }
    let t = since(ui.ctx(), resp.id.with("shine"), resp.hovered(), 0.25);
    if !resp.hovered() || t >= 1.0 { return; }
    let lean = r.height() * 0.6;
    let x = r.left() - lean - 30.0 + (r.width() + 2.0 * lean + 30.0) * ease(t);
    let band = vec![pos2(x + lean, r.top()), pos2(x + lean + 30.0, r.top()), pos2(x + 30.0, r.bottom()), pos2(x, r.bottom())];
    let part = clip(band, &outline(r, radius));
    if part.len() > 2 { ui.painter().add(Shape::convex_polygon(part, Color32::from_white_alpha(52), Stroke::NONE)); }
}

/// Anneau qui s'élargit autour d'un pad qu'on vient de toucher
pub fn shockwave(ui: &Ui, resp: &Response, r: Rect, radius: f32, color: Color32) {
    let (motion, now, _) = FRAME.with(Cell::get);
    if !motion { return; }
    let id = resp.id.with("wave");
    if resp.clicked() { ui.ctx().data_mut(|d| d.insert_temp(id, now)); }
    let Some(start) = ui.ctx().data_mut(|d| d.get_temp::<f64>(id)) else { return };
    let t = ((now - start) / 0.25) as f32;
    if !(0.0..1.0).contains(&t) { ui.ctx().data_mut(|d| d.remove::<f64>(id)); return; }
    let e = ease(t);
    let wave = r.expand(2.0 + 12.0 * e);
    ui.painter().add(Shape::closed_line(outline(wave, radius + 12.0 * e), Stroke::new(3.0 * (1.0 - t) + 0.5, fade(color, 1.0 - t))));
    ui.ctx().request_repaint();
}

/// Le fond de la fenêtre : un dégradé et deux taches de lumière aux couleurs du thème. Il ne bouge pas.
pub fn backdrop(p: &egui::Painter, r: Rect) {
    let t = th();
    let mut mesh = Mesh::default();
    for (pos, color) in [(r.left_top(), t.bg), (r.right_top(), t.bg), (r.right_bottom(), t.bg2), (r.left_bottom(), t.bg2)] {
        mesh.vertices.push(Vertex { pos, uv: WHITE_UV, color });
    }
    mesh.indices.extend([0, 1, 2, 0, 2, 3]);
    p.add(Shape::mesh(mesh));
    let strength = if t.light { 0.16 } else { 0.2 };
    spot(p, pos2(r.right() - r.width() * 0.08, r.top() + 40.0), r.width() * 0.42, t.accent2, strength);
    spot(p, pos2(r.left() + r.width() * 0.1, r.bottom()), r.width() * 0.38, t.accent, strength);
}
