use rodio::cpal::{self, traits::{DeviceTrait, HostTrait, StreamTrait}};
use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink, Source};
use serde::{Deserialize, Serialize};
use crate::capture::{self, Tap};
use crate::denoise::{Cleaner, Strength};
use windows::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_TIME_CRITICAL};
use std::{collections::{HashMap, HashSet, VecDeque}, time::Instant, fs, path::{Path, PathBuf}, sync::{mpsc, atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering}, Arc, Mutex}, time::Duration};
#[derive(Serialize, Deserialize, Clone, Default, PartialEq)]
#[serde(default)]
pub struct Pad { pub name: String, pub file: Option<PathBuf>, pub volume: f32, pub color: [u8; 3] }

#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(default)]
pub struct Profile { pub pads: [Pad; 4], pub output: String, pub input: String, pub mic_volume: f32, pub mic_on: bool, pub assign: [Vec<String>; 4], pub brightness: u8, pub ring: u8, pub color: u8, pub monitor: bool, pub noise: u8, pub live: u8, pub personal: u8, pub chat: u8, pub muted: u8, pub unmuted: u8, pub keys_white: bool, pub keys: [u8; 4], pub mutes: [bool; 4], pub quit_on_close: bool, pub to_mic: [bool; 4], pub theme: u8, pub welcome: bool, pub game_mode: bool, pub monitor_dev: String, pub monitor_on: bool, pub board_volume: f32, pub board_mute: bool, pub mute_light: bool, pub reduce_motion: bool, pub discord_auto: bool, pub wired: bool, pub auto_done: bool, pub paths: std::collections::BTreeMap<String, String> }

impl Default for Profile {
    fn default() -> Self {
        let pads = std::array::from_fn(|i| Pad { name: format!("Pad {}", i + 1), file: None, volume: 0.8, color: PAD_UNSET });
        Self { pads, output: String::new(), input: String::new(), mic_volume: 1.0, mic_on: false, assign: Default::default(), brightness: 40, ring: 2, color: 0, monitor: false, noise: 0, live: 1, personal: 7, chat: 2, muted: 6, unmuted: 7, keys_white: false, keys: [1, 2, 3, 4], mutes: [false; 4], quit_on_close: false, to_mic: [false; 4], theme: 0, welcome: false, game_mode: true, monitor_dev: String::new(), monitor_on: true, board_volume: 1.0, board_mute: false, mute_light: true, reduce_motion: false, discord_auto: true, wired: false, auto_done: false, paths: Default::default() }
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
/// Un chemin sur un disque de ce PC, « C:\… ».
pub fn on_disk(p: &str) -> bool { let b = p.as_bytes(); b.len() > 2 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/') }
/// Un chemin vers un autre PC (\\serveur\dossier). Venu d'un profil reçu de quelqu'un, Windows s'y
/// connecterait tout seul en donnant le nom de l'utilisateur et de quoi retrouver son mot de passe.
pub fn remote(p: &str) -> bool { let mut c = p.chars(); matches!((c.next(), c.next()), (Some('\\' | '/'), Some('\\' | '/'))) }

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

const MAGIC: &[u8] = b"G3PROFIL1";
/// Un seul fichier à copier sur une clé USB : les réglages puis les sons, chacun précédé de sa taille
/// Rend le message à afficher : un son effacé du PC n'empêche pas de sauvegarder le reste
pub fn export_file(pr: &Profile, file: &Path) -> Result<String, String> {
    let mut out = pr.clone();
    let mut sounds = Vec::new();
    let mut missing = Vec::new();
    for (i, pad) in out.pads.iter_mut().enumerate() {
        let Some(src) = pad.file.clone() else { continue };
        let mut name = src.file_name().ok_or("nom de fichier invalide")?.to_string_lossy().into_owned();
        let prefix = format!("pad{}_", i + 1);
        if !name.starts_with(&prefix) { name = prefix + &name; }
        match fs::read(&src) {
            Ok(sound) => sounds.push(sound),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => { missing.push((i + 1).to_string()); pad.file = None; continue }
            Err(e) => return Err(format!("{}: {e}", src.display())),
        }
        pad.file = Some(name.into());
    }
    let json = serde_json::to_vec(&out).map_err(|e| e.to_string())?;
    let mut data = MAGIC.to_vec();
    for block in std::iter::once(&json).chain(&sounds) {
        data.extend((block.len() as u64).to_le_bytes());
        data.extend(block);
    }
    let tmp = file.with_extension("tmp");
    fs::write(&tmp, data).and_then(|_| fs::rename(&tmp, file)).map_err(|e| e.to_string())?;
    Ok(if missing.is_empty() { "Profil exporté".into() } else { format!("Profil exporté sans le son du pad {} : fichier introuvable", missing.join(", ")) })
}
/// Lit un fichier exporté et range ses sons dans `dir`
pub fn import_file(file: &Path, dir: &Path) -> Result<Profile, String> {
    let data = fs::read(file).map_err(|e| e.to_string())?;
    let mut rest = data.strip_prefix(MAGIC).ok_or("Ce fichier n'est pas un profil G3")?;
    let mut block = || -> Result<&[u8], String> {
        let cut = "Fichier de profil incomplet";
        let size = u64::from_le_bytes(rest.get(..8).ok_or(cut)?.try_into().map_err(|_| cut)?);
        let size = usize::try_from(size).map_err(|_| cut)?;
        let content = rest.get(8..).and_then(|r| r.get(..size)).ok_or(cut)?;
        rest = &rest[8 + size..];
        Ok(content)
    };
    let mut pr: Profile = serde_json::from_slice(block()?).map_err(|e| e.to_string())?;
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    // Les icônes des applis sont lues à ces emplacements : on ne garde que ceux d'un disque
    pr.paths.retain(|_, path| on_disk(path));
    for pad in &mut pr.pads {
        if let Some(i) = pad_color_index(pad.color) { pad.color = PAD_COLORS[i].1; }
        // Seul le nom du fichier est gardé : rien n'est écrit ailleurs que dans le dossier des sons
        let Some(name) = pad.file.as_ref().and_then(|f| f.file_name()).map(|n| n.to_owned()) else { pad.file = None; continue };
        let dst = dir.join(name);
        fs::write(&dst, block()?).map_err(|e| e.to_string())?;
        pad.file = Some(dst);
    }
    Ok(pr)
}
/// Sur un autre PC les noms de périphériques peuvent changer : un nom absent est rechoisi tout seul
pub fn adapt_devices(p: &mut Profile, outputs: &[String], inputs: &[String]) {
    if !inputs.contains(&p.input) { p.input.clear(); }
    if !outputs.contains(&p.output) { p.output.clear(); }
    if !outputs.contains(&p.monitor_dev) { p.monitor_dev.clear(); }
}

/// Durée d'un son en secondes, sans le charger en mémoire
pub fn duration(path: &Path) -> Option<f32> {
    let source = Decoder::new(std::io::BufReader::new(fs::File::open(path).ok()?)).ok()?;
    if let Some(d) = source.total_duration() { return Some(d.as_secs_f32()); }
    let per_second = source.sample_rate() as f32 * source.channels() as f32;
    (per_second > 0.0).then(|| source.count() as f32 / per_second)
}

/// Voix du micro, lue par blocs pour limiter le CPU. Silence si rien n'arrive.
pub struct Mic { buf: Arc<Mutex<VecDeque<f32>>>, local: VecDeque<f32>, channels: u16, rate: u32, voice: Voice, limiter: Limiter,
    /// La file s'est vidée : on attend 20 ms d'avance avant de reprendre, plutôt que de hacher la voix
    waiting: bool }
impl Mic {
    fn new(buf: Arc<Mutex<VecDeque<f32>>>, channels: u16, rate: u32, voice: Voice) -> Mic {
        Mic { buf, local: VecDeque::new(), channels, rate, voice, limiter: Limiter::new(rate as usize * channels as usize), waiting: true }
    }
}
/// Baisse le volume juste avant chaque crête trop forte puis le remonte doucement. La forme de la voix
/// est gardée, alors qu'un écrasement des crêtes la fait grésiller quand le volume est poussé loin.
struct Limiter { gain: f32, delay: VecDeque<f32>, ahead: usize, attack: f32, release: f32, hold: usize, wait: usize }
impl Limiter {
    /// `per_second` : valeurs lues par seconde, toutes voies comprises
    fn new(per_second: usize) -> Limiter {
        let ahead = (per_second / 500).max(1);
        let step = |seconds: f32| 1.0 - (-1.0 / (seconds * per_second.max(1) as f32)).exp();
        // Le volume reste baissé 12 ms après une crête : une voix grave a ses crêtes espacées d'autant
        Limiter { gain: 1.0, delay: std::iter::repeat(0.0).take(ahead).collect(), ahead, attack: step(0.0004), release: step(0.15), hold: 0, wait: per_second * 12 / 1000 }
    }
    fn run(&mut self, x: f32) -> f32 {
        let a = x.abs();
        let target = if a > 0.9 { 0.9 / a } else { 1.0 };
        if target < self.gain { self.gain += (target - self.gain) * self.attack; self.hold = self.wait; }
        else if self.hold > 0 { self.hold -= 1; }
        else { self.gain += (target - self.gain) * self.release; }
        self.delay.push_back(x);
        limit_top(self.delay.pop_front().unwrap_or(0.0) * self.gain)
    }
    fn reset(&mut self) { self.gain = 1.0; self.hold = 0; self.delay.clear(); self.delay.extend(std::iter::repeat(0.0).take(self.ahead)); }
}
/// Dernier filet : ce qui dépasse encore est arrondi, seulement tout en haut
fn limit_top(x: f32) -> f32 {
    let a = x.abs();
    if a <= 0.9 { x } else { (0.9 + 0.09 * ((a - 0.9) / 0.09).tanh()).copysign(x) }
}
/// Volume appliqué à la voix et niveau envoyé, partagés avec l'écran (nombres à virgule rangés en bits)
#[derive(Clone)]
pub struct Voice { gain: Arc<AtomicU32>, peak: Arc<AtomicU32>, noise: Arc<AtomicU8> }
impl Default for Voice { fn default() -> Self { Voice { gain: Arc::new(AtomicU32::new(1.0f32.to_bits())), peak: Default::default(), noise: Default::default() } } }
impl Iterator for Mic {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        if self.local.is_empty() {
            let channels = self.channels as usize;
            if let Ok(mut b) = self.buf.lock() {
                if self.waiting && b.len() >= self.rate as usize * channels / 50 { self.waiting = false; }
                if !self.waiting { let n = b.len().min(480 * channels); self.local.extend(b.drain(..n)); }
            }
            if self.local.is_empty() {
                if !self.waiting { self.waiting = true; self.limiter.reset(); }
                self.local.extend(std::iter::repeat(0.0).take(64 * channels));
                return self.local.pop_front();
            }
            // Volume et crêtes traités par bloc
            let gain = f32::from_bits(self.voice.gain.load(Ordering::Relaxed));
            let mut peak = 0.0f32;
            for x in self.local.iter_mut() { *x = self.limiter.run(*x * gain); peak = peak.max(x.abs()); }
            self.voice.peak.fetch_max(peak.to_bits(), Ordering::Relaxed);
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

/// Le micro ouvert : la voix, nettoyée si le bouton Bruit est allumé, arrive dans `buf`
struct Heard { stream: cpal::Stream, buf: Arc<Mutex<VecDeque<f32>>>, channels: u16, rate: u32 }
fn listen(dev: &cpal::Device, noise: Arc<AtomicU8>, failed: Arc<AtomicBool>) -> Result<Heard, String> {
    let cfg = dev.default_input_config().map_err(|e| e.to_string())?.config();
    let buf = Arc::new(Mutex::new(VecDeque::with_capacity(8192)));
    let writer = buf.clone();
    // Environ 60 ms maximum pour limiter la latence
    let max = cfg.sample_rate.0 as usize * cfg.channels as usize * 80 / 1000;
    let channels = cfg.channels as usize;
    // La réduction du bruit a son propre fil : le micro n'attend jamais le calcul
    let (raw, heard) = mpsc::sync_channel::<Vec<f32>>(32);
    {
        let (buf, noise, rate) = (buf.clone(), noise.clone(), cfg.sample_rate.0);
        std::thread::Builder::new().name("bruit".into()).spawn(move || clean(heard, buf, noise, rate, channels, max)).map_err(|e| e.to_string())?;
    }
    let stream = dev.build_input_stream(&cfg, move |data: &[f32], _: &_| {
        // Bruit sur « Arrêt » : la voix va tout droit. Sinon elle passe par le nettoyage ; si le PC
        // prend du retard, le bloc est perdu plutôt que la voix retardée.
        if noise.load(Ordering::Relaxed) == 0 { push(&writer, data, channels, max) }
        else { let _ = raw.try_send(data.to_vec()); }
    }, move |e| { eprintln!("micro : {e}"); failed.store(true, Ordering::Relaxed); }, None).map_err(|e| e.to_string())?;
    stream.play().map_err(|e| e.to_string())?;
    Ok(Heard { stream, buf, channels: cfg.channels, rate: cfg.sample_rate.0 })
}
/// Ajoute la voix à la file lue par la sortie, sans dépasser `max` valeurs de retard
fn push(buf: &Mutex<VecDeque<f32>>, data: &[f32], channels: usize, max: usize) {
    if let Ok(mut b) = buf.lock() {
        b.extend(data.iter().copied());
        while b.len() > max { for _ in 0..channels { b.pop_front(); } }
    }
}
/// Fil de la réduction du bruit. Le réseau n'est chargé que si le bouton Bruit est allumé, et il
/// est rendu dès qu'on l'éteint. S'arrête quand le micro est fermé.
fn clean(heard: mpsc::Receiver<Vec<f32>>, buf: Arc<Mutex<VecDeque<f32>>>, noise: Arc<AtomicU8>, rate: u32, channels: usize, max: usize) {
    let (mut cleaner, mut voice, mut out) = (None::<Cleaner>, Vec::new(), Vec::new());
    let mut told = false;
    // Même priorité que la capture du micro : un jeu qui occupe le processeur ne hache pas la voix
    unsafe { let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL); }
    loop {
        let block = match heard.recv_timeout(Duration::from_secs(1)) {
            Ok(block) => Some(block),
            Err(mpsc::RecvTimeoutError::Timeout) => None,
            Err(mpsc::RecvTimeoutError::Disconnected) => return,
        };
        let Some(strength) = Strength::level(noise.load(Ordering::Relaxed)) else { cleaner = None; continue };
        let Some(block) = block else { continue };
        if cleaner.as_ref().map_or(true, |c| c.strength != strength) {
            cleaner = Some(Cleaner::new(rate, strength));
            crate::engine::journal(format!("réduction du bruit : {}", if strength == Strength::Light { "légère" } else { "forte" }));
            // Ce qui est arrivé pendant le chargement du réseau est trop vieux
            while heard.try_recv().is_ok() {}
        }
        let c = cleaner.as_mut().unwrap();
        crate::denoise::mono(&block, channels, &mut voice);
        c.process(&mut voice);
        if c.too_slow && !told { told = true; crate::engine::journal("réduction forte impossible sur ce PC : la légère la remplace".into()); }
        out.clear();
        for x in &voice { out.extend(std::iter::repeat(*x).take(channels)); }
        push(&buf, &out, channels, max);
    }
}

/// Ouvre l'appareil qui porte ce nom. Seul celui-là est interrogé sur son format.
pub fn device(name: &str, input: bool) -> Option<cpal::Device> {
    cpal::default_host().devices().ok()?.find(|d| d.name().map_or(false, |n| n == name)
        && if input { d.default_input_config().is_ok() } else { d.default_output_config().is_ok() })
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
pub fn names(input: bool) -> Vec<String> { crate::auto::device_names(input) }

#[derive(Default)]
pub struct Audio {
    pub out: Option<(OutputStream, OutputStreamHandle)>,
    pub sinks: [Option<Sink>; 4],
    pub echo: [Option<Sink>; 4],
    mon: Option<(OutputStream, OutputStreamHandle)>,
    pub mic: Option<(cpal::Stream, Sink)>,
    /// Applications envoyées dans le micro, par numéro de processus
    pub taps: HashMap<u32, (Tap, Sink)>,
    /// Écoutes refusées par Windows : pas de nouvel essai avant 30 secondes
    refused: HashMap<u32, Instant>,
    /// Levé par Windows quand le micro ouvert ne répond plus
    failed: Arc<AtomicBool>,
    voice: Voice,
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
        // Le retour au casque ne sert que pendant un son : ouvert sans arrêt, il occupait le processeur
        if !self.busy() { self.mon = None; }
        if !p.mic_on && self.out.is_some() && !self.busy() && self.taps.is_empty() { *self = Audio::default(); }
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
        let msg = if !p.mic_on { String::new() }
            else if is_virtual(&p.input) { "Choisis ton vrai micro, pas le câble (boucle audio)".into() }
            else { a.start_mic(p).err().map(explain).unwrap_or_default() };
        if p.mic_on { crate::engine::journal(format!("mélange de la voix : {} vers {} : {}", p.input, p.output, if a.mic.is_some() { "ouvert" } else { &msg })); }
        // Un câble baissé dans Windows rendrait la voix faible quel que soit le réglage de G3
        if a.mic.is_some() { crate::auto::full_volume(&p.output); }
        (a, msg)
    }
    fn start_mic(&mut self, p: &Profile) -> Result<(), String> {
        let dev = device(&p.input, true).ok_or("Micro introuvable")?;
        self.voice.noise.store(p.noise, Ordering::Relaxed);
        let mic = listen(&dev, self.voice.noise.clone(), self.failed.clone())?;
        let (_, handle) = self.out.as_ref().ok_or("Sortie fermée")?;
        let sink = Sink::try_new(handle).map_err(|e| e.to_string())?;
        self.voice.gain.store(p.mic_volume.to_bits(), Ordering::Relaxed);
        sink.append(Mic::new(mic.buf, mic.channels, mic.rate, self.voice.clone()));
        self.mic = Some((mic.stream, sink));
        Ok(())
    }
    /// Fait correspondre les écoutes aux processus voulus. Rend un message en cas de refus.
    pub fn share(&mut self, p: &Profile, wanted: &HashSet<u32>) -> Option<String> {
        self.taps.retain(|pid, _| wanted.contains(pid));
        let mut message = None;
        let broken: Vec<u32> = self.taps.iter().filter(|(_, t)| t.0.broken()).map(|(pid, _)| *pid).collect();
        for pid in broken {
            self.taps.remove(&pid);
            self.refused.insert(pid, Instant::now());
            message = Some("Windows refuse de donner le son de cette appli (Windows 10 version 2004 au minimum)".to_string());
        }
        self.refused.retain(|_, t| t.elapsed() < Duration::from_secs(30));
        let new: Vec<u32> = wanted.iter().copied().filter(|pid| !self.taps.contains_key(pid) && !self.refused.contains_key(pid)).collect();
        if new.is_empty() || !is_virtual(&p.output) { return message; }
        if self.out.is_none() {
            let (audio, msg) = Self::streams(p);
            self.out = audio.out; self.mon = audio.mon; self.mic = audio.mic; self.failed = audio.failed; self.voice = audio.voice;
            if !msg.is_empty() { message = Some(msg); }
        }
        let Some((_, handle)) = self.out.as_ref() else { return message };
        for pid in new {
            let Ok(sink) = Sink::try_new(handle) else { break };
            let tap = Tap::start(pid);
            sink.append(Mic::new(tap.samples.clone(), capture::CHANNELS, capture::RATE, Voice::default()));
            self.taps.insert(pid, (tap, sink));
        }
        message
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
        if self.mon.is_none() && p.monitor_on && p.monitor_dev != p.output {
            self.mon = device(&p.monitor_dev, false).and_then(|d| OutputStream::try_from_device(&d).ok());
        }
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
        self.voice.gain.store(p.mic_volume.to_bits(), Ordering::Relaxed);
        self.voice.noise.store(p.noise, Ordering::Relaxed);
    }
    /// Plus forte valeur envoyée à Discord depuis la dernière lecture (0 à 1)
    pub fn level(&self) -> f32 { f32::from_bits(self.voice.peak.swap(0, Ordering::Relaxed)) }
    pub fn playing(&self, i: usize) -> bool { self.sinks[i].as_ref().map_or(false, |s| !s.empty()) }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn profil_dans_un_seul_fichier() {
        let dir = std::env::temp_dir().join("g3-essai-profil");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("a.mp3"), [1u8, 2, 3]).unwrap();
        fs::write(dir.join("b.wav"), vec![7u8; 100_000]).unwrap();
        let mut p = Profile { mic_volume: 6.5, brightness: 83, input: "Micro absent".into(), output: "Sortie".into(), ..Default::default() };
        p.pads[0].file = Some(dir.join("a.mp3"));
        p.pads[2].file = Some(dir.join("b.wav"));
        p.pads[2].color = PAD_COLORS[3].1;
        p.assign[0] = vec!["Discord".into()];
        let file = dir.join("MonG3.g3profil");
        p.pads[3].file = Some(dir.join("efface.mp3"));
        assert!(export_file(&p, &file).unwrap().contains("pad 4"));
        // Les sons d'origine disparaissent, comme sur un autre PC
        fs::remove_file(dir.join("a.mp3")).unwrap();
        fs::remove_file(dir.join("b.wav")).unwrap();
        let mut q = import_file(&file, &dir.join("sons")).unwrap();
        assert_eq!(fs::read(q.pads[0].file.as_ref().unwrap()).unwrap(), [1u8, 2, 3]);
        assert_eq!(fs::read(q.pads[2].file.as_ref().unwrap()).unwrap().len(), 100_000);
        assert!(q.pads[1].file.is_none() && q.pads[3].file.is_none());
        assert_eq!((q.mic_volume, q.brightness, q.pads[2].color, q.assign[0].len()), (6.5, 83, PAD_COLORS[3].1, 1));
        adapt_devices(&mut q, &["Sortie".into()], &["Micro (G3)".into()]);
        assert_eq!((q.input.as_str(), q.output.as_str()), ("", "Sortie"));
        // Un fichier abîmé ou étranger est refusé
        let data = fs::read(&file).unwrap();
        fs::write(dir.join("coupe"), &data[..data.len() - 10]).unwrap();
        assert!(import_file(&dir.join("coupe"), &dir.join("sons")).is_err());
        fs::write(dir.join("autre"), b"bonjour").unwrap();
        assert!(import_file(&dir.join("autre"), &dir.join("sons")).is_err());
        let _ = fs::remove_dir_all(&dir);
    }
    #[test]
    fn voix_amplifiee_sans_depasser() {
        let sine = |k: f32, hz: f32| (0..48_000).map(move |i| k * (i as f32 * hz * std::f32::consts::TAU / 48_000.0).sin());
        // Une voix normale n'est pas touchée, à part les 2 ms de retard
        let mut l = Limiter::new(48_000);
        let out: Vec<f32> = sine(0.8, 440.0).map(|x| l.run(x)).collect();
        assert!(out[96..].iter().zip(sine(0.8, 440.0)).all(|(a, b)| (a - b).abs() < 1e-6));
        // Poussée 10 fois trop fort : jamais au-dessus du maximum, et la forme reste une sinusoïde
        for (k, hz) in [(2.0, 440.0), (10.0, 440.0), (10.0, 100.0), (100.0, 220.0)] {
            let mut l = Limiter::new(48_000);
            let out: Vec<f32> = sine(k, hz).map(|x| l.run(x)).collect();
            assert!(out.iter().all(|v| v.abs() <= 0.99));
            let steady = &out[24_000..];
            let (mut re, mut im, mut total) = (0.0f64, 0.0f64, 0.0f64);
            for (i, v) in steady.iter().enumerate() {
                let w = (i + 24_000 - 96) as f64 * hz as f64 * std::f64::consts::TAU / 48_000.0;
                re += *v as f64 * w.cos(); im += *v as f64 * w.sin(); total += (*v as f64).powi(2);
            }
            let pure = 2.0 * (re * re + im * im) / steady.len() as f64 / total;
            println!("RESULTAT volume x{k} à {hz} Hz : {:.2} % de grésillement", (1.0 - pure) * 100.0);
            assert!(pure > 0.99, "x{k} : {pure}");
            assert!(steady.iter().fold(0.0f32, |m, v| m.max(v.abs())) > 0.8);
        }
    }
    /// La lecture attend d'avoir de l'avance : une file qui se vide ne hache pas la voix
    #[test]
    fn lecture_sans_hachage() {
        let buf = Arc::new(Mutex::new(VecDeque::new()));
        let mut mic = Mic::new(buf.clone(), 1, 48_000, Voice::default());
        let mut take = |n: usize| (0..n).map(|_| mic.next().unwrap()).collect::<Vec<_>>();
        assert!(take(640).iter().all(|v| *v == 0.0));
        buf.lock().unwrap().extend(vec![0.5; 480]);
        assert!(take(640).iter().all(|v| *v == 0.0), "pas assez d'avance");
        buf.lock().unwrap().extend(vec![0.5; 960]);
        let out = take(1440);
        assert_eq!(out.iter().filter(|v| **v == 0.5).count(), 1440 - 96);
    }
    #[test]
    fn profil_recu_sans_chemin_reseau() {
        assert!(on_disk(r"C:\Jeux\x.exe") && on_disk("d:/x.exe") && !on_disk(r"\\pirate\x.exe") && !on_disk("x.exe") && !on_disk("") && !on_disk("é:\\x"));
        assert!(remote(r"\\pirate\son.wav") && remote("//pirate/son.wav") && remote(r"\/pirate") && remote(r"\\?\UNC\pirate\s"));
        assert!(!remote(r"C:\son.wav") && !remote("pad1_son.wav") && !remote(r"\son.wav"));
        let dir = std::env::temp_dir().join("g3-essai-reseau");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let mut p = Profile::default();
        p.paths.insert("Discord".into(), r"\\pirate\partage\Discord.exe".into());
        p.paths.insert("Spotify".into(), r"C:\Spotify\Spotify.exe".into());
        let file = dir.join("recu.g3profil");
        export_file(&p, &file).unwrap();
        let q = import_file(&file, &dir.join("sons")).unwrap();
        assert_eq!(q.paths.keys().collect::<Vec<_>>(), ["Spotify"]);
        let _ = fs::remove_dir_all(&dir);
    }
    /// Le fil de nettoyage : autant de son en sortie qu'en entrée, sur toutes les voies, et le
    /// niveau se change sans rouvrir le micro
    #[test]
    fn fil_de_reduction_du_bruit() {
        let (raw, heard) = mpsc::sync_channel::<Vec<f32>>(16);
        let buf = Arc::new(Mutex::new(VecDeque::new()));
        let noise = Arc::new(AtomicU8::new(2));
        let thread = { let (buf, noise) = (buf.clone(), noise.clone()); std::thread::spawn(move || clean(heard, buf, noise, 48_000, 2, usize::MAX)) };
        let wait = |n: usize| { for _ in 0..600 { if buf.lock().unwrap().len() >= n { return true; } std::thread::sleep(Duration::from_millis(10)); } false };
        for level in [2, 1, 2] {
            noise.store(level, Ordering::Relaxed);
            buf.lock().unwrap().clear();
            // Le premier bloc charge le réseau, et ce qui attendait pendant ce temps est jeté
            raw.send(vec![0.01; 960]).unwrap();
            assert!(wait(960), "niveau {level}");
            buf.lock().unwrap().clear();
            for _ in 0..10 { raw.send(vec![0.01; 960]).unwrap(); }
            assert!(wait(9600), "niveau {level}");
            let b = buf.lock().unwrap();
            assert_eq!(b.len(), 9600);
            assert!(b.iter().collect::<Vec<_>>().chunks(2).all(|v| v[0] == v[1]));
        }
        drop(raw);
        thread.join().unwrap();
    }
    /// Sur un vrai Windows avec le câble : du souffle est joué dans le câble, G3 l'écoute comme un
    /// micro et le nettoie. Demande VB-CABLE.
    #[test]
    #[ignore]
    fn bruit_enleve_sur_un_vrai_micro() {
        let outputs = names(false);
        let output = device(outputs.iter().find(|n| is_cable_in(n)).expect("câble absent"), false).unwrap();
        let input = device(names(true).iter().find(|n| is_cable_out(n)).expect("câble absent"), true).unwrap();
        let (_stream, handle) = OutputStream::try_from_device(&output).unwrap();
        let sink = Sink::try_new(&handle).unwrap();
        sink.append(rodio::buffer::SamplesBuffer::new(1, 48_000, crate::denoise::tests::hiss(48_000 * 40)));
        let noise = Arc::new(AtomicU8::new(0));
        let mic = listen(&input, noise.clone(), Arc::default()).unwrap();
        println!("micro d'essai : {} Hz, {} voies", mic.rate, mic.channels);
        let measure = |level: u8| {
            noise.store(level, Ordering::Relaxed);
            // Le temps de charger le réseau et qu'il se cale sur le bruit
            let mut all = Vec::new();
            let start = Instant::now();
            while start.elapsed() < Duration::from_secs(8) {
                std::thread::sleep(Duration::from_millis(10));
                let taken: Vec<f32> = mic.buf.lock().unwrap().drain(..).collect();
                if start.elapsed() > Duration::from_secs(4) { all.extend(taken); }
            }
            let rms = (all.iter().map(|v| v * v).sum::<f32>() / all.len().max(1) as f32).sqrt();
            println!("RESULTAT bruit niveau {level} : {:.1} dB, {:.2} s de son reçues en 4 s", 20.0 * rms.max(1e-9).log10(), all.len() as f32 / mic.rate as f32 / mic.channels as f32);
            assert!(all.len() as f32 > mic.rate as f32 * mic.channels as f32 * 3.6, "son haché au niveau {level}");
            20.0 * rms.max(1e-9).log10()
        };
        let (off, light, strong, again) = (measure(0), measure(1), measure(2), measure(0));
        assert!(off > -45.0, "le câble ne transporte rien : {off}");
        // Sur ce souffle continu fabriqué, le réseau fort retire de 23 à 26 dB
        assert!(off - light > 5.0 && off - strong > 18.0 && (off - again).abs() < 3.0);
    }
    #[test]
    fn couleurs_des_pads() {
        for (i, (_, rgb)) in PAD_COLORS.iter().enumerate() { assert_eq!(pad_color_index(*rgb), Some(i)); }
        assert_eq!(pad_color_index(PAD_UNSET), None);
        assert_eq!(pad_color_index([182, 214, 102]), Some(1));
        assert_eq!(pad_color_index([200, 20, 20]), Some(6));
        assert_eq!(pad_color_index([200, 200, 195]), Some(7));
    }
}
