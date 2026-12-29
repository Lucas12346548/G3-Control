//! Dessin de l'interface par le processeur. Aucun pilote graphique n'est chargé.
//! L'écran est découpé en tuiles : seules les tuiles dont le contenu a changé sont redessinées.
use egui::epaint::{ClippedPrimitive, ImageData, Primitive, Vertex};
use egui::{Color32, ColorImage, TextureId, TexturesDelta};
use std::{collections::HashMap, sync::{Arc, Mutex}, time::Instant};

const TILE: i32 = 64;
/// Hauteur d'une bande de l'écran confiée à un cœur du processeur
const BAND: usize = 2 * TILE as usize;
/// À partir de cette surface redessinée, en pixels, plusieurs cœurs se partagent le travail.
/// En dessous, les réveiller coûterait plus que le dessin.
const SHARED: usize = 1_200_000;

/// Découpe `lines` (des lignes de `width` pixels) en bandes, que plusieurs cœurs se partagent.
/// `job` reçoit le numéro de la première ligne de sa bande et la bande.
fn bands(lines: &mut [u32], width: usize, pixels: usize, job: impl Fn(usize, &mut [u32]) + Sync) {
    let cores = if pixels < SHARED { 1 } else { std::thread::available_parallelism().map_or(1, |n| n.get()).min(4) };
    if cores == 1 { return job(0, lines); }
    let queue = Mutex::new(lines.chunks_mut(width * BAND).enumerate());
    let work = || loop {
        // Le verrou est rendu avant de dessiner
        let next = queue.lock().unwrap().next();
        let Some((i, band)) = next else { break };
        job(i * BAND, band);
    };
    std::thread::scope(|s| {
        // Un fil refusé par Windows : les autres font sa part
        for _ in 1..cores { let _ = std::thread::Builder::new().stack_size(128 * 1024).spawn_scoped(s, work); }
        work();
    });
}
/// Le fond est gardé 4 fois plus petit en largeur et en hauteur (16 fois moins de mémoire).
/// Ses dégradés sont si doux que l'agrandissement ne se voit pas.
const BACK: usize = 4;
/// Durée d'un passage d'une page à l'autre, en secondes
const SLIDE: f32 = 0.34;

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
    /// Le fond, dessiné une seule fois en petit : les tuiles modifiées l'agrandissent au lieu de le recalculer
    back: Vec<u32>,
    back_key: u64,
    slide: Option<Slide>,
    bg: u32,
}

/// Passage d'une page à l'autre : deux images déjà dessinées sont mélangées, rien n'est recalculé
struct Slide {
    rect: [usize; 4],
    /// Chemin de la nouvelle page, en pixels, avant d'arriver à sa place
    shift: (f32, f32),
    card: bool,
    start: Option<Instant>,
    /// La page qui s'en va, puis la nouvelle : pendant le passage, `fb` montre leur mélange
    old: Vec<u32>,
    new: Vec<u32>,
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
    pub fn release(&mut self) { self.fb = Vec::new(); self.size = [0, 0]; self.old = Vec::new(); self.new = Vec::new(); self.points = Vec::new(); self.back = Vec::new(); self.back_key = 0; self.slide = None; }

    pub fn sliding(&self) -> bool { self.slide.is_some() }

    /// À appeler avant `paint` : garde ce qui est à l'écran dans `rect` pour le faire sortir
    pub fn slide(&mut self, rect: [usize; 4], shift: (f32, f32), card: bool, now: Instant) {
        let [w, h] = self.size;
        let [mut x0, mut y0, mut x1, mut y1] = [rect[0].min(w), rect[1].min(h), rect[2].min(w), rect[3].min(h)];
        if x0 >= x1 || y0 >= y1 { return; }
        // Un passage déjà en cours : on repart de ce qu'on voit, sans saut, et sur les deux zones
        // pour qu'aucun morceau de l'ancienne image ne reste à l'écran
        let mut card = card;
        if let Some(before) = &self.slide {
            let r = before.rect;
            (x0, y0, x1, y1, card) = (x0.min(r[0]), y0.min(r[1]), x1.max(r[2]), y1.max(r[3]), card && before.card);
            self.compose(now, &[]);
        }
        let mut old = Vec::new();
        copy(&mut old, &self.fb, w, [x0, y0, x1, y1]);
        self.restore();
        self.slide = Some(Slide { rect: [x0, y0, x1, y1], shift, card, start: None, old, new: Vec::new() });
    }

    /// Après `paint`, avec les zones qu'il vient de redessiner : écrit le mélange dans l'image
    /// et retourne la zone à montrer
    pub fn compose(&mut self, now: Instant, changed: &[[usize; 4]]) -> Option<[usize; 4]> {
        let w = self.size[0];
        let slide = self.slide.as_mut()?;
        // Le départ est la première image montrée : un dessin long avant elle ne mange pas l'animation
        let t = slide.start.map_or(0.0, |s| now.saturating_duration_since(s).as_secs_f32() / SLIDE);
        slide.start.get_or_insert(now);
        let rect = slide.rect;
        let [x0, y0, x1, y1] = rect;
        // La nouvelle page est gardée de côté une fois, puis seul ce qui a été redessiné est repris
        if slide.new.is_empty() {
            copy(&mut slide.new, &self.fb, w, rect);
        } else {
            for c in changed {
                let (a, b) = (c[0].max(x0), c[2].min(x1));
                if a >= b { continue; }
                for y in c[1].max(y0)..c[3].min(y1) {
                    slide.new[(y - y0) * (x1 - x0) + a - x0..][..b - a].copy_from_slice(&self.fb[y * w + a..y * w + b]);
                }
            }
        }
        if t >= 1.0 {
            self.restore();
            self.slide = None;
            return Some(rect);
        }
        self.mix(t);
        Some(rect)
    }

    /// Remet la nouvelle page dans l'image, à la place du mélange
    fn restore(&mut self) {
        let w = self.size[0];
        let Some(slide) = self.slide.as_ref().filter(|s| !s.new.is_empty()) else { return };
        let [x0, y0, x1, _] = slide.rect;
        for (row, line) in slide.new.chunks_exact(x1 - x0).enumerate() { self.fb[(y0 + row) * w + x0..][..line.len()].copy_from_slice(line); }
    }

    /// L'image à l'instant `t` (de 0 à 1) : la page sortante s'efface en glissant,
    /// la nouvelle arrive de l'autre côté et apparaît du haut vers le bas, sur le fond qui ne bouge pas.
    fn mix(&mut self, t: f32) {
        let [w, h] = self.size;
        let Some(slide) = self.slide.as_mut() else { return };
        let [x0, y0, x1, y1] = slide.rect;
        let (width, height) = (x1 - x0, y1 - y0);
        if slide.old.len() != width * height || slide.new.len() != width * height { return; }
        let smooth = |v: f32| { let v = v.clamp(0.0, 1.0); v * v * (3.0 - 2.0 * v) };
        let left = (1.0 - t).powi(4);
        let (nx, ny) = ((slide.shift.0 * left).round() as isize, (slide.shift.1 * left).round() as isize);
        let (ox, oy) = ((-0.6 * slide.shift.0 * t * t).round() as isize, (-0.6 * slide.shift.1 * t * t).round() as isize);
        let gone = 1.0 - smooth(t / 0.36);
        let (bw, bh) = ((w / BACK).max(1), (h / BACK).max(1));
        let old_weight = (256.0 * gone) as u32;
        let (back, bg) = (&self.back, self.bg);
        let (card, before, after) = (slide.card, &slide.old, &slide.new);
        bands(&mut self.fb[y0 * w..y1 * w], w, width * height, |first, lines| {
            let mut base = vec![bg; width];
            // Ligne du petit fond déjà agrandie : elle sert pour `BACK` lignes d'écran de suite
            let mut enlarged = usize::MAX;
            for (row, screen) in (first..).zip(lines.chunks_exact_mut(w)) {
                let y = y0 + row;
                // Dans un panneau, on garde sa couleur (prise sur son bord, où rien n'est écrit) : il ne clignote pas
                if card { base.fill(after[row * width + 3.min(width - 1)]); }
                else if back.len() == bw * bh {
                    let line = (y / BACK).min(bh - 1);
                    if line != enlarged { enlarged = line; enlarge_from(&mut base, &back[line * bw..][..bw], x0); }
                }
                // Poids sur 256 : l'ancienne page posée sur le fond, puis la nouvelle par-dessus
                let new_weight = (256.0 * smooth((t - 0.12 - 0.18 * row as f32 / height as f32) / 0.55)) as u32;
                let out = &mut screen[x0..][..width];
                out.copy_from_slice(&base);
                // Partie de la ligne où une page déplacée tombe encore dans la zone
                let span = |dx: isize, dy: isize| -> Option<(usize, std::ops::Range<usize>)> {
                    let from = row as isize - dy;
                    if from < 0 || from >= height as isize || dx.unsigned_abs() >= width { return None; }
                    let at = from as usize * width;
                    Some(if dx >= 0 { (dx as usize, at..at + width - dx as usize) } else { (0, at + (-dx) as usize..at + width) })
                };
                if old_weight > 0 {
                    if let Some((at, from)) = span(ox, oy) { blend_line(&mut out[at..], &before[from], old_weight); }
                }
                if new_weight > 0 {
                    if let Some((at, from)) = span(nx, ny) { blend_line(&mut out[at..], &after[from], new_weight); }
                }
            }
        });
    }

    /// Prépare le fond. Rien n'est recalculé tant que la taille et les couleurs sont les mêmes.
    pub fn set_back(&mut self, prims: &[ClippedPrimitive], ppp: f32, w: usize, h: usize, background: Color32) {
        if prims.is_empty() {
            if !self.back.is_empty() { self.back = Vec::new(); self.back_key = 0; self.stale = true; }
            return;
        }
        let mut key = 0xcbf2_9ce4_8422_2325u64;
        let mut mix = |v: u64| key = (key ^ v).wrapping_mul(0x100_0000_01b3);
        mix(w as u64);
        mix(h as u64);
        mix(u32::from_le_bytes(background.to_array()) as u64);
        for p in prims {
            let Primitive::Mesh(mesh) = &p.primitive else { continue };
            for q in &mesh.vertices { mix(q.pos.x.to_bits() as u64 | (q.pos.y.to_bits() as u64) << 32); mix(u32::from_le_bytes(q.color.to_array()) as u64); }
        }
        let (bw, bh) = ((w / BACK).max(1), (h / BACK).max(1));
        if key == self.back_key && self.back.len() == bw * bh { return; }
        self.back_key = key;
        self.back.clear();
        self.back.resize(bw * bh, u32::from_be_bytes([0, background.r(), background.g(), background.b()]));
        let ppp = ppp / BACK as f32;
        for p in prims {
            let Primitive::Mesh(mesh) = &p.primitive else { continue };
            let Some(clip) = clip_pixels(p, ppp, bw, bh) else { continue };
            let Some(texture) = self.textures.get(&mesh.texture_id) else { continue };
            for t in mesh.indices.chunks_exact(3) {
                let v = [&mesh.vertices[t[0] as usize], &mesh.vertices[t[1] as usize], &mesh.vertices[t[2] as usize]];
                if let Some(area) = bounds(v, ppp, clip) { triangle(&mut self.back, 0, bw, texture, v, ppp, area); }
            }
        }
        self.stale = true;
    }

    /// Retourne les rectangles [x0, y0, x1, y1] redessinés
    pub fn paint(&mut self, prims: &[ClippedPrimitive], ppp: f32, w: usize, h: usize, background: Color32) -> Vec<[usize; 4]> {
        let bg = u32::from_be_bytes([0, background.r(), background.g(), background.b()]);
        self.bg = bg;
        let (cols, rows) = ((w as i32 + TILE - 1) / TILE, (h as i32 + TILE - 1) / TILE);
        if self.size != [w, h] {
            self.size = [w, h];
            self.fb = vec![bg; w * h];
            self.old = vec![0; (cols * rows) as usize];
            self.stale = true;
            self.slide = None;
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
        let mut pixels = 0;
        for (i, _) in dirty.iter().enumerate().filter(|d| *d.1) {
            let tile = tile_at(i, cols, w, h);
            pixels += (tile[2] - tile[0]) * (tile[3] - tile[1]);
            // Les tuiles voisines d'une même ligne sont recopiées d'un seul coup
            match changed.last_mut() {
                Some(last) if last[1] == tile[1] && last[2] == tile[0] => last[2] = tile[2],
                _ => changed.push(tile),
            }
        }
        if changed.is_empty() { return changed; }
        // 2e passage : dessin, limité aux tuiles modifiées
        let (textures, back) = (&self.textures, &self.back);
        let (bw, bh) = ((w / BACK).max(1), (h / BACK).max(1));
        bands(&mut self.fb, w, pixels, |start, fb| {
            let end = start + fb.len() / w;
            // D'abord le fond des tuiles à refaire
            for i in (start / TILE as usize) * cols as usize..(end.div_ceil(TILE as usize)) * cols as usize {
                if !dirty[i] { continue; }
                let tile = tile_at(i, cols, w, h);
                for y in tile[1]..tile[3] {
                    let line = &mut fb[(y - start) * w..][tile[0]..tile[2]];
                    if back.len() == bw * bh { enlarge(line, &back[(y / BACK).min(bh - 1) * bw..][..bw], tile[0] / BACK); } else { line.fill(bg); }
                }
            }
            for p in prims {
                let Primitive::Mesh(mesh) = &p.primitive else { continue };
                let Some(mut clip) = clip_pixels(p, ppp, w, h) else { continue };
                (clip[1], clip[3]) = (clip[1].max(start as i32), clip[3].min(end as i32));
                if clip[1] >= clip[3] { continue; }
                let Some(texture) = textures.get(&mesh.texture_id) else { continue };
                for t in mesh.indices.chunks_exact(3) {
                    let v = [&mesh.vertices[t[0] as usize], &mesh.vertices[t[1] as usize], &mesh.vertices[t[2] as usize]];
                    let Some(area) = bounds(v, ppp, clip) else { continue };
                    // Les tuiles à refaire qui se suivent sont tracées d'un seul coup : le triangle n'est préparé qu'une fois
                    let (first, last) = (area[0] / TILE, (area[2] - 1) / TILE);
                    let (top, bottom) = (area[1] / TILE, (area[3] - 1) / TILE);
                    let row = |ty: i32| &dirty[(ty * cols + first) as usize..=(ty * cols + last) as usize];
                    let mut draw = |area| triangle(fb, start as i32, w, texture, v, ppp, area);
                    if (top..=bottom).all(|ty| row(ty).iter().all(|d| *d)) { draw(area); continue; }
                    for ty in top..=bottom {
                        let mut tx = first;
                        for run in row(ty).chunk_by(|a, b| a == b) {
                            let end = tx + run.len() as i32;
                            if run[0] { draw([area[0].max(tx * TILE), area[1].max(ty * TILE), area[2].min(end * TILE), area[3].min((ty + 1) * TILE)]); }
                            tx = end;
                        }
                    }
                }
            }
        });
        changed
    }
}

/// Rectangle [x0, y0, x1, y1] de la tuile `i`
fn tile_at(i: usize, cols: i32, w: usize, h: usize) -> [usize; 4] {
    let (x0, y0) = ((i as i32 % cols) * TILE, (i as i32 / cols) * TILE);
    [x0 as usize, y0 as usize, ((x0 + TILE) as usize).min(w), ((y0 + TILE) as usize).min(h)]
}

/// Une ligne du fond agrandie : chaque pixel gardé en couvre `BACK`. `from` est le premier pixel gardé.
fn enlarge(line: &mut [u32], small: &[u32], from: usize) {
    for (i, part) in line.chunks_mut(BACK).enumerate() { part.fill(small[(from + i).min(small.len() - 1)]); }
}
/// La même chose à partir d'une colonne qui n'est pas un multiple de `BACK`
fn enlarge_from(line: &mut [u32], small: &[u32], x: usize) {
    let head = ((BACK - x % BACK) % BACK).min(line.len());
    line[..head].fill(small[(x / BACK).min(small.len() - 1)]);
    enlarge(&mut line[head..], small, (x + head) / BACK);
}
/// Recopie la zone dans `out`, sans réserver de mémoire à chaque image
fn copy(out: &mut Vec<u32>, fb: &[u32], w: usize, [x0, y0, x1, y1]: [usize; 4]) {
    out.clear();
    out.reserve_exact((x1 - x0) * (y1 - y0));
    for y in y0..y1 { out.extend_from_slice(&fb[y * w + x0..y * w + x1]); }
}
/// `over` posé sur `under` avec un poids de 0 à 256
#[inline]
fn blend(under: u32, over: u32, weight: u32) -> u32 {
    let rest = 256 - weight;
    let rb = ((under & 0xff00ff) * rest + (over & 0xff00ff) * weight) >> 8;
    let g = ((under & 0x00ff00) * rest + (over & 0x00ff00) * weight) >> 8;
    (rb & 0xff00ff) | (g & 0x00ff00)
}

/// `blend` sur toute une ligne, quatre pixels à la fois : même résultat au bit près
fn blend_line(under: &mut [u32], over: &[u32], weight: u32) {
    let n = under.len().min(over.len());
    let (under, over) = (&mut under[..n], &over[..n]);
    if weight >= 256 { under.copy_from_slice(over); return; }
    let mut done = 0;
    #[cfg(target_arch = "x86_64")]
    // SSE2 fait partie de tout processeur 64 bits ; chaque accès reste dans les deux tranches
    unsafe {
        use std::arch::x86_64::*;
        let zero = _mm_setzero_si128();
        let (keep, take) = (_mm_set1_epi16((256 - weight) as i16), _mm_set1_epi16(weight as i16));
        // Sans l'octet de poids fort, comme `blend`
        let rgb = _mm_set1_epi32(0x00ff_ffff);
        // Deux couleurs sur 8 bits par canal : 255 × 256 tient dans 16 bits
        let mix = |a: __m128i, b: __m128i| _mm_srli_epi16(_mm_add_epi16(_mm_mullo_epi16(a, keep), _mm_mullo_epi16(b, take)), 8);
        while done + 4 <= n {
            let at = under.as_mut_ptr().add(done) as *mut __m128i;
            let a = _mm_loadu_si128(at);
            let b = _mm_loadu_si128(over.as_ptr().add(done) as *const __m128i);
            let low = mix(_mm_unpacklo_epi8(a, zero), _mm_unpacklo_epi8(b, zero));
            let high = mix(_mm_unpackhi_epi8(a, zero), _mm_unpackhi_epi8(b, zero));
            _mm_storeu_si128(at, _mm_and_si128(_mm_packus_epi16(low, high), rgb));
            done += 4;
        }
    }
    for (o, &p) in under[done..].iter_mut().zip(&over[done..]) { *o = blend(*o, p, weight); }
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
/// Même résultat que `over` pour un voile d'une seule couleur : rouge et bleu sont calculés ensemble.
/// La couleur étant prémultipliée, aucune somme ne peut dépasser 255.
#[inline]
fn veil(line: &mut [u32], s: [u32; 4]) {
    let (k, add) = (255 - s[3], (s[0] << 16) | (s[1] << 8) | s[2]);
    for px in line {
        let rb = (*px & 0x00ff_00ff) * k + 0x0080_0080;
        let rb = ((rb + ((rb >> 8) & 0x00ff_00ff)) >> 8) & 0x00ff_00ff;
        let g = (*px & 0x0000_ff00) * k + 0x0000_8000;
        let g = ((g + ((g >> 8) & 0x00ff_ff00)) >> 8) & 0x0000_ff00;
        *px = add + (rb | g);
    }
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

/// Limite d'un bord sur la ligne en cours. D'une ligne à la suivante, elle avance par additions seules :
/// une division par bord et par ligne coûtait plus cher que le dessin des triangles fins (halos, contours).
struct Edge { side: i64, at: i64, rest: i64, step: i64, more: i64, width: i64 }
impl Edge {
    #[inline]
    fn new((ea, eb, ec): (i64, i64, i64), top: i32) -> Edge {
        let k = ea * 8 + eb * (top as i64 * 16 + 8) + ec;
        // Bord plat : seul le signe compte
        if ea == 0 { return Edge { side: 0, at: k, rest: 0, step: eb * 16, more: 0, width: 1 }; }
        let width = ea.abs() * 16;
        // Bord de gauche : arrondi vers le haut de -k ; bord de droite : arrondi vers le bas de k
        let (value, change) = if ea > 0 { (width - 1 - k, -eb * 16) } else { (k, eb * 16) };
        Edge { side: ea.signum(), at: value.div_euclid(width), rest: value.rem_euclid(width), step: change.div_euclid(width), more: change.rem_euclid(width), width }
    }
    #[inline]
    fn down(&mut self) {
        self.at += self.step;
        self.rest += self.more;
        if self.rest >= self.width { self.rest -= self.width; self.at += 1; }
    }
}

/// Un triangle, ligne par ligne, en virgule fixe (1/16 de pixel)
/// `fb` commence à la ligne `origin` de l'écran
fn triangle(fb: &mut [u32], origin: i32, width: usize, texture: &Texture, mut v: [&Vertex; 3], ppp: f32, clip: [i32; 4]) {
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
    // Pentes des couleurs et des coordonnées de texture, par pixel
    let (x0, y0) = (a.0 as f32 / 16.0, a.1 as f32 / 16.0);
    let (x1, y1, x2, y2) = (b.0 as f32 / 16.0 - x0, b.1 as f32 / 16.0 - y0, c.0 as f32 / 16.0 - x0, c.1 as f32 / 16.0 - y0);
    let inv = 256.0 / area as f32;
    let values = |q: &Vertex| { let k = q.color.to_array(); [k[0] as f32, k[1] as f32, k[2] as f32, k[3] as f32, q.uv.x, q.uv.y] };
    let (p0, p1, p2) = (values(v[0]), values(v[1]), values(v[2]));
    let dx: [f32; 6] = std::array::from_fn(|i| ((p1[i] - p0[i]) * y2 - (p2[i] - p0[i]) * y1) * inv);
    let dy: [f32; 6] = std::array::from_fn(|i| ((p2[i] - p0[i]) * x1 - (p1[i] - p0[i]) * x2) * inv);
    let mut walk: [Edge; 3] = std::array::from_fn(|i| Edge::new(edges[i], clip[1]));
    for py in clip[1]..clip[3] {
        let (mut lo, mut hi) = (clip[0] as i64, clip[2] as i64 - 1);
        for e in &mut walk {
            if e.side > 0 { lo = lo.max(e.at); } else if e.side < 0 { hi = hi.min(e.at); } else if e.at < 0 { hi = -1; }
            e.down();
        }
        if lo > hi { continue; }
        let at = (py - origin) as usize * width;
        let line = &mut fb[at + lo as usize..at + hi as usize + 1];
        if same_uv && same_color {
            let s = tint(flat_color, flat_texel);
            if s[3] == 255 { line.fill((s[0] << 16) | (s[1] << 8) | s[2]); }
            else if s[0] <= s[3] && s[1] <= s[3] && s[2] <= s[3] { if s[3] != 0 { veil(line, s); } }
            else { for px in line { *px = over(s, *px); } }
            continue;
        }
        let (fx, fy) = (lo as f32 + 0.5 - x0, py as f32 + 0.5 - y0);
        let mut cur: [f32; 6] = std::array::from_fn(|i| p0[i] + dx[i] * fx + dy[i] * fy);
        // Dégradés (fond, cartes, halos) : pas d'image, les couleurs avancent en entiers, bien plus vite
        if same_uv && flat_texel == [255; 4] {
            let mut c: [i32; 4] = std::array::from_fn(|i| ((cur[i] + 0.5) * 65536.0) as i32);
            let step: [i32; 4] = std::array::from_fn(|i| (dx[i] * 65536.0) as i32);
            let byte = |v: i32| (v >> 16).clamp(0, 255) as u32;
            // Dégradé de haut en bas : sur une ligne la couleur ne change pas d'un niveau, on la remplit d'un coup
            if opaque && (0..3).all(|i| (step[i] as i64 * line.len() as i64).abs() < 2 << 16) {
                let mid = |i: usize| byte(c[i] + step[i] * (line.len() as i32 / 2));
                line.fill((mid(0) << 16) | (mid(1) << 8) | mid(2));
            } else if opaque {
                for px in line { *px = (byte(c[0]) << 16) | (byte(c[1]) << 8) | byte(c[2]); for i in 0..3 { c[i] = c[i].wrapping_add(step[i]); } }
            } else {
                for px in line { *px = over([byte(c[0]), byte(c[1]), byte(c[2]), byte(c[3])], *px); for i in 0..4 { c[i] = c[i].wrapping_add(step[i]); } }
            }
            continue;
        }
        // Lettres et images droites : sur une ligne de l'écran, on reste sur la même ligne de l'image
        if same_color && !same_uv && dx[5].abs() * (texture.h as f32) < 1e-3 {
            match &texture.px {
                Pixels::Alpha(a) => letters(line, &a[((cur[5] * texture.h as f32) as usize).min(texture.h - 1) * texture.w..][..texture.w], cur[4], dx[4], flat_color),
                Pixels::Color(c) => picture(line, &c.pixels, [texture.w, texture.h], [cur[4], cur[5]], dx[4], flat_color),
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

#[inline]
fn tint(col: [u32; 4], t: [u32; 4]) -> [u32; 4] { std::array::from_fn(|i| mul(col[i], t[i])) }

/// Un morceau de lettre : une seule couleur, seule la transparence vient de la police
fn letters(line: &mut [u32], row: &[u8], mut u: f32, du: f32, col: [u32; 4]) {
    let (w, last) = (row.len() as f32, row.len() - 1);
    let full = (col[0] << 16) | (col[1] << 8) | col[2];
    for px in line {
        let a = row[((u * w) as usize).min(last)] as u32;
        if a == 255 && col[3] == 255 { *px = full; } else if a != 0 { *px = over(tint(col, [a; 4]), *px); }
        u += du;
    }
}

/// Un morceau d'image (table 3D, logo, icônes), lissé entre les 4 pixels voisins, tout en nombres entiers
fn picture(line: &mut [u32], image: &[Color32], [w, h]: [usize; 2], [u, v]: [f32; 2], du: f32, col: [u32; 4]) {
    let fy = (v * h as f32 - 0.5).clamp(0.0, (h - 1) as f32);
    let y = fy as usize;
    let ky = ((fy - y as f32) * 256.0 + 0.5) as u32;
    let (top, low) = (&image[y * w..][..w], &image[(y + 1).min(h - 1) * w..][..w]);
    // Position dans l'image en 1/65536 de pixel
    let mut at = ((u * w as f32 - 0.5) * 65536.0) as i64;
    let step = (du * w as f32 * 65536.0).round() as i64;
    let end = ((w - 1) as i64) << 16;
    let white = col == [255; 4];
    // Deux couleurs à la fois : rouge et bleu, puis vert et transparence
    let mix = |a: u32, b: u32, k: u32| {
        let low = (((a & 0x00ff_00ff) * (256 - k) + (b & 0x00ff_00ff) * k + 0x0080_0080) >> 8) & 0x00ff_00ff;
        let high = (((a >> 8) & 0x00ff_00ff) * (256 - k) + ((b >> 8) & 0x00ff_00ff) * k + 0x0080_0080) & 0xff00_ff00;
        low | high
    };
    let word = |c: Color32| u32::from_le_bytes(c.to_array());
    for px in line {
        let p = at.clamp(0, end);
        let x = (p >> 16) as usize;
        let kx = (((p & 0xffff) + 128) >> 8) as u32;
        let x2 = (x + 1).min(w - 1);
        let mut c = word(top[x]);
        if kx != 0 { c = mix(c, word(top[x2]), kx); }
        if ky != 0 {
            let mut d = word(low[x]);
            if kx != 0 { d = mix(d, word(low[x2]), kx); }
            c = mix(c, d, ky);
        }
        if white && c >> 24 == 255 {
            *px = ((c & 255) << 16) | (c & 0xff00) | ((c >> 16) & 255);
        } else if c != 0 {
            let s = tint(col, c.to_le_bytes().map(|x| x as u32));
            *px = over(s, *px);
        }
        at += step;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blend_line_matches_blend() {
        let colors = |seed: u32| (0..23u32).map(move |i| (i + seed).wrapping_mul(0x9e37_79b9));
        let mut over: Vec<u32> = colors(7).collect();
        over[0] = 0xffff_ffff;
        for weight in 0..=256 {
            let mut under: Vec<u32> = colors(1).collect();
            under[0] = 0x00ff_ffff;
            let expected: Vec<u32> = under.iter().zip(&over).map(|(&a, &b)| if weight == 256 { b } else { blend(a, b, weight) }).collect();
            blend_line(&mut under, &over, weight);
            assert_eq!(under, expected, "poids {weight}");
        }
    }

    #[test]
    fn slide_leaves_nothing_behind() {
        let (w, h) = (64, 48);
        let mut r = Renderer::default();
        r.size = [w, h];
        r.fb = vec![0x10_10_10; w * h];
        let t0 = Instant::now();
        // une page entière, puis un sous-menu plus petit cliqué en plein passage
        let all = [[0, 0, w, h]];
        r.slide([0, 8, 64, 48], (8.0, 0.0), false, t0);
        r.fb.fill(0x80_80_80);
        assert_eq!(r.compose(t0, &all), Some([0, 8, 64, 48]));
        r.slide([8, 16, 40, 40], (0.0, 8.0), true, t0);
        r.fb.fill(0xc0_c0_c0);
        for ms in [0, 100, 200] {
            // la page est redessinée au début, puis plus : la copie de côté suffit
            let changed: &[[usize; 4]] = if ms == 0 { &all } else { &[] };
            assert_eq!(r.compose(t0 + std::time::Duration::from_millis(ms), changed), Some([0, 8, 64, 48]));
        }
        // un morceau redessiné en plein passage est pris en compte
        for y in 20..24 { r.fb[y * w + 10..y * w + 14].fill(0x20_20_20); }
        r.compose(t0 + std::time::Duration::from_millis(250), &[[10, 20, 14, 24]]);
        assert_eq!(r.compose(t0 + std::time::Duration::from_secs(1), &[]), Some([0, 8, 64, 48]));
        for y in 20..24 { assert_eq!(r.fb[y * w + 10..y * w + 14], [0x20_20_20; 4]); r.fb[y * w + 10..y * w + 14].fill(0xc0_c0_c0); }
        assert!(!r.sliding() && r.fb.iter().all(|&p| p == 0xc0_c0_c0));
    }

    #[test]
    fn veil_matches_over() {
        for alpha in 0..=255u32 {
            for d in [0u32, 0x00ff_ffff, 0x0012_80fe, 0x00fe_017f] {
                let s = [alpha, alpha / 2, alpha, alpha];
                let mut line = [d];
                veil(&mut line, s);
                assert_eq!(line[0], over(s, d), "{alpha} {d:x}");
            }
        }
    }

    fn random(seed: &mut u64, span: u64) -> u64 { *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (*seed >> 33) % span }

    /// Le chemin rapide des images donne la même chose que le calcul point par point (à un niveau près)
    #[test]
    fn fast_picture_matches_texel() {
        let mut n = 7u64;
        for case in 0..3000 {
            let (w, h) = (1 + random(&mut n, 40) as usize, 1 + random(&mut n, 40) as usize);
            let pixels: Vec<Color32> = (0..w * h).map(|_| if case % 3 == 0 { Color32::from_rgba_unmultiplied(random(&mut n, 256) as u8, random(&mut n, 256) as u8, random(&mut n, 256) as u8, random(&mut n, 256) as u8) } else { Color32::from_rgb(random(&mut n, 256) as u8, random(&mut n, 256) as u8, random(&mut n, 256) as u8) }).collect();
            let texture = Texture { w, h, px: Pixels::Color(Arc::new(ColorImage { size: [w, h], pixels })) };
            let Pixels::Color(image) = &texture.px else { unreachable!() };
            let col = if case % 4 == 0 { [200, 100, 50, 210] } else { [255; 4] };
            let len = 1 + random(&mut n, 60) as usize;
            let (u, v) = (random(&mut n, 1200) as f32 / 1000.0 - 0.1, random(&mut n, 1200) as f32 / 1000.0 - 0.1);
            let du = if case % 5 == 0 { 1.0 / w as f32 } else { random(&mut n, 1000) as f32 / 500.0 / len as f32 - 0.5 / len as f32 };
            let under = random(&mut n, 1 << 24) as u32;
            let mut line = vec![under; len];
            picture(&mut line, &image.pixels, [w, h], [u, v], du, col);
            let mut at = u;
            for (i, got) in line.iter().enumerate() {
                let t = texel(&texture, at, v);
                let want = if t[3] != 0 || t[0] != 0 { over(tint(col, t), under) } else { under };
                for shift in [0, 8, 16] {
                    let (a, b) = ((got >> shift) & 255, (want >> shift) & 255);
                    assert!(a.abs_diff(b) <= 2, "cas {case} pixel {i} : {got:06x} au lieu de {want:06x} ({w}x{h})");
                }
                at += du;
            }
        }
    }

    /// Le chemin rapide des lettres donne exactement la même chose
    #[test]
    fn fast_letters_match() {
        let mut n = 11u64;
        for case in 0..3000 {
            let w = 1 + random(&mut n, 64) as usize;
            let row: Vec<u8> = (0..w).map(|_| [0, 255, random(&mut n, 256) as u8][random(&mut n, 3) as usize]).collect();
            let col = if case % 2 == 0 { [255, 255, 255, 255] } else { [90, 40, 120, 130] };
            let len = 1 + random(&mut n, 30) as usize;
            let (u, du) = (random(&mut n, 900) as f32 / 1000.0, 1.0 / w as f32);
            let under = random(&mut n, 1 << 24) as u32;
            let mut line = vec![under; len];
            letters(&mut line, &row, u, du, col);
            let mut at = u;
            for got in line {
                let a = row[((at * w as f32) as usize).min(w - 1)] as u32;
                assert_eq!(got, if a != 0 { over(tint(col, [a; 4]), under) } else { under }, "cas {case}");
                at += du;
            }
        }
    }

    /// Fenêtres de toutes les tailles, même minuscules : le petit fond agrandi couvre chaque pixel
    #[test]
    fn small_backdrop_covers_window() {
        for (w, h) in [(1, 1), (3, 5), (4, 4), (63, 65), (1043, 651), (1920, 1057)] {
            let small: Vec<u32> = (0..(w / BACK).max(1) as u32).collect();
            let mut line = vec![u32::MAX; w.min(64)];
            enlarge(&mut line, &small, w.saturating_sub(64) / BACK);
            assert!(line.iter().all(|p| *p != u32::MAX), "{w}x{h}");
            let mut r = Renderer::default();
            let painted = r.paint(&[], 1.0, w, h, Color32::from_rgb(1, 2, 3));
            assert!(!painted.is_empty() && r.fb.iter().all(|p| *p == 0x010203));
        }
    }

    /// La marche par additions donne les mêmes limites de ligne que la division
    #[test]
    fn edges_match_division() {
        let mut n = 12345i64;
        let mut next = |span: i64| { n = (n.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407)) & i64::MAX; (n >> 20) % span - span / 2 };
        for _ in 0..20000 {
            let (ea, eb, ec) = (next(4000), next(4000), next(4_000_000));
            let mut e = Edge::new((ea, eb, ec), 3);
            for py in 3..90 {
                let k = ea * 8 + eb * (py * 16 + 8) + ec;
                if ea > 0 { assert_eq!(e.at, (-k + ea * 16 - 1).div_euclid(ea * 16)); }
                else if ea < 0 { assert_eq!(e.at, k.div_euclid(-ea * 16)); }
                else { assert_eq!(e.at < 0, k < 0); }
                e.down();
            }
        }
    }
}
