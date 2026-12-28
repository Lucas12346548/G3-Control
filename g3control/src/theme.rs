//! Les thèmes : seules les couleurs changent. Le thème en cours est partagé par tous les écrans.
//! Quand on en choisit un autre, les couleurs passent de l'un à l'autre en douceur.
use egui::Color32;
use std::cell::Cell;

#[derive(Clone, Copy)]
pub struct Theme {
    pub name: &'static str,
    pub light: bool,
    pub bg: Color32, pub bg2: Color32, pub side: Color32, pub card: Color32, pub line: Color32, pub btn: Color32,
    pub accent: Color32, pub accent2: Color32, pub accent_bg: Color32, pub text: Color32, pub dim: Color32, pub off: Color32,
    /// Curseur des faders et des réglages
    pub knob: Color32,
    /// Texte posé sur la couleur d'accent
    pub on_accent: Color32,
    /// Dégradé de l'en-tête, et texte de la page choisie
    pub head: [Color32; 2],
    pub pill: Color32,
}
impl Theme {
    /// Dégradé des boutons principaux ; le thème du logo garde ses deux bleus
    pub fn gradient(&self) -> [Color32; 2] {
        if self.name == "theme.g3" { [c(0x003ED6), LOGO_LIGHT] } else { [self.accent, self.accent2] }
    }
}
const fn c(v: u32) -> Color32 { Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8) }
const fn theme(name: &'static str, light: bool, v: [u32; 17]) -> Theme {
    Theme { name, light, bg: c(v[0]), bg2: c(v[1]), side: c(v[2]), card: c(v[3]), line: c(v[4]), btn: c(v[5]), accent: c(v[6]), accent2: c(v[7]),
        accent_bg: c(v[8]), text: c(v[9]), dim: c(v[10]), off: c(v[11]), knob: c(v[12]), on_accent: c(v[13]), head: [c(v[14]), c(v[15])], pill: c(v[16]) }
}
/// Les six premiers gardent leur place : les réglages enregistrés désignent un thème par son rang
//   fond haut, fond bas, côté, carte, trait, bouton, accent, accent 2, accent pâle, texte, discret, éteint, curseur, sur accent, en-tête ×2, pastille
pub const THEMES: [Theme; 23] = [
    theme("theme.g3", false, [0x040D38, 0x02082A, 0x081657, 0x0A1A61, 0x1C338C, 0x13277A, 0x1478FF, 0x0A8CFF, 0x0E37A6, 0xF4F7FF, 0xA8BAEE, 0x46599C, 0xF4F7FF, 0xFFFFFF, 0x03105A, 0x0A8CFF, 0x0032BE]),
    theme("theme.dark", false, [0x0B0C0F, 0x0F1117, 0x101217, 0x161920, 0x252934, 0x242833, 0x2E96FF, 0x6C5CFF, 0x0E2A54, 0xE8EBF2, 0x8C93A4, 0x484D5A, 0xD6DAE4, 0xFFFFFF, 0x12141B, 0x30374A, 0x1A4FA8]),
    theme("theme.violet", false, [0x120D1C, 0x190B2C, 0x181126, 0x201732, 0x35284F, 0x2F2347, 0xA878FF, 0xE070FF, 0x33215E, 0xF0EAFB, 0xA092BD, 0x52456E, 0xE0D6F5, 0x140C24, 0x1E0F45, 0x8A4DFF, 0x5A2BC0]),
    theme("theme.light", true, [0xEEF0F5, 0xE0E7F5, 0xFFFFFF, 0xFFFFFF, 0xD9DDE7, 0xE7EAF1, 0x1F6BE6, 0x0F86D6, 0xDCE8FD, 0x171B26, 0x5F677A, 0xBAC0CE, 0x3A4254, 0xFFFFFF, 0x2449B8, 0x2A9FE0, 0x1F4FB8]),
    theme("theme.sakura", true, [0xFBEFF3, 0xF8E0E9, 0xFFF8FA, 0xFFFFFF, 0xF0D3DD, 0xF8E3EA, 0xD6336C, 0xE0508A, 0xFADCE6, 0x2E1A22, 0x87626F, 0xDDBCC8, 0x5A3441, 0xFFFFFF, 0xA81E52, 0xF06C9B, 0xB0205A]),
    theme("theme.mint", true, [0xEBF5F0, 0xDAEFE5, 0xF8FCFA, 0xFFFFFF, 0xCFE4D9, 0xDFF0E7, 0x0E8A63, 0x0C7E86, 0xD3EFE3, 0x14241D, 0x56705F, 0xB4CFC1, 0x2D4A3C, 0xFFFFFF, 0x086048, 0x1FA98A, 0x0B6E50]),
    theme("theme.neon", false, [0x07021A, 0x0E0232, 0x100630, 0x150A3A, 0x35186E, 0x22105A, 0x00E5FF, 0xFF4FDE, 0x2A1170, 0xF5F0FF, 0xB3A5E0, 0x4E3C85, 0xF5F0FF, 0x10012A, 0x2A0A7A, 0xD815B8, 0x5A12B8]),
    theme("theme.cyberpunk", false, [0x0C0C10, 0x17140A, 0x141418, 0x1A1A20, 0x3A3620, 0x2A2822, 0xFCEE0A, 0x00F0FF, 0x3D3A0A, 0xF8F6E3, 0xA9A58A, 0x55523C, 0xFCEE0A, 0x14130A, 0x14121E, 0x007C86, 0x005A63]),
    theme("theme.sunset", false, [0x1A0B24, 0x30101F, 0x251032, 0x2C1438, 0x4E2552, 0x3D1C47, 0xFF8A3D, 0xFF4D8A, 0x5A2440, 0xFFF1EA, 0xD3A9B8, 0x6E4466, 0xFFF1EA, 0x2A0A10, 0x46145C, 0xE85A2E, 0x8A1F5C]),
    theme("theme.lava", false, [0x100606, 0x210904, 0x1A0A09, 0x210D0B, 0x4A1C14, 0x35140F, 0xFF5A1F, 0xFFB020, 0x4C190C, 0xFFEDE6, 0xC69A8C, 0x66392E, 0xFFE0D0, 0x1C0500, 0x2E0503, 0xD63F0A, 0xA32A05]),
    theme("theme.ocean", false, [0x031620, 0x022233, 0x062330, 0x08293A, 0x12475E, 0x0C364C, 0x00C2D1, 0x3D9BFF, 0x0A4456, 0xE8FBFF, 0x93BCCB, 0x35657A, 0xE8FBFF, 0x02202A, 0x042A42, 0x0894A8, 0x045A70]),
    theme("theme.aurora", false, [0x07121A, 0x0D1033, 0x0C1B26, 0x102230, 0x1F3F52, 0x172F40, 0x3DF5A6, 0x9D84FF, 0x123F40, 0xECFFF7, 0x9CC2BC, 0x3A5F66, 0xECFFF7, 0x04140E, 0x08332F, 0x6440D8, 0x2A4A9A]),
    theme("theme.emerald", false, [0x04130C, 0x062318, 0x082017, 0x0B271B, 0x16482F, 0x113624, 0x22D37A, 0xB6F23C, 0x0F4A2A, 0xEAFFF2, 0x95BFA6, 0x376049, 0xEAFFF2, 0x03160B, 0x052E1C, 0x128C50, 0x0A6B3C]),
    theme("theme.gold", false, [0x0D0B07, 0x1A1406, 0x16120A, 0x1C170C, 0x40351A, 0x2E2612, 0xF5B921, 0xFFE38A, 0x453608, 0xFFF8E6, 0xBFAE82, 0x5E5132, 0xFFE9A8, 0x1C1400, 0x1B1506, 0x9C7209, 0x7A5800]),
    theme("theme.galaxy", false, [0x0A0826, 0x1C0A36, 0x141040, 0x19134A, 0x322A7A, 0x251E63, 0x7B87FF, 0xD36BFF, 0x2C2476, 0xEFEDFF, 0xABA6DC, 0x4C4690, 0xEFEDFF, 0x0A0626, 0x15125A, 0x9138CC, 0x3B2AA8]),
    theme("theme.matrix", false, [0x010A03, 0x021606, 0x03130A, 0x05180B, 0x0F3D1C, 0x092B13, 0x00FF66, 0x9CFF9C, 0x06401C, 0xDFFFE8, 0x6FB585, 0x1F5230, 0xB8FFCF, 0x001A08, 0x021A09, 0x0A6B2D, 0x05602A]),
    theme("theme.ice", false, [0x0E1620, 0x152334, 0x16222F, 0x1B2A3A, 0x33495F, 0x263A4F, 0x8FE3FF, 0xD8F5FF, 0x264A62, 0xF2FAFF, 0xA9C0D3, 0x4E667D, 0xFFFFFF, 0x0A1A26, 0x172F47, 0x4A8FB5, 0x1E5676]),
    theme("theme.raspberry", false, [0x17050F, 0x26071B, 0x220A18, 0x2A0D1F, 0x511A3B, 0x3C132C, 0xFF3D9A, 0xFF8FC7, 0x561438, 0xFFEDF6, 0xCE9BB5, 0x6A3352, 0xFFEDF6, 0x22000F, 0x3E0828, 0xC8176C, 0x9C0F55]),
    theme("theme.vampire", false, [0x0A0507, 0x18050A, 0x13080B, 0x190A0F, 0x3B141E, 0x2A0E16, 0xE0183C, 0xA80F4F, 0x40101C, 0xF8E9EC, 0xB68C94, 0x562A33, 0xF0D4D9, 0xFFFFFF, 0x140206, 0x8A0C22, 0x8E0A22]),
    theme("theme.carbon", false, [0x0E0E0E, 0x171717, 0x171717, 0x1C1C1C, 0x333333, 0x292929, 0xEDEDED, 0xB4B4B4, 0x3A3A3A, 0xF2F2F2, 0x9A9A9A, 0x555555, 0xFFFFFF, 0x111111, 0x121212, 0x484848, 0x1A1A1A]),
    theme("theme.lavender", true, [0xF1EEFB, 0xE5DDFA, 0xFAF8FF, 0xFFFFFF, 0xDED5F3, 0xEDE7FA, 0x6F4BD8, 0x9B50D8, 0xE5DBFB, 0x1F1832, 0x665C85, 0xC4BADF, 0x433763, 0xFFFFFF, 0x432A9A, 0x9C6CE4, 0x4A2FA8]),
    theme("theme.peach", true, [0xFDF1EA, 0xFBE2D5, 0xFFF9F6, 0xFFFFFF, 0xF3D8CB, 0xFAE8DF, 0xD04A1C, 0xDE6A1A, 0xFCDFD0, 0x2F1B12, 0x8A6455, 0xE2C2B2, 0x5E3A2A, 0xFFFFFF, 0xA23410, 0xEF8B41, 0xA83A10]),
    theme("theme.sky", true, [0xEAF6FD, 0xD6EDFB, 0xF7FCFF, 0xFFFFFF, 0xCBE5F5, 0xE0F1FB, 0x0773B5, 0x0891C2, 0xD2ECFB, 0x10222E, 0x527084, 0xB3D2E5, 0x27485C, 0xFFFFFF, 0x05598F, 0x36AFE0, 0x055A93]),
];
/// Le bleu vif du dégradé du logo
pub const LOGO_LIGHT: Color32 = c(0x0A8CFF);

/// Durée du passage d'un thème à l'autre, en secondes
const FADE: f64 = 0.25;
#[derive(Clone, Copy)]
struct Change { to: usize, from: Theme, start: f64, ready: bool }
thread_local! {
    static SHOWN: Cell<Theme> = Cell::new(THEMES[0]);
    static CHANGE: Cell<Change> = Cell::new(Change { to: 0, from: THEMES[0], start: 0.0, ready: false });
}
pub fn th() -> Theme { SHOWN.with(Cell::get) }

fn mix(a: &Theme, b: &Theme, t: f32) -> Theme {
    let m = |x: Color32, y: Color32| Color32::from_rgb(
        (x.r() as f32 + (y.r() as f32 - x.r() as f32) * t) as u8,
        (x.g() as f32 + (y.g() as f32 - x.g() as f32) * t) as u8,
        (x.b() as f32 + (y.b() as f32 - x.b() as f32) * t) as u8);
    Theme { name: b.name, light: b.light, bg: m(a.bg, b.bg), bg2: m(a.bg2, b.bg2), side: m(a.side, b.side), card: m(a.card, b.card), line: m(a.line, b.line),
        btn: m(a.btn, b.btn), accent: m(a.accent, b.accent), accent2: m(a.accent2, b.accent2), accent_bg: m(a.accent_bg, b.accent_bg), text: m(a.text, b.text),
        dim: m(a.dim, b.dim), off: m(a.off, b.off), knob: m(a.knob, b.knob), on_accent: m(a.on_accent, b.on_accent),
        head: [m(a.head[0], b.head[0]), m(a.head[1], b.head[1])], pill: m(a.pill, b.pill) }
}
/// Choisit le thème et calcule les couleurs de cette image. Vrai tant que le passage dure.
/// `now` est l'heure de la fenêtre qui dessine ; le menu près de l'horloge ne fait pas de fondu.
pub fn update(i: u8, now: f64, motion: bool) -> bool {
    let i = (i as usize).min(THEMES.len() - 1);
    let mut ch = CHANGE.with(Cell::get);
    if !ch.ready || !motion {
        CHANGE.with(|c| c.set(Change { to: i, from: THEMES[i], start: f64::MIN, ready: true }));
        SHOWN.with(|s| s.set(THEMES[i]));
        return false;
    }
    if ch.to != i { ch = Change { to: i, from: th(), start: now, ready: true }; CHANGE.with(|c| c.set(ch)); }
    let t = ((now - ch.start) / FADE).clamp(0.0, 1.0) as f32;
    // Une autre fenêtre a son horloge à elle : un fondu commencé « plus tard » est fini
    if t >= 1.0 || now < ch.start { SHOWN.with(|s| s.set(THEMES[i])); CHANGE.with(|c| c.set(Change { start: f64::MIN, ..ch })); return false; }
    SHOWN.with(|s| s.set(mix(&ch.from, &THEMES[i], t * (2.0 - t))));
    true
}
