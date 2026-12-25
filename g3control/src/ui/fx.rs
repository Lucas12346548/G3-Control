//! Les effets : ressorts façon Apple, halos et arrivées en cascade.
//! Rien ne tourne au repos : une animation ne redemande une image que tant qu'elle bouge.
use super::*;
use egui::layers::ShapeIdx;
use std::cell::Cell;

/// Durée d'une arrivée de page, en secondes
const ENTER: f64 = 0.16;

thread_local! {
    /// Animations permises, heure de l'image, et début de l'arrivée de la page
    static FRAME: Cell<(bool, f64, f64)> = Cell::new((false, 0.0, f64::MIN));
    /// Sens de l'arrivée : 1 depuis la droite, -1 depuis la gauche, 0 depuis le bas
    static SIDE: Cell<f32> = Cell::new(0.0);
    static CALM: Cell<bool> = Cell::new(false);
    static BACK: std::cell::RefCell<Vec<Shape>> = Default::default();
}
pub fn begin(motion: bool, now: f64, start: f64, side: f32) { FRAME.with(|f| f.set((motion, now, start))); SIDE.with(|s| s.set(side)); CALM.with(|c| c.set(false)); }
/// Une image sans aucun effet, pour le menu près de l'horloge
pub fn calm(now: f64) { begin(false, now, f64::MIN, 0.0); CALM.with(|c| c.set(true)); }
pub fn motion() -> bool { FRAME.with(Cell::get).0 }
/// Départ vif, arrivée très douce
pub fn ease(t: f32) -> f32 { let k = 1.0 - t.clamp(0.0, 1.0); 1.0 - k * k * k * k }

/// Ressort : la valeur file vers sa cible et se pose sans à-coup. Si la cible change en route,
/// le mouvement repart de sa vitesse du moment. `response` : durée en secondes ; `damping` : 1 sans rebond.
pub fn spring(ctx: &egui::Context, id: Id, target: f32, response: f32, damping: f32) -> f32 {
    // Animations coupées (réglage de Windows ou de G3) : la valeur saute à sa place
    if ctx.style().animation_time == 0.0 { ctx.data_mut(|d| d.remove::<(f32, f32, f64)>(id)); return target; }
    let now = ctx.input(|x| x.time);
    let (mut x, mut v, last) = ctx.data_mut(|d| d.get_temp::<(f32, f32, f64)>(id)).unwrap_or((target, 0.0, now));
    if x != target || v != 0.0 {
        // Après un long repos, ou une image lente, on avance d'un pas court au lieu de sauter
        let mut left = ((now - last) as f32).clamp(0.0, 0.05);
        let stiffness = TAU / response;
        while left > 0.0 {
            let h = left.min(1.0 / 240.0);
            v += (stiffness * stiffness * (target - x) - 2.0 * damping * stiffness * v) * h;
            x += v * h;
            left -= h;
        }
        let close = 0.002 + 0.001 * target.abs();
        if (x - target).abs() < close && v.abs() < close * 20.0 { x = target; v = 0.0; } else { ctx.request_repaint(); }
    }
    ctx.data_mut(|d| d.insert_temp(id, (x, v, now)));
    x
}
/// Survol : réponse rapide, sans rebond
pub fn hover(ctx: &egui::Context, id: Id, on: bool) -> f32 { spring(ctx, id, on as u8 as f32, 0.24, 1.0) }
/// Interrupteur, sélection : glisse et se pose
pub fn flip(ctx: &egui::Context, id: Id, on: bool) -> f32 { spring(ctx, id, on as u8 as f32, 0.26, 1.0) }
/// Appui : s'enfonce tout de suite, et revient au relâchement
pub fn press(ctx: &egui::Context, id: Id, down: bool) -> f32 {
    if down { spring(ctx, id, 1.0, 0.14, 1.0) } else { spring(ctx, id, 0.0, 0.22, 1.0) }
}

/// Arrivée de la page : de 0 (invisible) à 1 (en place). Toute la page arrive d'un seul bloc :
/// des éléments arrivant à des moments différents se détachaient de leurs cartes.
pub fn enter(ctx: &egui::Context) -> f32 {
    let (motion, now, start) = FRAME.with(Cell::get);
    if !motion { return 1.0; }
    let t = (now - start) / ENTER;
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
            // Seul le texte se révèle : rendre les cartes transparentes obligeait à tout mélanger pixel par pixel
            dim(&mut entry.shape, 0.45 + 0.55 * shown);
            list.set(ShapeIdx(start + i), entry.clip_rect.translate(offset), entry.shape);
        }
    });
    out
}
/// Un bloc de la page : tous arrivent ensemble
pub fn group<R>(ui: &mut Ui, _k: usize, content: impl FnOnce(&mut Ui) -> R) -> R {
    let shown = enter(ui.ctx());
    let side = SIDE.with(Cell::get);
    slide(ui, shown, if side == 0.0 { vec2(0.0, 8.0) } else { vec2(14.0 * side, 0.0) }, content)
}
fn dim(shape: &mut Shape, alpha: f32) {
    match shape {
        Shape::Vec(list) => list.iter_mut().for_each(|s| dim(s, alpha)),
        Shape::Text(t) => t.opacity_factor *= alpha,
        _ => {}
    }
}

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
