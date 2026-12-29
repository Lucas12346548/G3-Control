//! La table en 3D : l'image éteinte, puis chaque lumière ajoutée dans sa couleur.
//! Les images ne sont décodées que tant que la page des lumières est affichée.
use crate::table_data::{Layout, ISO, TOP};
use egui::{Color32, ColorImage, TextureHandle, TextureOptions};

/// Taille des images fabriquées par le rendu 3D
const SRC: (usize, usize) = (1320, 1132);
/// Au-delà, l'image est agrandie à l'affichage : elle pèserait trop lourd
pub const MAX_WIDTH: usize = 1100;

#[derive(Clone, Copy, PartialEq)]
pub enum Light { Off, Color([u8; 3]), Rainbow }
/// Tout ce qui change l'image
#[derive(Clone, Copy, PartialEq)]
pub struct Look { pub lights: [Light; 14], pub bright: u8 }

/// La lumière d'une zone, en niveaux de gris, posée à sa place dans l'image
struct Pass { at: [usize; 2], size: [usize; 2], px: Vec<u8> }

pub struct Table {
    pub top: bool,
    pub width: usize,
    height: usize,
    base: Vec<u8>,
    passes: Vec<Pass>,
    look: Option<Look>,
    pub tex: Option<TextureHandle>,
}

pub fn layout(top: bool) -> &'static Layout { if top { &TOP } else { &ISO } }

fn decode(bytes: &[u8]) -> Option<(Vec<u8>, usize, usize)> {
    let mut d = jpeg_decoder::Decoder::new(bytes);
    let px = d.decode().ok()?;
    let info = d.info()?;
    Some((px, info.width as usize, info.height as usize))
}

/// Intervalle de pixels de l'image d'origine couvert par le pixel `i` après réduction
fn span(i: usize, from: usize, to: usize) -> (usize, usize) {
    let a = i * from / to;
    (a, (((i + 1) * from + to - 1) / to).max(a + 1))
}

/// Moyenne de `n` pixels à partir de leur somme, par une multiplication : bien plus rapide qu'une division
fn share(n: usize) -> impl Fn(u32) -> u8 {
    let part = (1u64 << 32).div_ceil(n.max(1) as u64);
    move |sum| ((sum as u64 * part) >> 32) as u8
}

impl Table {
    pub fn new(top: bool, width: usize) -> Option<Table> {
        let width = width.clamp(330, MAX_WIDTH);
        let height = width * SRC.1 / SRC.0;
        let l = layout(top);
        let (full, w, h) = decode(l.table)?;
        if (w, h) != SRC || full.len() != w * h * 3 { return None; }
        let mut base = vec![0u8; width * height * 3];
        // Les limites de chaque colonne sont calculées une fois, pas à chaque pixel
        let columns: Vec<(usize, usize)> = (0..width).map(|x| { let (a, b) = span(x, SRC.0, width); (a, b.min(w)) }).collect();
        for (y, line) in base.chunks_exact_mut(width * 3).enumerate() {
            let (y0, y1) = span(y, SRC.1, height);
            let y1 = y1.min(h);
            for (out, &(x0, x1)) in line.chunks_exact_mut(3).zip(&columns) {
                let mut sum = [0u32; 3];
                for sy in y0..y1 { for p in full[(sy * w + x0) * 3..(sy * w + x1) * 3].chunks_exact(3) { for c in 0..3 { sum[c] += p[c] as u32; } } }
                let part = share((y1 - y0) * (x1 - x0));
                for c in 0..3 { out[c] = part(sum[c]); }
            }
        }
        drop(full);
        let (atlas, aw, ah) = decode(l.lights)?;
        if atlas.len() != aw * ah { return None; }
        let passes = l.place.iter().map(|&p| {
            let [ax, ay, pw, ph, px, py] = p.map(|v| v as usize);
            let (dx0, dy0) = (px * width / SRC.0, py * height / SRC.1);
            let dx1 = (((px + pw) * width + SRC.0 - 1) / SRC.0).min(width);
            let dy1 = (((py + ph) * height + SRC.1 - 1) / SRC.1).min(height);
            let mut out = vec![0u8; (dx1 - dx0) * (dy1 - dy0)];
            // Hors de la zone découpée, la lumière est nulle
            let columns: Vec<(usize, usize, usize)> = (dx0..dx1).map(|x| { let (x0, x1) = span(x, SRC.0, width); (x0.max(px), x1.min(px + pw).max(x0.max(px)), x1 - x0) }).collect();
            for (y, line) in (dy0..dy1).zip(out.chunks_exact_mut((dx1 - dx0).max(1))) {
                let (y0, y1) = span(y, SRC.1, height);
                for (value, &(x0, x1, wide)) in line.iter_mut().zip(&columns) {
                    let mut sum = 0u32;
                    for sy in y0.max(py)..y1.min(py + ph) {
                        let from = (ay + sy - py) * aw + ax + x0 - px;
                        sum += atlas.get(from..from + (x1 - x0)).map_or(0, |row| row.iter().map(|&v| v as u32).sum());
                    }
                    *value = share((y1 - y0) * wide)(sum);
                }
            }
            Pass { at: [dx0, dy0], size: [dx1 - dx0, dy1 - dy0], px: out }
        }).collect();
        Some(Table { top, width, height, base, passes, look: None, tex: None })
    }

    fn compose(&self, look: &Look) -> ColorImage {
        // Écrit directement dans l'image finale : pas de copie intermédiaire en mémoire
        let mut pixels: Vec<Color32> = self.base.chunks_exact(3).map(|p| Color32::from_rgb(p[0], p[1], p[2])).collect();
        if look.bright > 0 {
            let power = 0.22 + 0.78 * (look.bright.min(100) as f32 / 100.0).powf(0.6);
            let (dim, add) = ((power * 0.85 * 256.0) as u32, (power * 256.0) as u32);
            for (pass, light) in self.passes.iter().zip(look.lights) {
                if light == Light::Off { continue; }
                let columns: Vec<[u32; 3]> = (0..pass.size[0]).map(|x| {
                    let c = match light { Light::Color(c) => c, _ => rainbow(x as f32 / pass.size[0].max(2) as f32) };
                    // un peu de blanc au cœur de la lumière
                    c.map(|v| v as u32 + 23)
                }).collect();
                for y in 0..pass.size[1] {
                    let row = &pass.px[y * pass.size[0]..(y + 1) * pass.size[0]];
                    let start = (pass.at[1] + y) * self.width + pass.at[0];
                    for ((pixel, &l), c) in pixels[start..start + pass.size[0]].iter_mut().zip(row).zip(&columns) {
                        if l == 0 { continue; }
                        let l = l as u32;
                        let mut out = pixel.to_array();
                        for i in 0..3 {
                            // la matière éclairée est d'abord assombrie, sinon la couleur vire au pastel
                            out[i] = ((out[i] as u32 * (65280 - dim * l) + add * l * c[i]) / 65280).min(255) as u8;
                        }
                        *pixel = Color32::from_rgb(out[0], out[1], out[2]);
                    }
                }
            }
        }
        ColorImage { size: [self.width, self.height], pixels }
    }

    /// Recompose l'image seulement quand quelque chose a changé
    pub fn update(&mut self, ctx: &egui::Context, look: Look) {
        if self.look == Some(look) { return; }
        self.look = Some(look);
        let image = self.compose(&look);
        match &mut self.tex {
            Some(t) => t.set(image, TextureOptions::LINEAR),
            None => self.tex = Some(ctx.load_texture("table", image, TextureOptions::LINEAR)),
        }
    }
}

fn rainbow(t: f32) -> [u8; 3] {
    const STOPS: [[u8; 3]; 6] = [[0x00, 0xF8, 0x7C], [0x00, 0x77, 0xFF], [0x7B, 0x5E, 0xFF], [0xFF, 0x2E, 0xE7], [0xFF, 0x30, 0x62], [0xFF, 0xA9, 0x59]];
    let p = t.clamp(0.0, 1.0) * 5.0;
    let i = (p as usize).min(4);
    let k = p - i as f32;
    std::array::from_fn(|c| (STOPS[i][c] as f32 + (STOPS[i + 1][c] as f32 - STOPS[i][c] as f32) * k) as u8)
}

/// Le point est-il dans le polygone ?
pub fn inside(p: &[[f32; 2]], x: f32, y: f32) -> bool {
    let mut c = false;
    let mut j = p.len().wrapping_sub(1);
    for i in 0..p.len() {
        if (p[i][1] > y) != (p[j][1] > y) && x < (p[j][0] - p[i][0]) * (y - p[i][1]) / (p[j][1] - p[i][1]) + p[i][0] { c = !c; }
        j = i;
    }
    c
}

/// Zone cliquée, en pixels de l'image affichée en 660 × 566. 0 : anneau, 1 à 3 : mix, 4 à 7 : mute, 8 et 9 : touches, 10 à 13 : pads.
pub fn hit(top: bool, x: f32, y: f32) -> Option<usize> {
    let l = layout(top);
    if let Some(i) = (1..14).find(|&i| inside(l.zones[i], x, y)) { return Some(i); }
    // le bord du boîtier compte aussi comme l'anneau
    let n = l.ring_top.len().max(1) as f32;
    let (cx, cy) = l.ring_top.iter().fold((0.0, 0.0), |a, q| (a.0 + q[0] / n, a.1 + q[1] / n));
    let panel: Vec<[f32; 2]> = l.ring_top.iter().map(|q| [cx + (q[0] - cx) * 0.93, cy + (q[1] - cy) * 0.91]).collect();
    (inside(l.ring_out, x, y) && !inside(&panel, x, y)).then_some(0)
}
