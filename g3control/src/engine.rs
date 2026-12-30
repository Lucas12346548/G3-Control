//! Un seul fil : table G3 (HID), volumes Windows (WASAPI) et soundboard.
//! Il continue à tourner quand la fenêtre est réduite.
use std::{collections::HashSet, sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed}};
use crate::sound::{data_dir, is_virtual, pad_color_index, write_profile, Audio, Profile};
use hidapi::{HidApi, HidDevice};
use std::{collections::{BTreeMap, HashMap}, path::PathBuf, sync::{mpsc::Receiver, Arc, Mutex}, thread, time::{Duration, Instant}};
use windows::core::{Interface, PCWSTR, PWSTR};
use windows::Win32::UI::Shell::PropertiesSystem::PROPERTYKEY;
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::Media::Audio::{*, Endpoints::*};
use windows::Win32::System::{Com::*, Threading::*, ProcessStatus::*};

pub const MASTER: &str = "Volume principal";
pub const MICRO: &str = "Micro Windows";
/// Début du nom d'un micro choisi sur une piste, suivi du nom du périphérique
pub const MIC_PREFIX: &str = "Micro : ";

#[derive(Default)]
pub struct Shared {
    pub p: Profile,
    /// Mode jeu : la fenêtre doit se fermer
    pub hide: bool,
    pub connected: bool,
    pub level: [u8; 4],
        pub peak: [f32; 4],
    pub apps: Vec<String>,
    pub playing: [bool; 4],
    /// Début de lecture et durée de chaque son, pour la bordure des pads
    pub started: [Option<Instant>; 4],
    pub durations: HashMap<PathBuf, f32>,
    /// Chemin du .exe de chaque application ouverte, pour son icône
    pub paths: BTreeMap<String, String>,
    pub msg: String,
    pub cpu: f32,
    pub ram: f32,
    /// Ce que G3 envoie de ta voix (0 à 1), et où Discord enregistre
    pub voice: f32,
    pub discord: Option<bool>,
}
pub enum Cmd { Level(usize, u8), Mute(usize), ToMic(usize), Assigned(usize), Release(usize, String), Play(usize), Stop, Reopen, Volumes, Device, Clean, PadColors, Reconnect, Quit, LedTest(Option<usize>), Diag(usize), DiagSeen(usize, [bool; 4]) }

// Protocole HID de la G3, tel que documenté par le projet KallePears/G3Mixer
fn frame(cmd: u8, addr: u16, value: Option<u16>) -> [u8; 65] {
    let mut v = vec![0xc4, 0, 0, 0, cmd];
    v.extend(addr.to_le_bytes());
    if let Some(x) = value { v.extend(x.to_le_bytes()); }
    let len = (v.len() + 2) as u16;
    v[1..3].copy_from_slice(&len.to_le_bytes());
    let sum = v.iter().fold(0u16, |a, b| a.wrapping_add(*b as u16));
    v.extend(0u16.wrapping_sub(sum).to_le_bytes());
    let mut out = [0; 65];
    out[1..=v.len()].copy_from_slice(&v);
    out
}
/// Journal des échanges utiles au diagnostic du Mute (effacé à chaque lancement)
pub fn journal(line: String) {
    use std::io::Write;
    rotate(&data_dir().join("journal_hid.txt"), 200_000);
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(data_dir().join("journal_hid.txt")) { let _ = writeln!(f, "{line}"); }
}
/// Au-delà de `max` octets le fichier devient « _precedent » et un nouveau commence :
/// le journal ne grossit pas sans fin, et les dernières lignes (un plantage) sont toujours écrites
fn rotate(file: &std::path::Path, max: u64) {
    if std::fs::metadata(file).map_or(false, |m| m.len() > max) { let _ = std::fs::rename(file, file.with_file_name("journal_precedent.txt")); }
}
/// Même commande que MAONO Arena 3.3.2 : 0x203e + 3 × piste, 1 = coupé, 2 = actif.
/// Sur la table testée, écrire une piste peut agir aussi sur les voyants suivants :
/// on envoie donc toujours les 4 états, de la piste 1 à la piste 4.
fn light(d: &HidDevice, states: [bool; 4]) -> bool {
    let mut ok = true;
    for i in 0..4 {
        ok &= write(d, 0x203e + 3 * i as u16, if states[i] { 1 } else { 2 });
        thread::sleep(Duration::from_millis(7));
    }
    journal(format!("envoi voyants {states:?}"));
    ok
}
fn mute_leds(d: &HidDevice, p: &Profile, sent: &mut Option<[bool; 4]>) {
    if p.mute_light && *sent != Some(p.mutes) && light(d, p.mutes) { *sent = Some(p.mutes); }
}
/// Étapes du diagnostic : (piste, valeur) écrites dans l'ordre. 1 = coupé, 2 = actif.
pub const DIAG: [&[(u16, u16)]; 6] = [
    &[(0, 2), (1, 2), (2, 2), (3, 2)],
    &[(0, 1)],
    &[(1, 2), (2, 2), (3, 2)],
    &[(0, 2), (1, 2), (2, 2), (3, 2), (1, 1)],
    &[(0, 2)],
    &[(0, 2), (1, 2), (2, 2), (3, 2), (0, 1), (1, 0), (2, 0), (3, 0)],
];
fn write(d: &HidDevice, addr: u16, value: u16) -> bool {
    let ok = d.write(&frame(3, addr, Some(value))).is_ok();
    thread::sleep(Duration::from_millis(3));
    ok
}
/// La table n'utilise pas l'ordre des couleurs de l'écran. Correspondance relevée dans MAONO Arena :
/// orange, jaune, vert, bleu, violet, rose, rouge, blanc.
fn led_color(color: u8) -> u16 { [0, 1, 4, 6, 5, 2, 3, 7][color.min(7) as usize] }
/// Couleur des 4 pads, comme MAONO Arena 3.3.2 : 0x2049 + 3 × pad, valeur 0 à 7.
/// L'appui sur le même pad arrive deux adresses plus loin (0x204b + 3 × pad).
fn pad_colors(d: &HidDevice, p: &Profile) {
    let colors = std::array::from_fn::<_, 4, _>(|i| pad_color_index(p.pads[i].color));
    for (i, c) in colors.iter().enumerate() {
        if let Some(c) = c { write(d, 0x2049 + 3 * i as u16, *c as u16); }
    }
    journal(format!("envoi couleurs pads {colors:?}"));
}
fn settings(d: &HidDevice, p: &Profile) {
    pad_colors(d, p);
    // ring : 0 éteint, 1 réactif au son, 2 fixe, 3 respiration
    let effect = match p.ring { 2 => 3 + p.color, 3 => 7 + p.color, _ => 0 };
    for (a, v) in [(0x2023, p.brightness as u16), (0x2022, (p.ring > 0) as u16), (0x2024, effect as u16),
                   (0x2027, p.live as u16), (0x2029, p.personal as u16), (0x2028, p.chat as u16),
                   (0x203b, led_color(p.muted)), (0x203c, led_color(p.unmuted)),
                   (0x2056, p.keys_white as u16), (0x205b, p.keys_white as u16), (0x2058, p.monitor as u16), (0x205e, p.noise as u16)] { write(d, a, v); }
}
fn open() -> Option<HidDevice> {
    let api = HidApi::new().ok()?;
    let found = api.device_list().find(|d| d.vendor_id() == 0x352f && d.product_id() == 0x0010 && d.interface_number() == 6)?;
    let d = found.open_device(&api).ok()?;
    for (a, v) in [(0x100b, 1), (0x2102, 0), (0x2103, 0)] { write(&d, a, v); }
    for i in 0..4 { let _ = d.write(&frame(4, 0x202e + 3 * i, None)); thread::sleep(Duration::from_millis(3)); }
    Some(d)
}
fn release(d: &HidDevice) { for (a, v) in [(0x100b, 0), (0x2102, 100), (0x2103, 100)] { write(d, a, v); } }

#[derive(Clone)]
enum Target { App(ISimpleAudioVolume, Option<IAudioMeterInformation>), End(IAudioEndpointVolume, Option<IAudioMeterInformation>) }
impl Target {
    unsafe fn get(&self) -> Option<u8> {
        let v = match self { Target::App(v, _) => v.GetMasterVolume(), Target::End(v, _) => v.GetMasterVolumeLevelScalar() };
        v.ok().map(|x| (x * 100.0).round() as u8)
    }
    unsafe fn set(&self, level: u8, mute: bool) {
        let x = level.min(100) as f32 / 100.0;
        let n = std::ptr::null();
        match self {
            Target::App(v, _) => { let _ = v.SetMasterVolume(x, n); let _ = v.SetMute(mute, n); }
            Target::End(v, _) => { let _ = v.SetMasterVolumeLevelScalar(x, n); let _ = v.SetMute(mute, n); }
        }
    }
    unsafe fn unmute(&self) {
        let n = std::ptr::null();
        match self { Target::App(v, _) => { let _ = v.SetMute(false, n); } Target::End(v, _) => { let _ = v.SetMute(false, n); } }
    }
    unsafe fn muted(&self) -> Option<bool> {
        let v = match self { Target::App(v, _) => v.GetMute(), Target::End(v, _) => v.GetMute() };
        v.ok().map(|b| b.as_bool())
    }
    unsafe fn peak(&self) -> f32 {
        let (Target::App(_, m) | Target::End(_, m)) = self;
        m.as_ref().and_then(|m| m.GetPeakValue().ok()).unwrap_or(0.0)
    }
}
pub unsafe fn process_name(pid: u32) -> Option<(String, String)> {
    if pid == 0 { return Some(("Sons système".into(), String::new())); }
    let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
    let mut buf = [0u16; 520];
    let mut len = buf.len() as u32;
    let r = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len);
    let _ = CloseHandle(h);
    r.ok()?;
    let path = String::from_utf16_lossy(&buf[..len as usize]);
    Some((path.rsplit('\\').next()?.trim_end_matches(".exe").to_string(), path.clone()))
}
/// Windows prévient quand une application ouvre un son : fenêtre cachée, on ne relit plus tout sans arrêt
static NEW_SESSION: AtomicBool = AtomicBool::new(true);
#[windows::core::implement(IAudioSessionNotification)]
struct Watch;
impl IAudioSessionNotification_Impl for Watch_Impl {
    fn OnSessionCreated(&self, _: Option<&IAudioSessionControl>) -> windows::core::Result<()> { NEW_SESSION.store(true, Relaxed); Ok(()) }
}
struct Watched { m: IAudioSessionManager2, watch: Option<IAudioSessionNotification> }
impl Drop for Watched {
    fn drop(&mut self) { if let Some(w) = &self.watch { unsafe { let _ = self.m.UnregisterSessionNotification(w); } } }
}
/// Windows prévient quand un périphérique apparaît, disparaît ou devient celui par défaut :
/// la liste n'est plus relue toutes les 3 secondes pour le savoir.
static DEVICES: AtomicU32 = AtomicU32::new(0);
fn devices_changed() -> windows::core::Result<()> { DEVICES.fetch_add(1, Relaxed); Ok(()) }
#[windows::core::implement(IMMNotificationClient)]
struct Plugged;
impl IMMNotificationClient_Impl for Plugged_Impl {
    fn OnDeviceStateChanged(&self, _: &PCWSTR, _: DEVICE_STATE) -> windows::core::Result<()> { devices_changed() }
    fn OnDeviceAdded(&self, _: &PCWSTR) -> windows::core::Result<()> { devices_changed() }
    fn OnDeviceRemoved(&self, _: &PCWSTR) -> windows::core::Result<()> { devices_changed() }
    fn OnDefaultDeviceChanged(&self, _: EDataFlow, _: ERole, _: &PCWSTR) -> windows::core::Result<()> { devices_changed() }
    // Les volumes passent par ici sans arrêt : ils ne changent rien à la liste
    fn OnPropertyValueChanged(&self, _: &PCWSTR, _: &PROPERTYKEY) -> windows::core::Result<()> { Ok(()) }
}
/// À garder tant que le moteur tourne
unsafe fn watch_devices() -> Option<(IMMDeviceEnumerator, IMMNotificationClient)> {
    let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
    let client: IMMNotificationClient = Plugged.into();
    e.RegisterEndpointNotificationCallback(&client).ok()?;
    Some((e, client))
}
/// Change dès qu'on branche ou débranche. Sans avertissement de Windows, la liste est relue.
fn device_state(watched: bool) -> String { if watched { DEVICES.load(Relaxed).to_string() } else { crate::auto::signature() } }

/// Objets Windows gardés d'une recherche à l'autre. Les recréer toutes les 2 secondes
/// faisait monter la mémoire du programme sans fin.
#[derive(Default)]
struct Cache { key: String, built: Option<Instant>, listed: Option<Instant>, ends: Vec<(String, Target)>, managers: Vec<Watched>, apps: Vec<(String, Target)>, seen: HashSet<(String, u32)>, mics: Vec<String> }

unsafe fn end_target(d: &IMMDevice) -> windows::core::Result<Target> { Ok(Target::End(d.Activate(CLSCTX_ALL, None)?, d.Activate(CLSCTX_ALL, None).ok())) }

unsafe fn rebuild(c: &mut Cache, mic: &str, wanted: &[String]) -> windows::core::Result<()> {
    (c.ends, c.managers, c.apps, c.mics, c.listed) = Default::default();
    let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
    for (name, flow) in [(MASTER, eRender), (MICRO, eCapture)] {
        let found = if flow == eCapture { crate::auto::real_mic(mic) } else { e.GetDefaultAudioEndpoint(flow, eConsole).ok() };
        if let Some(d) = found { c.ends.push((name.to_string(), end_target(&d)?)); }
    }
    // Les vrais micros branchés (pas le câble virtuel)
    let captures = e.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE)?;
    let mut seen = Vec::new();
    for i in 0..captures.GetCount()? {
        let d = captures.Item(i)?;
        let Some(name) = crate::auto::name_of(&d) else { continue };
        seen.push(if is_virtual(&name) { format!("{name} (virtuel, caché)") } else { name.clone() });
        if is_virtual(&name) { continue }
        let name = format!("{MIC_PREFIX}{name}");
        if wanted.contains(&name) { if let Ok(t) = end_target(&d) { c.ends.push((name.clone(), t)); } }
        c.mics.push(name);
    }
    // Pour comprendre un micro qui manque : la liste vue par Windows, notée quand elle change
    static SEEN: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    let seen = seen.join(" | ");
    if let Ok(mut last) = SEEN.lock() { if *last != seen { journal(format!("micros actifs dans Windows : {seen}")); *last = seen; } }
    Ok(())
}
/// Les gestionnaires de sessions de chaque sortie : c'est par eux qu'on voit les applications
unsafe fn managers() -> windows::core::Result<Vec<Watched>> {
    let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
    let all = e.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
    let mut out = Vec::new();
    for i in 0..all.GetCount()? {
        if let Ok(m) = all.Item(i)?.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) {
            let watch: IAudioSessionNotification = Watch.into();
            let watch = m.RegisterSessionNotification(&watch).is_ok().then_some(watch);
            out.push(Watched { m, watch });
        }
    }
    Ok(out)
}
/// Cibles pilotables, et noms à proposer dans le choix d'une piste
unsafe fn scan(cache: &mut Cache, shown: bool, active: bool, devices: String, mic: &str, wanted: &[String], pids: &mut HashMap<u32, (String, String)>, paths: &mut BTreeMap<String, String>) -> (Vec<(String, Target)>, Vec<String>, Vec<String>) {
    // Un périphérique gardé qui ne répond plus (pilote relancé) est repris tout de suite
    if cache.ends.iter().any(|(_, t)| t.get().is_none()) { cache.key.clear(); }
    let key = format!("{devices}|{mic}|{wanted:?}");
    // Reconstruit quand un périphérique change, et de toute façon toutes les 10 minutes
    if cache.key != key || cache.built.map_or(true, |t| t.elapsed() > Duration::from_secs(600)) {
        let done = rebuild(cache, mic, wanted).is_ok();
        cache.key = if done { key } else { String::new() };
        cache.built = Some(Instant::now());
    }
    // Sans avertissement de Windows, les sorties sont reprises toutes les 10 secondes pour ne rien oublier
    let told = !cache.managers.is_empty() && cache.managers.iter().all(|w| w.watch.is_some());
    let old = |secs| cache.listed.map_or(true, |t| t.elapsed() > Duration::from_secs(secs));
    if !told && old(10) {
        cache.managers = managers().unwrap_or_default();
        NEW_SESSION.store(true, Relaxed);
    }
    // La liste des applications n'est relue que si la fenêtre est visible, si Windows annonce
    // une nouvelle, ou une fois par minute : la relire sans arrêt faisait monter la mémoire
    let asked = NEW_SESSION.swap(false, Relaxed);
    let mut fresh = Vec::new();
    if active || asked || !told || old(if shown { 10 } else { 60 }) {
        cache.listed = Some(Instant::now());
        let mut seen = HashSet::new();
        cache.apps.clear();
        for w in &cache.managers {
            let Ok(list) = w.m.GetSessionEnumerator() else { continue };
            for j in 0..list.GetCount().unwrap_or(0) {
                let Ok(c) = list.GetSession(j) else { continue };
                let Ok(c2) = c.cast::<IAudioSessionControl2>() else { continue };
                let Ok(pid) = c2.GetProcessId() else { continue };
                let Some((name, path)) = pids.get(&pid).cloned().or_else(|| { let n = process_name(pid)?; pids.insert(pid, n.clone()); Some(n) }) else { continue };
                if !path.is_empty() { paths.insert(name.clone(), path); }
                if !cache.seen.contains(&(name.clone(), pid)) { fresh.push(name.clone()); }
                seen.insert((name.clone(), pid));
                if let Ok(v) = c.cast() { cache.apps.push((name, Target::App(v, c.cast().ok()))); }
            }
        }
        cache.seen = seen;
    }
    let mut out = cache.ends.clone();
    out.extend(cache.apps.iter().cloned());
    let mut names: Vec<String> = out.iter().map(|t| t.0.clone()).chain(cache.mics.iter().cloned()).collect();
    names.sort(); names.dedup();
    (out, names, fresh)
}

/// Mémoire privée résidente en octets : la colonne « Mémoire » du Gestionnaire des tâches
unsafe fn private_bytes() -> Option<usize> {
    let mut pages = vec![0usize; 1 << 14];
    QueryWorkingSet(GetCurrentProcess(), pages.as_mut_ptr() as *mut _, (pages.len() * std::mem::size_of::<usize>()) as u32).ok()?;
    let count = pages[0].min(pages.len() - 1);
    // bit 8 : page partagée avec d'autres programmes
    Some(pages[1..=count].iter().filter(|p| **p & 0x100 == 0).count() * 4096)
}
/// Fenêtre fermée : Windows reprend les pages qui ne servent pas, comme dans Zonshot.
/// Celles dont le logiciel a encore besoin reviennent toutes seules.
fn trim_memory() {
    use windows::Win32::System::Memory::{GetProcessHeap, HeapCompact, HEAP_FLAGS};
    use windows::Win32::System::Threading::SetProcessWorkingSetSize;
    unsafe {
        if let Ok(h) = GetProcessHeap() { HeapCompact(h, HEAP_FLAGS(0)); }
        let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
    }
}
/// Temps CPU consommé (secondes) et mémoire du programme (Mo)
fn usage() -> (f32, f32) {
    unsafe {
        let p = GetCurrentProcess();
        let (mut a, mut b, mut k, mut u) = Default::default();
        let _ = GetProcessTimes(p, &mut a, &mut b, &mut k, &mut u);
        let secs = |t: windows::Win32::Foundation::FILETIME| (((t.dwHighDateTime as u64) << 32) | t.dwLowDateTime as u64) as f64 / 1e7;
        let mut m = PROCESS_MEMORY_COUNTERS::default();
        let _ = GetProcessMemoryInfo(p, &mut m, std::mem::size_of_val(&m) as u32);
        ((secs(k) + secs(u)) as f32, private_bytes().unwrap_or(m.WorkingSetSize) as f32 / 1_048_576.0)
    }
}
pub fn run(shared: Arc<Mutex<Shared>>, rx: Receiver<Cmd>, wake: impl Fn()) {
    let started = Instant::now();
    let mut logged = None::<Instant>;
    let mut reports: Vec<([u8; 65], usize)> = Vec::with_capacity(32);
    let mut cmds: Vec<Cmd> = Vec::with_capacity(32);
    let mut sent_level: [Option<u8>; 4] = [None; 4];
    let mut sent_led: Option<[bool; 4]> = None;
    let mut pids = HashMap::new();
    let mut last_purge = Instant::now();
    let _ = std::fs::create_dir_all(data_dir());
    let mut seen_mute: [Option<bool>; 4] = [None; 4];
    let (mut last_cpu, mut last_measure) = (usage().0, Instant::now());
    let (mut saved, mut last_save, mut last_audio) = (None::<Profile>, Instant::now(), Instant::now());
    let (mut next_trim, mut trimmed) = (Instant::now() + Duration::from_secs(5), false);
    let mut last_game = Instant::now();
    let (mut last_discord, mut told_discord) = (None::<Instant>, None);
    let (mut heard_before, mut tapped, mut last_roots) = (HashSet::new(), HashSet::new(), Instant::now());
    unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
    let watch = unsafe { watch_devices() };
    let watched = watch.is_some();
    let mut tried = u32::MAX;
    let (mut audio, msg) = {
        let mut s = shared.lock().unwrap();
        crate::auto::prepare(&mut s.p);
        let (audio, msg) = Audio::open(&s.p);
        crate::auto::sync(&mut s.p, audio.mic.is_some());
        (audio, msg)
    };
    shared.lock().unwrap().msg = msg;
    let mut dev: Option<HidDevice> = None;
    let mut targets: Vec<(String, Target)> = Vec::new();
    let mut cache = Cache::default();
    // Dernière liste des périphériques vue par la surveillance du son
    let (mut seen_devices, mut last_check) = (String::new(), Instant::now());
    let (mut last_scan, mut last_sync, mut last_open) = (None::<Instant>, Instant::now(), None::<Instant>);
    let mut seen: [Option<u8>; 4] = [None; 4];
    let (mut stale, mut last_meter) = (false, None::<Instant>);
    let mut pressed: [Option<Instant>; 4] = [None; 4];
    let due = |t: Option<Instant>, ms| t.map_or(true, |t| t.elapsed() > Duration::from_millis(ms));
    loop {
        let mut apply = [false; 4];
        let mut changed = false;
        // Niveaux sonores qui ont bougé : ceux des pistes, et celui de la voix
        let (mut peaks, mut spoke) = (false, false);
        let shown = crate::tray::visible();
        // Fenêtre ouverte mais pas active (tu joues sur l'autre écran) : le moteur va moins vite
        let active = shown && crate::tray::focused();
        // Table absente : on la recherche quand Windows annonce un nouveau périphérique, sinon toutes les 5 secondes.
        // La recherche parcourt tous les appareils USB : la faire sans arrêt coûtait du processeur.
        if dev.is_none() && due(last_open, if shown || DEVICES.load(Relaxed) != tried { 1500 } else { 5000 }) { tried = DEVICES.load(Relaxed); dev = open(); last_open = Some(Instant::now());
            if let Some(d) = &dev { let s = shared.lock().unwrap(); settings(d, &s.p);
                sent_led = None; sent_level = [None; 4]; mute_leds(d, &s.p, &mut sent_led); } }
        let mut lost = false;
        reports.clear();
        match &dev {
            Some(d) => {
                // La lecture rend la main dès que la table parle : attendre plus longtemps ne la ralentit pas
                let mut wait = if active { 20 } else if shown { 100 } else { 250 };
                while reports.len() < 32 {
                    let mut buf = [0u8; 65];
                    match d.read_timeout(&mut buf, wait) {
                        Ok(0) => break,
                        Ok(n) => { reports.push((buf, n)); wait = 0; }
                        Err(_) => { lost = true; break; }
                    }
                }
            }
            None => thread::sleep(Duration::from_millis(if active { 100 } else { 300 })),
        }
        cmds.extend(rx.try_iter());
        for &(buf, n) in &reports {
        // Réponses et évènements : C4, longueur, commande, puis paires adresse/valeur
        let b = if buf[0] != 0xc4 && buf[1] == 0xc4 { &buf[1..] } else { &buf[..] };
        if n >= 9 && b[0] == 0xc4 && (b[4] == 3 || b[4] == 4) {
            let end = (u16::from_le_bytes([b[1], b[2]]) as usize).max(11).min(b.len()) - 2;
            let mut o = 5;
            let mut presses = Vec::new();
            while o + 4 <= end {
                let (a, v) = (u16::from_le_bytes([b[o], b[o + 1]]), u16::from_le_bytes([b[o + 2], b[o + 3]]));
                o += 4;
                for i in 0..4u16 {
                    if a == 0x202e + 3 * i { cmds.push(Cmd::Level(i as usize, v.min(100) as u8)); }
                    if a == 0x203f + 3 * i && v == 1 { presses.push(i as usize); }
                    if a == 0x204b + 3 * i && v == 1 { cmds.push(Cmd::Play(i as usize)); }
                }
                let mut s = shared.lock().unwrap();
                match (a, v) {
                    (0x2059, 2) => { s.p.monitor = !s.p.monitor; cmds.push(Cmd::Device); }
                    (0x205f, 2) => { s.p.noise = (s.p.noise + 1) % 3; cmds.push(Cmd::Device); }
                    (0x202b, 1) => cmds.push(Cmd::Device),
                    _ => {}
                }
            }
            if presses.len() == 1 { cmds.push(Cmd::Mute(presses[0])); }
        }
        if n >= 9 && b[0] == 0xc4 && (0x203e..=0x204a).any(|a: u16| b[..n.min(b.len())].windows(2).any(|w| w == a.to_le_bytes())) {
            journal(format!("reçu {:02x?}", &b[..24.min(b.len())]));
        }
        }
        for cmd in cmds.drain(..) {
            changed = true;
            let mut s = shared.lock().unwrap();
            match cmd {
                Cmd::Level(i, v) => { s.level[i] = v; apply[i] = true; }
                Cmd::Mute(i) => { s.p.mutes[i] = !s.p.mutes[i]; apply[i] = true;
                    if let Some(d) = &dev { mute_leds(d, &s.p, &mut sent_led); } }
                Cmd::Assigned(i) => { apply[i] = true; seen[i] = None; seen_mute[i] = None; last_scan = None; }
                // Le son de la piste part (ou ne part plus) dans le micro
                Cmd::ToMic(i) => {
                    let on = !s.p.to_mic[i];
                    if on && !is_virtual(&s.p.output) { s.msg = "Il faut le câble virtuel : va dans la page Soundboard".into(); continue; }
                    s.p.to_mic[i] = on;
                    s.msg = if on { format!("Piste {} envoyée dans ton micro. Coupe la suppression du bruit dans Discord.", i + 1) } else { format!("Piste {} retirée de ton micro", i + 1) };
                    // Les amis doivent aussi entendre la voix : le mélange est activé
                    if on && !s.p.mic_on && !s.p.input.is_empty() {
                        s.p.mic_on = true;
                        drop(std::mem::take(&mut audio));
                        let r = Audio::open(&s.p); audio = r.0;
                        if !r.1.is_empty() { s.msg = r.1; }
                        crate::auto::sync(&mut s.p, audio.mic.is_some());
                    }
                }
                // Retiré d'une piste coupée : on rend le son, sinon le micro resterait muet sans bouton
                Cmd::Release(t, name) => {
                    if s.p.assign[t].is_empty() { s.p.to_mic[t] = false; }
                    if s.p.mutes[t] { for (n, target) in &targets { if *n == name { unsafe { target.unmute() } } } }
                    if s.p.assign[t].is_empty() && s.p.mutes[t] { s.p.mutes[t] = false; if let Some(d) = &dev { mute_leds(d, &s.p, &mut sent_led); } }
                    seen_mute[t] = None;
                }
                // Un appui lance le son, un deuxième appui pendant la lecture l'arrête.
                // Un même appui reçu deux fois de suite ne compte qu'une fois.
                Cmd::Play(i) if pressed[i].map_or(false, |t| t.elapsed() < Duration::from_millis(250)) => {}
                Cmd::Play(i) if audio.playing(i) => { pressed[i] = Some(Instant::now()); audio.stop_one(i); s.started[i] = None; }
                Cmd::Play(i) => match { pressed[i] = Some(Instant::now()); audio.play(i, &s.p) } {
                    Err(e) => s.msg = e,
                    Ok(()) => {
                        s.started[i] = Some(Instant::now());
                        // Durée calculée une seule fois, en lisant le fichier par petits morceaux
                        if let Some(file) = s.p.pads[i].file.clone().filter(|f| !s.durations.contains_key(f)) {
                            s.durations.insert(file.clone(), 0.0);
                            let shared = shared.clone();
                            thread::spawn(move || if let Some(d) = crate::sound::duration(&file) { shared.lock().unwrap().durations.insert(file, d); });
                        }
                    }
                },
                Cmd::Stop => audio.stop(),
                Cmd::LedTest(only) => if let Some(d) = &dev {
                    // None : retour à l'état réel des pistes
                    match only {
                        Some(i) => { light(d, std::array::from_fn(|k| k == i)); }
                        None => { light(d, if s.p.mute_light { s.p.mutes } else { [false; 4] }); }
                    }
                    sent_led = None;
                },
                Cmd::Diag(step) => if let Some(d) = &dev {
                    // Couleurs forcées (rouge = coupé, blanc = actif) pour lever toute ambiguïté
                    write(d, 0x203b, 3); write(d, 0x203c, 7);
                    for &(t, v) in DIAG[step] { write(d, 0x203e + 3 * t, v); thread::sleep(Duration::from_millis(40)); }
                    journal(format!("DIAG étape {} envoi (piste, valeur) {:?}", step + 1, DIAG[step]));
                    // Relecture des 4 registres : les réponses arrivent dans les lignes "reçu"
                    for t in 0..4 { let _ = d.write(&frame(4, 0x203e + 3 * t, None)); thread::sleep(Duration::from_millis(15)); }
                    sent_led = None;
                } else { s.msg = "MAONO G3 absente".into(); },
                Cmd::DiagSeen(step, seen) => journal(format!("DIAG étape {} voyants rouges vus {seen:?}", step + 1)),
                // Les anciennes sorties sont fermées avant d'en ouvrir d'autres
                Cmd::Reopen => { drop(std::mem::take(&mut audio)); crate::auto::prepare(&mut s.p); let r = Audio::open(&s.p); audio = r.0;
                    // La confirmation de l'import reste affichée si le son repart sans erreur
                    if !r.1.is_empty() || s.msg != "Profil importé" { s.msg = r.1; }
                    crate::auto::sync(&mut s.p, audio.mic.is_some()); }
                Cmd::Volumes => audio.volumes(&s.p),
                // Le nettoyage du bruit se fait sur la voix que G3 envoie dans le câble : il faut donc qu'elle y passe
                Cmd::Clean => {
                    if !is_virtual(&s.p.output) || s.p.input.is_empty() || is_virtual(&s.p.input) {
                        s.msg = "Bruit : il faut le câble virtuel et ton micro, à choisir dans la page Soundboard".into();
                    } else {
                        if !s.p.mic_on {
                            s.p.mic_on = true;
                            drop(std::mem::take(&mut audio));
                            let r = Audio::open(&s.p); audio = r.0;
                            if !r.1.is_empty() { s.msg = r.1; continue; }
                            crate::auto::sync(&mut s.p, audio.mic.is_some());
                        }
                        s.msg = "Bruit : dans Discord ou le jeu, choisis le micro CABLE Output".into();
                    }
                }
                Cmd::PadColors => if let Some(d) = &dev { pad_colors(d, &s.p); },
                Cmd::Device => { audio.volumes(&s.p); if let Some(d) = &dev { settings(d, &s.p); sent_level = [None; 4]; sent_led = None; mute_leds(d, &s.p, &mut sent_led); } }
                Cmd::Reconnect => { if let Some(d) = dev.take() { release(&d); } last_open = None; }
                Cmd::Quit => { crate::auto::restore(&mut s.p); let _ = write_profile(&data_dir().join("profile.json"), &s.p);
                    if let Some(d) = &dev { release(d); } std::process::exit(0); }
            }
        }
        if due(last_scan, if active { 2000 } else { 3000 }) {
            if last_purge.elapsed() > Duration::from_secs(60) { pids.clear(); last_purge = Instant::now(); }
            let mut paths = BTreeMap::new();
            let (mic, wanted) = { let s = shared.lock().unwrap();
                let wanted: Vec<String> = s.p.assign.iter().flatten().filter(|a| a.starts_with(MIC_PREFIX)).cloned().collect();
                (s.p.input.clone(), wanted) };
            let (found, names, fresh) = unsafe { scan(&mut cache, shown, active, device_state(watched), &mic, &wanted, &mut pids, &mut paths) };
            targets = found;
            last_scan = Some(Instant::now());
            let mut s = shared.lock().unwrap();
            // Une appli qui réapparaît reprend le niveau de sa piste
            for i in 0..4 { if s.p.assign[i].iter().any(|a| names.contains(a) && (!s.apps.contains(a) || fresh.contains(a))) && dev.is_some() { apply[i] = true; } }
            changed |= s.apps != names;
            s.apps = names;
            // On retient l'emplacement des applis choisies pour afficher leur icône même fermées
            let known: Vec<(String, String)> = s.p.assign.iter().flatten().filter_map(|a| Some((a.clone(), paths.get(a)?.clone()))).collect();
            for (a, path) in known { if s.p.paths.get(&a) != Some(&path) { s.p.paths.insert(a, path); changed = true; } }
            if !paths.is_empty() { s.paths = paths; }
        }
        for i in 0..4 {
            if !apply[i] { continue; }
            let (level, mute) = { let s = shared.lock().unwrap();
                for (name, t) in &targets { if s.p.assign[i].contains(name) { unsafe { t.set(s.level[i], s.p.mutes[i]) } } }
                (s.level[i], s.p.mutes[i]) };
            seen[i] = Some(level);
            seen_mute[i] = Some(mute);
            if let Some(d) = &dev { if sent_level[i] != Some(level) && write(d, 0x202d + 3 * i as u16, level as u16) { sent_level[i] = Some(level); } }
        }
        if last_sync.elapsed() > Duration::from_millis(if active { 100 } else if shown { 250 } else { 500 }) {
            last_sync = Instant::now();
            let mut s = shared.lock().unwrap();
            // Processus des pistes envoyées dans le micro ; « Volume principal » veut dire
            // tout sauf Discord, sinon les amis s'entendraient eux-mêmes
            let mut heard: HashSet<u32> = HashSet::new();
            for i in (0..4).filter(|&i| s.p.to_mic[i]) {
                let all = s.p.assign[i].iter().any(|a| a == MASTER);
                heard.extend(cache.seen.iter().filter(|(name, _)| s.p.assign[i].contains(name) || (all && !name.to_lowercase().contains("discord"))).map(|(_, pid)| *pid));
            }
            if heard != heard_before || last_roots.elapsed() > Duration::from_secs(10) {
                (tapped, last_roots) = (if heard.is_empty() { HashSet::new() } else { crate::capture::roots(&heard) }, Instant::now());
                heard_before = heard;
            }
            if let Some(msg) = audio.share(&s.p, &tapped) { s.msg = msg; changed = true; }
            // La barre monte d'un coup et redescend doucement
            let voice = if shown { audio.level().max(s.voice * 0.7) } else { 0.0 };
            let voice = if voice < 0.01 { 0.0 } else { voice };
            if (voice - s.voice).abs() > 0.02 || (voice == 0.0 && s.voice != 0.0) { spoke = true; s.voice = voice; }
            for i in 0..4 {
                let first = targets.iter().find(|t| s.p.assign[i].contains(&t.0)).map(|t| &t.1);
                // Volume changé dans Windows : l'écran et les LED suivent
                if let Some(now) = first.and_then(|t| unsafe { t.get() }) {
                    if seen[i].map_or(true, |old| old.abs_diff(now) > 1) {
                        seen[i] = Some(now); s.level[i] = now; changed = true;
                        if let Some(d) = &dev { if write(d, 0x202d + 3 * i as u16, now as u16) { sent_level[i] = Some(now); } }
                    }
                }
                // Mute changé depuis le mélangeur Windows : seule cette piste suit
                if let Some(m) = first.and_then(|t| unsafe { t.muted() }) {
                    if seen_mute[i] != Some(m) {
                        seen_mute[i] = Some(m);
                        if s.p.mutes[i] != m { s.p.mutes[i] = m; changed = true; if let Some(d) = &dev { mute_leds(d, &s.p, &mut sent_led); } }
                    }
                }
                let peak = if shown { targets.iter().filter(|t| s.p.assign[i].contains(&t.0)).map(|t| unsafe { t.1.peak() }).fold(0.0, f32::max) } else { 0.0 };
                if (peak - s.peak[i]).abs() > 0.04 || (peak == 0.0 && s.peak[i] != 0.0) { peaks = true; s.peak[i] = peak; }
            }
        }
        // Discord écoute-t-il le câble ou le micro directement ? Regardé seulement sur la page qui le dit.
        if shown && crate::tray::page() == 1 && due(last_discord, 3000) {
            last_discord = Some(Instant::now());
            let now = crate::auto::discord_input();
            if now != told_discord { told_discord = now; journal(format!("Discord enregistre : {}", match now { Some(true) => "le câble", Some(false) => "un micro directement", None => "rien" })); }
            let mut s = shared.lock().unwrap();
            changed |= s.discord != now;
            s.discord = now;
        }
        // Table débranchée : ses entrées et sorties audio sont à rouvrir
        if lost { dev = None; audio = Audio::default(); seen_devices.clear(); last_audio = Instant::now(); }
        if last_save.elapsed() > Duration::from_secs(1) {
            last_save = Instant::now();
            let s = shared.lock().unwrap();
            if saved.as_ref() != Some(&s.p) && write_profile(&data_dir().join("profile.json"), &s.p).is_ok() { saved = Some(s.p.clone()); }
        }
        // Au démarrage de Windows, la sortie audio peut arriver en retard
        if last_audio.elapsed() > Duration::from_secs(if audio.out.is_some() { 15 } else { 5 }) {
            last_audio = Instant::now();
            // La liste complète des périphériques n'est relue que si quelque chose a changé :
            // la relire à chaque fois coûtait du CPU et de la mémoire
            let devices = device_state(watched);
            let broken = audio.broken();
            let retry = shared.lock().unwrap().p.mic_on && audio.mic.is_none() && last_check.elapsed() > Duration::from_secs(60);
            if broken { audio = Audio::default(); }
            if broken || retry || devices != seen_devices {
                (seen_devices, last_check) = (devices, Instant::now());
                // Câble apparu après le redémarrage, micro branché en retard : tout se règle ici
                let p = { let mut s = shared.lock().unwrap(); crate::auto::prepare(&mut s.p); s.p.clone() };
                let present = !p.output.is_empty() && crate::sound::names(false).contains(&p.output);
                let mic = p.mic_on && !p.input.is_empty() && crate::sound::names(true).contains(&p.input);
                if audio.mic.is_some() && !mic { audio = Audio::default(); }
                // Un son en cours n'est jamais coupé pour réessayer d'ouvrir le micro
                if present && mic && audio.mic.is_none() && !audio.busy() { drop(std::mem::take(&mut audio)); let r = Audio::open(&p); audio = r.0; if !r.1.is_empty() { shared.lock().unwrap().msg = r.1; } }
                if !present && audio.out.is_some() { audio = Audio::default(); shared.lock().unwrap().msg = "Destination du soundboard déconnectée".into(); }
            }
            crate::auto::sync(&mut shared.lock().unwrap().p, audio.mic.is_some());
        }
        let mut s = shared.lock().unwrap();
        audio.release_if_idle(&s.p);
        let playing = std::array::from_fn(|i| audio.playing(i));
        changed |= playing != s.playing || s.connected != dev.is_some();
        s.playing = playing;
        s.connected = dev.is_some();
        drop(s);
        // Un niveau ne redessine que la page qui le montre, 15 fois par seconde au plus,
        // et 2 fois par seconde quand la fenêtre n'est pas active. Le reste ne redessine rien.
        let page = crate::tray::page();
        stale |= (peaks && page == 0) || (spoke && page == 1);
        let pause = if crate::tray::focused() { 66 } else { 500 };
        if shown && (changed || (stale && due(last_meter, pause))) { wake(); (stale, last_meter) = (false, Some(Instant::now())); }
        // Mode jeu : regardé toutes les 2 secondes, seulement fenêtre ouverte
        if shown && last_game.elapsed() > Duration::from_secs(2) {
            last_game = Instant::now();
            let mut s = shared.lock().unwrap();
            if s.p.game_mode && crate::tray::game_over_window() { s.hide = true; drop(s); wake(); }
        }
        // On s'en sert ou un son joue : on attend. Ensuite la mémoire est rendue, fenêtre ouverte ou non,
        // puis de nouveau toutes les 30 secondes si elle a regonflé.
        if crate::tray::in_use() || playing.iter().any(|&p| p) {
            (next_trim, trimmed) = (Instant::now() + Duration::from_secs(3), false);
        } else if Instant::now() >= next_trim {
            if !trimmed || unsafe { private_bytes() }.map_or(true, |b| b > if shown { 4_000_000 } else { 1_000_000 }) { trim_memory(); trimmed = true; }
            next_trim = Instant::now() + Duration::from_secs(30);
        }
        // Les mesures ne sont affichées que dans la fenêtre. Fenêtre fermée : une ligne au journal toutes les 5 minutes.
        let log_now = !shown && logged.map_or(started.elapsed() > Duration::from_secs(60), |t| t.elapsed() > Duration::from_secs(300));
        if (shown && last_measure.elapsed() > Duration::from_secs(10)) || log_now {
            let (cpu_time, ram) = usage();
            let cores = thread::available_parallelism().map_or(1, |n| n.get()) as f32;
            let cpu = (cpu_time - last_cpu) / last_measure.elapsed().as_secs_f32() / cores * 100.0;
            (last_cpu, last_measure) = (cpu_time, Instant::now());
            let mut s = shared.lock().unwrap();
            (s.cpu, s.ram) = (cpu, ram);
            if shown { wake(); }
            use std::io::Write;
            let log = data_dir().join("mesures.txt");
            if std::fs::metadata(&log).map_or(false, |m| m.len() > 100_000) { let _ = std::fs::rename(&log, data_dir().join("mesures_precedent.txt")); }
            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(log) {
                let state = if shown { "ouverte" } else { "fermée" };
                let _ = writeln!(f, "après {} min | fenêtre {state} | CPU {cpu:.1} % | RAM privée {ram:.1} Mo", started.elapsed().as_secs() / 60);
            }
            if log_now { logged = Some(Instant::now()); }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Le journal plein recommence au lieu de se taire
    #[test]
    fn journal_plein_recommence() {
        let dir = std::env::temp_dir().join("g3-essai-journal");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("journal_hid.txt");
        std::fs::write(&file, "court").unwrap();
        rotate(&file, 10);
        assert!(file.exists());
        for turn in 0..2 {
            std::fs::write(&file, vec![b'a' + turn; 20]).unwrap();
            rotate(&file, 10);
            assert!(!file.exists());
            assert_eq!(std::fs::read(dir.join("journal_precedent.txt")).unwrap(), vec![b'a' + turn; 20]);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
