use rodio::cpal::{self, traits::{DeviceTrait, HostTrait, StreamTrait}};
use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink, Source};
use serde::{Deserialize, Serialize};
use std::{collections::VecDeque, fs, path::{Path, PathBuf}, sync::{atomic::{AtomicBool, Ordering}, Arc, Mutex}, time::Duration};
#[derive(Serialize, Deserialize, Clone, Default, PartialEq)]
#[serde(default)]
pub struct Pad { pub name: String, pub file: Option<PathBuf>, pub volume: f32, pub color: [u8; 3] }

#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(default)]
pub struct Profile { pub pads: [Pad; 4], pub output: String, pub input: String, pub mic_volume: f32, pub mic_on: bool, pub assign: [Vec<String>; 4], pub brightness: u8, pub ring: u8, pub color: u8, pub monitor: bool, pub noise: u8, pub live: u8, pub personal: u8, pub chat: u8, pub muted: u8, pub unmuted: u8, pub keys_white: bool, pub keys: [u8; 4], pub mutes: [bool; 4], pub quit_on_close: bool, pub monitor_dev: String, pub monitor_on: bool, pub board_volume: f32, pub board_mute: bool, pub mute_light: bool, pub reduce_motion: bool, pub discord_auto: bool, pub wired: bool, pub auto_done: bool, pub paths: std::collections::BTreeMap<String, String> }

impl Default for Profile {
    fn default() -> Self {
        let pads = std::array::from_fn(|i| Pad { name: format!("Pad {}", i + 1), file: None, volume: 0.8, color: PAD_UNSET });
        Self { pads, output: String::new(), input: String::new(), mic_volume: 1.0, mic_on: false, assign: Default::default(), brightness: 40, ring: 2, color: 0, monitor: false, noise: 0, live: 1, personal: 7, chat: 2, muted: 6, unmuted: 7, keys_white: false, keys: [1, 2, 3, 4], mutes: [false; 4], quit_on_close: false, monitor_dev: String::new(), monitor_on: true, board_volume: 1.0, board_mute: false, mute_light: true, reduce_motion: false, discord_auto: true, wired: false, auto_done: false, paths: Default::default() }
    }
}

/// Les 8 couleurs que les pads de la G3 savent afficher, dans l'ordre de MAONO Arena 3.3.2
pub const PAD_COLORS: [(&str, [u8; 3]); 8] = [("Orange", [0xFF, 0xA9, 0x59]), ("Jaune", [0xFF, 0xDD, 0x00]),
    ("Vert", [0x00, 0xF8, 0x7C]), ("Bleu", [0x00, 0x77, 0xFF]), ("Violet", [0x7B, 0x5E, 0xFF]),
    ("Rose", [0xFF, 0x2E, 0xE7]), ("Rouge", [0xFF, 0x30, 0x62]), ("Blanc", [0xFF, 0xFF, 0xFF])];
/// Couleur d'un pad jamais réglé : rien n'est envoyé à la table
pub const PAD_UNSET: [u8; 3] = [60, 60, 70];

/// Teinte en degrés, ou None pour un blanc ou un gris
fn hue(c: [u8; 3]) -> Option<f32> {
    let [r, g, b] = c.map(|x| x as f32);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    if max - min <= max * 0.15 { return None; }
    let h = if max == r { (g - b) / (max - min) } else if max == g { 2.0 + (b - r) / (max - min) } else { 4.0 + (r - g) / (max - min) };
    Some((h * 60.0).rem_euclid(360.0))
}
/// Numéro de la couleur de la table la plus proche (les anciens profils ont des couleurs libres)
pub fn pad_color_index(c: [u8; 3]) -> Option<usize> {
    if c == PAD_UNSET { return None; }
    if let Some(i) = PAD_COLORS.iter().position(|p| p.1 == c) { return Some(i); }
    let Some(h) = hue(c) else { return Some(7) };
    let gap = |i: usize| { let d = (hue(PAD_COLORS[i].1).unwrap_or(0.0) - h).abs(); d.min(360.0 - d) };
    (0..7).min_by(|&a, &b| gap(a).total_cmp(&gap(b)))
}

pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(|| ".".into());
    base.join("g3control")
}
pub fn read_profile(p: &Path) -> Result<Profile, String> {
    let s = fs::read_to_string(p).map_err(|e| e.to_string())?;
    let mut pr: Profile = serde_json::from_str(&s).map_err(|e| e.to_string())?;
    // L'écran montre la même couleur que la table
    for pad in &mut pr.pads { if let Some(i) = pad_color_index(pad.color) { pad.color = PAD_COLORS[i].1; } }
    Ok(pr)
}
pub fn write_profile(p: &Path, pr: &Profile) -> Result<(), String> {
    let s = serde_json::to_string_pretty(pr).map_err(|e| e.to_string())?;
    // Écriture à part puis remplacement : une coupure du PC ne laisse jamais un profil à moitié écrit
    let tmp = p.with_extension("tmp");
    fs::write(&tmp, s).and_then(|_| fs::rename(&tmp, p)).map_err(|e| e.to_string())
}
/// Copie le profil et ses sons dans `dir`. `relative` rend le dossier transportable.
pub fn bundle(pr: &Profile, dir: &Path, relative: bool) -> Result<Profile, String> {
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut out = pr.clone();
    for (i, pad) in out.pads.iter_mut().enumerate() {
        if let Some(src) = pad.file.clone() {
            let mut name = src.file_name().ok_or("nom de fichier invalide")?.to_string_lossy().into_owned();
            let prefix = format!("pad{}_", i + 1);
            if !name.starts_with(&prefix) { name = prefix + &name; }
            let dst = dir.join(&name);
            if src != dst { fs::copy(&src, &dst).map_err(|e| format!("{}: {e}", src.display()))?; }
            pad.file = Some(if relative { name.into() } else { dst });
        }
    }
    Ok(out)
}

/// Durée d'un son en secondes, sans le charger en mémoire
pub fn duration(path: &Path) -> Option<f32> {
    let source = Decoder::new(std::io::BufReader::new(fs::File::open(path).ok()?)).ok()?;
    if let Some(d) = source.total_duration() { return Some(d.as_secs_f32()); }
    let per_second = source.sample_rate() as f32 * source.channels() as f32;
    (per_second > 0.0).then(|| source.count() as f32 / per_second)
}

/// Voix du micro, lue par blocs pour limiter le CPU. Silence si rien n'arrive.
pub struct Mic { buf: Arc<Mutex<VecDeque<f32>>>, local: VecDeque<f32>, channels: u16, rate: u32 }
impl Iterator for Mic {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        if self.local.is_empty() {
            if let Ok(mut b) = self.buf.lock() { let n = b.len().min(480 * self.channels as usize); self.local.extend(b.drain(..n)); }
            if self.local.is_empty() { self.local.extend(std::iter::repeat(0.0).take(64 * self.channels as usize)); }
        }
        self.local.pop_front()
    }
}
impl Source for Mic {
    fn current_frame_len(&self) -> Option<usize> { None }
    fn channels(&self) -> u16 { self.channels }
    fn sample_rate(&self) -> u32 { self.rate }
    fn total_duration(&self) -> Option<Duration> { None }
}

pub fn device(name: &str, input: bool) -> Option<cpal::Device> {
    let host = cpal::default_host();
    let mut list = if input { host.input_devices().ok()? } else { host.output_devices().ok()? };
    list.find(|d| d.name().map(|n| n == name).unwrap_or(false))
}
/// Si le câble est présent, les sons partent dedans et l'ancienne sortie devient le retour casque
pub fn use_cable(p: &mut Profile, outputs: &[String]) -> bool {
    if is_virtual(&p.output) { return false; }
    let Some(cable) = outputs.iter().find(|n| is_cable_in(n)) else { return false };
    if p.monitor_dev.is_empty() { p.monitor_dev = p.output.clone(); }
    p.output = cable.clone();
    true
}
/// Entrée du câble (côté lecture). Selon le PC : « CABLE Input » ou « Speakers (VB-Audio Virtual Cable) »
pub fn is_cable_in(n: &str) -> bool { n.starts_with("CABLE Input") || (n.contains("(VB-Audio Virtual Cable)") && !n.starts_with("CABLE In ")) }
/// Sortie du câble (côté micro)
pub fn is_cable_out(n: &str) -> bool { n.starts_with("CABLE Output") || n.contains("(VB-Audio Virtual Cable)") }
/// Toute entrée ou sortie de VB-CABLE, y compris « CABLE In 16 Ch »
pub fn is_cable(n: &str) -> bool { n.starts_with("CABLE") || n.contains("VB-Audio Virtual Cable") }
/// Message clair pour le refus de Windows (confidentialité du micro)
fn explain(e: String) -> String {
    if e.contains("0x80070005") { "Windows bloque l'accès au son. Paramètres, Confidentialité, Microphone : autorise les applications de bureau".into() } else { e }
}
pub fn is_virtual(n: &str) -> bool {
    let n = n.to_lowercase();
    n.contains("cable") || n.contains("voicemeeter") || n.contains("vb-audio") || n.contains("maono arena")
}
pub fn names(input: bool) -> Vec<String> {
    let host = cpal::default_host();
    let list = if input { host.input_devices() } else { host.output_devices() };
    list.map(|l| l.filter_map(|d| d.name().ok()).collect()).unwrap_or_default()
}

#[derive(Default)]
pub struct Audio {
    pub out: Option<(OutputStream, OutputStreamHandle)>,
    pub sinks: [Option<Sink>; 4],
    pub echo: [Option<Sink>; 4],
    mon: Option<(OutputStream, OutputStreamHandle)>,
    pub mic: Option<(cpal::Stream, Sink)>,
    /// Levé par Windows quand le micro ouvert ne répond plus
    failed: Arc<AtomicBool>,
}
impl Audio {
    /// Sans mélange de la voix, rien n'est ouvert avant la lecture d'un pad.
    pub fn open(p: &Profile) -> (Self, String) {
        if !p.mic_on {
            let msg = if p.output.is_empty() { "Choisis une sortie".into() } else { String::new() };
            return (Audio::default(), msg);
        }
        Self::streams(p)
    }
    /// Referme les sorties dès que plus aucun son ne joue
    pub fn release_if_idle(&mut self, p: &Profile) {
        // Un son terminé est libéré tout de suite
        for s in self.sinks.iter_mut().chain(self.echo.iter_mut()) { if s.as_ref().map_or(false, |s| s.empty()) { *s = None; } }
        if !p.mic_on && self.out.is_some() && !self.busy() { *self = Audio::default(); }
    }
    /// Un son est en train de jouer
    pub fn busy(&self) -> bool { self.sinks.iter().chain(self.echo.iter()).flatten().any(|s| !s.empty()) }
    pub fn broken(&self) -> bool { self.failed.load(Ordering::Relaxed) }
    fn streams(p: &Profile) -> (Self, String) {
        let mut a = Audio::default();
        let Some(dev) = device(&p.output, false) else { return (a, "Choisis une sortie".into()) };
        match OutputStream::try_from_device(&dev) {
            Ok(o) => a.out = Some(o),
            Err(e) => return (a, explain(e.to_string())),
        }
        if p.monitor_on && p.monitor_dev != p.output {
            a.mon = device(&p.monitor_dev, false).and_then(|d| OutputStream::try_from_device(&d).ok());
        }
        let msg = if !p.mic_on { String::new() }
            else if is_virtual(&p.input) { "Choisis ton vrai micro, pas le câble (boucle audio)".into() }
            else { a.start_mic(p).err().map(explain).unwrap_or_default() };
        (a, msg)
    }
    fn start_mic(&mut self, p: &Profile) -> Result<(), String> {
        let dev = device(&p.input, true).ok_or("Micro introuvable")?;
        let cfg = dev.default_input_config().map_err(|e| e.to_string())?.config();
        let buf = Arc::new(Mutex::new(VecDeque::with_capacity(8192)));
        let writer = buf.clone();
        let failed = self.failed.clone();
        // Environ 60 ms maximum pour limiter la latence
        let max = cfg.sample_rate.0 as usize * cfg.channels as usize * 60 / 1000;
        let stream = dev.build_input_stream(&cfg, move |data: &[f32], _: &_| {
            if let Ok(mut b) = writer.lock() {
                b.extend(data.iter().copied());
                while b.len() > max { for _ in 0..cfg.channels { b.pop_front(); } }
            }
        }, move |e| { eprintln!("micro : {e}"); failed.store(true, Ordering::Relaxed); }, None).map_err(|e| e.to_string())?;
        stream.play().map_err(|e| e.to_string())?;
        let (_, handle) = self.out.as_ref().ok_or("Sortie fermée")?;
        let sink = Sink::try_new(handle).map_err(|e| e.to_string())?;
        sink.set_volume(p.mic_volume);
        sink.append(Mic { buf, local: VecDeque::new(), channels: cfg.channels, rate: cfg.sample_rate.0 });
        self.mic = Some((stream, sink));
        Ok(())
    }
    pub fn play(&mut self, i: usize, p: &Profile) -> Result<(), String> {
        if self.out.is_none() { let (a, msg) = Self::streams(p); *self = a; if self.out.is_none() { return Err(msg); } }
        let pad = &p.pads[i];
        let path = pad.file.as_ref().ok_or("Aucun son sur ce pad")?;
        let volume = if p.board_mute { 0.0 } else { pad.volume * p.board_volume };
        let make = |handle: &OutputStreamHandle| -> Result<Sink, String> {
            let file = fs::File::open(path).map_err(|e| e.to_string())?;
            let source = Decoder::new(std::io::BufReader::new(file)).map_err(|e| e.to_string())?;
            let sink = Sink::try_new(handle).map_err(|e| e.to_string())?;
            sink.set_volume(volume);
            sink.append(source);
            Ok(sink)
        };
        let (_, out) = self.out.as_ref().ok_or("Choisis la destination dans Soundboard")?;
        self.sinks[i] = Some(make(out)?);
        self.echo[i] = match &self.mon { Some((_, m)) => Some(make(m)?), None => None };
        Ok(())
    }
    pub fn stop(&mut self) { self.sinks = Default::default(); self.echo = Default::default(); }
    /// Arrête un seul pad, les autres continuent
    pub fn stop_one(&mut self, i: usize) { self.sinks[i] = None; self.echo[i] = None; }
    pub fn volumes(&self, p: &Profile) {
        for i in 0..4 {
            let v = if p.board_mute { 0.0 } else { p.pads[i].volume * p.board_volume };
            for s in [&self.sinks[i], &self.echo[i]].into_iter().flatten() { s.set_volume(v); }
        }
        if let Some((_, s)) = &self.mic { s.set_volume(p.mic_volume); }
    }
    pub fn playing(&self, i: usize) -> bool { self.sinks[i].as_ref().map_or(false, |s| !s.empty()) }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn couleurs_des_pads() {
        for (i, (_, rgb)) in PAD_COLORS.iter().enumerate() { assert_eq!(pad_color_index(*rgb), Some(i)); }
        assert_eq!(pad_color_index(PAD_UNSET), None);
        assert_eq!(pad_color_index([182, 214, 102]), Some(1));
        assert_eq!(pad_color_index([200, 20, 20]), Some(6));
        assert_eq!(pad_color_index([200, 200, 195]), Some(7));
    }
}
