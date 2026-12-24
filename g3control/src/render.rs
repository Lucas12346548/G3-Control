//! Dessin de l'interface par le processeur. Aucun pilote graphique n'est chargé.
//! L'écran est découpé en tuiles : seules les tuiles dont le contenu a changé sont redessinées.
use egui::epaint::{ClippedPrimitive, ImageData, Primitive, Vertex};
use egui::{Color32, ColorImage, TextureId, TexturesDelta};
use std::{collections::HashMap, sync::Arc};

const TILE: i32 = 64;

/// Les images ne sont pas recopiées : le dessin garde celle d'egui
enum Pixels { Alpha(Vec<u8>), Color(Arc<ColorImage>) }
struct Texture { w: usize, h: usize, px: Pixels }

#[derive(Default)]
pub struct Renderer {
    textures: HashMap<TextureId, Texture>,
    /// Image de la fenêtre, un pixel par u32 (0x00RRGGBB)
    pub fb: Vec<u32>,
    pub size: [usize; 2],
    old: Vec<u64>,
    new: Vec<u64>,
    /// Empreinte de chaque sommet, réutilisée d'une image à l'autre
    points: Vec<u64>,
    stale: bool,
}

impl Renderer {
    pub fn set_textures(&mut self, delta: &TexturesDelta) {
        for (id, d) in &delta.set {
            let (w, h) = (d.image.width(), d.image.height());
            let px = match &d.image {
                ImageData::Color(c) => Pixels::Color(c.clone()),
                ImageData::Font(f) => Pixels::Alpha(f.srgba_pixels(None).map(|c| c.a()).collect()),
            };
            match d.pos {
                None => { self.textures.insert(*id, Texture { w, h, px }); }
                Some([x, y]) => if let Some(t) = self.textures.get_mut(id) {
                    for row in 0..h {
                        let at = (y + row) * t.w + x;
                        match (&mut t.px, &px) {
                            (Pixels::Alpha(a), Pixels::Alpha(b)) => a[at..at + w].copy_from_slice(&b[row * w..(row + 1) * w]),
                            (Pixels::Color(a), Pixels::Color(b)) => Arc::make_mut(a).pixels[at..at + w].copy_from_slice(&b.pixels[row * w..(row + 1) * w]),
                            _ => {}
                        }
                    }
                },
            }
            self.stale = true;
        }
    }
    pub fn free_textures(&mut self, delta: &TexturesDelta) { for id in &delta.free { self.textures.remove(id); } }
    /// Fenêtre réduite : l'image est rendue au système
    pub fn release(&mut self) { self.fb = Vec::new(); self.size = [0, 0]; self.old = Vec::new(); self.new = Vec::new(); self.points = Vec::new(); }

    /// Retourne les rectangles [x0, y0, x1, y1] redessinés
    pub fn paint(&mut self, prims: &[ClippedPrimitive], ppp: f32, w: usize, h: usize, background: Color32) -> Vec<[usize; 4]> {
        let bg = u32::from_be_bytes([0, background.r(), background.g(), background.b()]);
        let (cols, rows) = ((w as i32 + TILE - 1) / TILE, (h as i32 + TILE - 1) / TILE);
        if self.size != [w, h] {
            self.size = [w, h];
            self.fb = vec![bg; w * h];
            self.old = vec![0; (cols * rows) as usize];
            self.stale = true;
        }
        self.new.clear();
        self.new.resize((cols * rows) as usize, 1);
        // 1er passage : empreinte de chaque tuile
        const K: u64 = 0x9e3779b97f4a7c15;
        let pair = |a: f32, b: f32| a.to_bits() as u64 | (b.to_bits() as u64) << 32;
        for p in prims {
            let Primitive::Mesh(mesh) = &p.primitive else { continue };
            let Some(clip) = clip_pixels(p, ppp, w, h) else { continue };
            self.points.clear();
            self.points.extend(mesh.vertices.iter().map(|q| {
                let a = pair(q.pos.x, q.pos.y).wrapping_mul(K);
                let b = (a.rotate_left(29) ^ pair(q.uv.x, q.uv.y)).wrapping_mul(K);
                (b.rotate_left(29) ^ u32::from_le_bytes(q.color.to_array()) as u64).wrapping_mul(K)
            }));
            let texture = match mesh.texture_id { TextureId::Managed(n) => n, TextureId::User(n) => !n };
            let seed = (texture ^ (clip[0] as u64) << 48 ^ (clip[1] as u64) << 32 ^ (clip[2] as u64) << 16 ^ clip[3] as u64).wrapping_mul(K);
            for t in mesh.indices.chunks_exact(3) {
                let i = [t[0] as usize, t[1] as usize, t[2] as usize];
                let Some(area) = bounds([&mesh.vertices[i[0]], &mesh.vertices[i[1]], &mesh.vertices[i[2]]], ppp, clip) else { continue };
                let hash = seed ^ self.points[i[0]] ^ self.points[i[1]].rotate_left(21) ^ self.points[i[2]].rotate_left(42);
                for ty in area[1] / TILE..=(area[3] - 1) / TILE {
                    for tx in area[0] / TILE..=(area[2] - 1) / TILE {
                        let t = &mut self.new[(ty * cols + tx) as usize];
                        *t = (t.rotate_left(7) ^ hash).wrapping_mul(K);
                    }
                }
            }
        }
        let dirty: Vec<bool> = self.new.iter().zip(&self.old).map(|(a, b)| self.stale || a != b).collect();
        std::mem::swap(&mut self.old, &mut self.new);
        self.stale = false;
        let mut changed: Vec<[usize; 4]> = Vec::new();
        for (i, _) in dirty.iter().enumerate().filter(|d| *d.1) {
            let (x0, y0) = ((i as i32 % cols) * TILE, (i as i32 / cols) * TILE);
            let tile = [x0 as usize, y0 as usize, ((x0 + TILE) as usize).min(w), ((y0 + TILE) as usize).min(h)];
            for y in tile[1]..tile[3] { self.fb[y * w + tile[0]..y * w + tile[2]].fill(bg); }
            // Les tuiles voisines d'une même ligne sont recopiées d'un seul coup
            match changed.last_mut() {
                Some(last) if last[1] == tile[1] && last[2] == tile[0] => last[2] = tile[2],
                _ => changed.push(tile),
            }
        }
        if changed.is_empty() { return changed; }
        // 2e passage : dessin, limité aux tuiles modifiées
        for p in prims {
            let Primitive::Mesh(mesh) = &p.primitive else { continue };
            let Some(clip) = clip_pixels(p, ppp, w, h) else { continue };
            let Some(texture) = self.textures.get(&mesh.texture_id) else { continue };
            for t in mesh.indices.chunks_exact(3) {
                let v = [&mesh.vertices[t[0] as usize], &mesh.vertices[t[1] as usize], &mesh.vertices[t[2] as usize]];
                let Some(area) = bounds(v, ppp, clip) else { continue };
                for ty in area[1] / TILE..=(area[3] - 1) / TILE {
                    for tx in area[0] / TILE..=(area[2] - 1) / TILE {
                        if !dirty[(ty * cols + tx) as usize] { continue; }
                        let part = [area[0].max(tx * TILE), area[1].max(ty * TILE), area[2].min((tx + 1) * TILE), area[3].min((ty + 1) * TILE)];
                        triangle(&mut self.fb, w, texture, v, ppp, part);
                    }
                }
            }
        }
        changed
    }
}

// Arrondis sans appel à la bibliothèque mathématique, plus rapides
fn down(x: f32) -> i32 { let i = x as i32; i - (x < i as f32) as i32 }
fn up(x: f32) -> i32 { let i = x as i32; i + (x > i as f32) as i32 }

fn clip_pixels(p: &ClippedPrimitive, ppp: f32, w: usize, h: usize) -> Option<[i32; 4]> {
    let c = p.clip_rect;
    let clip = [down(c.min.x * ppp + 0.5).max(0), down(c.min.y * ppp + 0.5).max(0),
                down(c.max.x * ppp + 0.5).min(w as i32), down(c.max.y * ppp + 0.5).min(h as i32)];
    (clip[0] < clip[2] && clip[1] < clip[3]).then_some(clip)
}
/// Rectangle en pixels [x0, y0, x1, y1] d'un triangle, s'il est visible
#[inline]
fn bounds(v: [&Vertex; 3], ppp: f32, clip: [i32; 4]) -> Option<[i32; 4]> {
    let low = |a: f32, b: f32| if a < b { a } else { b };
    let high = |a: f32, b: f32| if a > b { a } else { b };
    let area = [clip[0].max(down(low(v[0].pos.x, low(v[1].pos.x, v[2].pos.x)) * ppp)), clip[1].max(down(low(v[0].pos.y, low(v[1].pos.y, v[2].pos.y)) * ppp)),
                clip[2].min(up(high(v[0].pos.x, high(v[1].pos.x, v[2].pos.x)) * ppp)), clip[3].min(up(high(v[0].pos.y, high(v[1].pos.y, v[2].pos.y)) * ppp))];
    (area[0] < area[2] && area[1] < area[3]).then_some(area)
}

#[inline]
fn mul(a: u32, b: u32) -> u32 { let x = a * b + 128; (x + (x >> 8)) >> 8 }
/// Mélange d'une couleur prémultipliée sur le fond
#[inline]
fn over(s: [u32; 4], d: u32) -> u32 {
    let k = 255 - s[3];
    let r = (s[0] + mul((d >> 16) & 255, k)).min(255);
    let g = (s[1] + mul((d >> 8) & 255, k)).min(255);
    let b = (s[2] + mul(d & 255, k)).min(255);
    (r << 16) | (g << 8) | b
}
fn texel(t: &Texture, u: f32, v: f32) -> [u32; 4] {
    match &t.px {
        // Police : le pixel le plus proche, les lettres sont déjà alignées sur l'écran
        Pixels::Alpha(a) => {
            let x = ((u * t.w as f32) as usize).min(t.w - 1);
            let y = ((v * t.h as f32) as usize).min(t.h - 1);
            [a[y * t.w + x] as u32; 4]
        }
        // Images : lissage entre les 4 pixels voisins
        Pixels::Color(c) => {
            let c = &c.pixels;
            let fx = (u * t.w as f32 - 0.5).clamp(0.0, (t.w - 1) as f32);
            let fy = (v * t.h as f32 - 0.5).clamp(0.0, (t.h - 1) as f32);
            let (x, y) = (fx as usize, fy as usize);
            let (x2, y2) = ((x + 1).min(t.w - 1), (y + 1).min(t.h - 1));
            let (kx, ky) = (fx - x as f32, fy - y as f32);
            let (a, b, d, e) = (c[y * t.w + x].to_array(), c[y * t.w + x2].to_array(), c[y2 * t.w + x].to_array(), c[y2 * t.w + x2].to_array());
            std::array::from_fn(|i| {
                let top = a[i] as f32 + (b[i] as f32 - a[i] as f32) * kx;
                let low = d[i] as f32 + (e[i] as f32 - d[i] as f32) * kx;
                (top + (low - top) * ky + 0.5) as u32
            })
        }
    }
}

/// Un triangle, ligne par ligne, en virgule fixe (1/16 de pixel)
fn triangle(fb: &mut [u32], width: usize, texture: &Texture, mut v: [&Vertex; 3], ppp: f32, clip: [i32; 4]) {
    let fix = |q: &Vertex| (down(q.pos.x * ppp * 16.0 + 0.5) as i64, down(q.pos.y * ppp * 16.0 + 0.5) as i64);
    let (a, mut b, mut c) = (fix(v[0]), fix(v[1]), fix(v[2]));
    let mut area = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    if area == 0 { return; }
    if area < 0 { std::mem::swap(&mut b, &mut c); v.swap(1, 2); area = -area; }
    // Chaque bord : A·x + B·y + C ≥ 0. Règle « haut-gauche » pour ne jamais peindre deux fois un pixel.
    let edge = |p: (i64, i64), q: (i64, i64)| {
        let (ea, eb) = (p.1 - q.1, q.0 - p.0);
        let top_left = (p.1 == q.1 && q.0 > p.0) || q.1 < p.1;
        (ea, eb, -(ea * p.0 + eb * p.1) - (!top_left) as i64)
    };
    let edges = [edge(a, b), edge(b, c), edge(c, a)];
    let same_uv = v[0].uv == v[1].uv && v[1].uv == v[2].uv;
    let same_color = v[0].color == v[1].color && v[1].color == v[2].color;
    let flat_texel = texel(texture, v[0].uv.x, v[0].uv.y);
    let flat_color = v[0].color.to_array().map(|x| x as u32);
    let opaque = v.iter().all(|q| q.color.a() == 255);
    let tint = |col: [u32; 4], t: [u32; 4]| -> [u32; 4] { std::array::from_fn(|i| mul(col[i], t[i])) };
    // Pentes des couleurs et des coordonnées de texture, par pixel
    let (x0, y0) = (a.0 as f32 / 16.0, a.1 as f32 / 16.0);
    let (x1, y1, x2, y2) = (b.0 as f32 / 16.0 - x0, b.1 as f32 / 16.0 - y0, c.0 as f32 / 16.0 - x0, c.1 as f32 / 16.0 - y0);
    let inv = 256.0 / area as f32;
    let values = |q: &Vertex| { let k = q.color.to_array(); [k[0] as f32, k[1] as f32, k[2] as f32, k[3] as f32, q.uv.x, q.uv.y] };
    let (p0, p1, p2) = (values(v[0]), values(v[1]), values(v[2]));
    let dx: [f32; 6] = std::array::from_fn(|i| ((p1[i] - p0[i]) * y2 - (p2[i] - p0[i]) * y1) * inv);
    let dy: [f32; 6] = std::array::from_fn(|i| ((p2[i] - p0[i]) * x1 - (p1[i] - p0[i]) * x2) * inv);
    for py in clip[1]..clip[3] {
        let y = py as i64 * 16 + 8;
        let (mut lo, mut hi) = (clip[0] as i64, clip[2] as i64 - 1);
        for &(ea, eb, ec) in &edges {
            let k = ea * 8 + eb * y + ec;
            if ea > 0 { lo = lo.max((-k + ea * 16 - 1).div_euclid(ea * 16)); }
            else if ea < 0 { hi = hi.min(k.div_euclid(-ea * 16)); }
            else if k < 0 { hi = -1; }
        }
        if lo > hi { continue; }
        let line = &mut fb[py as usize * width + lo as usize..py as usize * width + hi as usize + 1];
        if same_uv && same_color {
            let s = tint(flat_color, flat_texel);
            if s[3] == 255 { line.fill((s[0] << 16) | (s[1] << 8) | s[2]); }
            else if s != [0; 4] { for px in line { *px = over(s, *px); } }
            continue;
        }
        let (fx, fy) = (lo as f32 + 0.5 - x0, py as f32 + 0.5 - y0);
        let mut cur: [f32; 6] = std::array::from_fn(|i| p0[i] + dx[i] * fx + dy[i] * fy);
        // Dégradés (fond, cartes, halos) : pas d'image, les couleurs avancent en entiers, bien plus vite
        if same_uv && flat_texel == [255; 4] {
            let mut c: [i32; 4] = std::array::from_fn(|i| ((cur[i] + 0.5) * 65536.0) as i32);
            let step: [i32; 4] = std::array::from_fn(|i| (dx[i] * 65536.0) as i32);
            let byte = |v: i32| (v >> 16).clamp(0, 255) as u32;
            if opaque {
                for px in line { *px = (byte(c[0]) << 16) | (byte(c[1]) << 8) | byte(c[2]); for i in 0..3 { c[i] = c[i].wrapping_add(step[i]); } }
            } else {
                for px in line { *px = over([byte(c[0]), byte(c[1]), byte(c[2]), byte(c[3])], *px); for i in 0..4 { c[i] = c[i].wrapping_add(step[i]); } }
            }
            continue;
        }
        for px in line {
            let col = if same_color { flat_color } else { std::array::from_fn(|i| (cur[i] + 0.5).clamp(0.0, 255.0) as u32) };
            let t = if same_uv { flat_texel } else { texel(texture, cur[4], cur[5]) };
            if t[3] != 0 || t[0] != 0 {
                let s = tint(col, t);
                *px = over(s, *px);
            }
            for i in 0..6 { cur[i] += dx[i]; }
        }
    }
}
