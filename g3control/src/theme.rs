//! Les thèmes : seules les couleurs changent. Le thème en cours est partagé par tous les écrans.
use egui::Color32;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

pub struct Theme {
    pub name: &'static str,
    pub light: bool,
    pub bg: Color32, pub side: Color32, pub card: Color32, pub line: Color32, pub btn: Color32,
    pub accent: Color32, pub accent_bg: Color32, pub text: Color32, pub dim: Color32, pub off: Color32,
    /// Curseur des faders et des réglages
    pub knob: Color32,
    /// Texte posé sur la couleur d'accent
    pub on_accent: Color32,
    /// Le thème du logo : en-tête et boutons principaux en dégradé
    pub brand: bool,
}
const fn c(v: u32) -> Color32 { Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8) }
macro_rules! theme {
    ($name:literal, $light:literal, $($v:literal),+) => { theme!(@ $name, $light, $($v),+) };
    (@ $name:literal, $light:literal, $bg:literal, $side:literal, $card:literal, $line:literal, $btn:literal, $accent:literal, $abg:literal, $text:literal, $dim:literal, $off:literal, $knob:literal, $on:literal) => {
        Theme { name: $name, light: $light, bg: c($bg), side: c($side), card: c($card), line: c($line), btn: c($btn), accent: c($accent), accent_bg: c($abg), text: c($text), dim: c($dim), off: c($off), knob: c($knob), on_accent: c($on), brand: false }
    };
}
pub const THEMES: [Theme; 6] = [
    //      nom      clair   fond      côté      carte     trait     bouton    accent    accent pâle texte    discret   éteint    curseur   sur accent
    // Les couleurs du logo : bleu nuit en bas à gauche, bleu vif en haut à droite
    Theme { name: "G3", light: false, bg: c(0x040D38), side: c(0x081657), card: c(0x0A1A61), line: c(0x1C338C), btn: c(0x13277A), accent: c(0x1478FF), accent_bg: c(0x0E37A6),
        text: c(0xF4F7FF), dim: c(0xA8BAEE), off: c(0x46599C), knob: c(0xF4F7FF), on_accent: c(0xFFFFFF), brand: true },
    theme!("Sombre", false, 0x0B0C0F, 0x101217, 0x161920, 0x252934, 0x242833, 0x2E96FF, 0x0E2A54, 0xE8EBF2, 0x8C93A4, 0x484D5A, 0xD6DAE4, 0x0B0C0F),
    theme!("Violet", false, 0x120D1C, 0x181126, 0x201732, 0x35284F, 0x2F2347, 0xA878FF, 0x33215E, 0xF0EAFB, 0xA092BD, 0x52456E, 0xE0D6F5, 0x140C24),
    theme!("Clair", true, 0xEEF0F5, 0xFFFFFF, 0xFFFFFF, 0xD9DDE7, 0xE7EAF1, 0x1F6BE6, 0xDCE8FD, 0x171B26, 0x5F677A, 0xBAC0CE, 0x3A4254, 0xFFFFFF),
    theme!("Sakura", true, 0xFBEFF3, 0xFFF8FA, 0xFFFFFF, 0xF0D3DD, 0xF8E3EA, 0xD6336C, 0xFADCE6, 0x2E1A22, 0x87626F, 0xDDBCC8, 0x5A3441, 0xFFFFFF),
    theme!("Menthe", true, 0xEBF5F0, 0xF8FCFA, 0xFFFFFF, 0xCFE4D9, 0xDFF0E7, 0x0E8A63, 0xD3EFE3, 0x14241D, 0x56705F, 0xB4CFC1, 0x2D4A3C, 0xFFFFFF),
];
static CURRENT: AtomicUsize = AtomicUsize::new(0);
/// Choisit le thème ; vrai s'il vient de changer
pub fn set(i: u8) -> bool { CURRENT.swap((i as usize).min(THEMES.len() - 1), Relaxed) != (i as usize).min(THEMES.len() - 1) }
pub fn th() -> &'static Theme { &THEMES[CURRENT.load(Relaxed)] }
/// Les deux bleus du dégradé du logo
pub const LOGO_DARK: Color32 = c(0x00249C);
pub const LOGO_LIGHT: Color32 = c(0x0A8CFF);
