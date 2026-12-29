//! Icône près de l'horloge, démarrage automatique, instance unique.
use crate::Wake;
use winit::event_loop::EventLoopProxy;
use std::{sync::{atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering}, Mutex, OnceLock}, time::Instant};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS, HANDLE, HWND, RECT};
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST};
use windows::Win32::System::Registry::{RegDeleteKeyValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ};
use windows::Win32::System::Threading::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub const TITLE: &str = "G3 Control · Mixage";
pub const MENU_TITLE: &str = "G3 Control · Menu";

fn find(title: &str) -> Option<HWND> { unsafe { FindWindowW(PCWSTR::null(), &HSTRING::from(title)).ok() } }
fn window() -> Option<HWND> { find(TITLE) }
fn open(h: Option<HWND>) -> bool { h.map_or(false, |h| unsafe { IsWindowVisible(h).as_bool() && !IsIconic(h).as_bool() }) }
/// La fenêtre principale ou le menu est à l'écran. La boucle des fenêtres le note ici :
/// le demander à Windows 40 fois par seconde coûtait du processeur.
static SHOWN: AtomicBool = AtomicBool::new(false);
pub fn visible() -> bool { SHOWN.load(Ordering::Relaxed) }
pub fn set_visible(on: bool) { SHOWN.store(on, Ordering::Relaxed); }
/// Fenêtre active, page affichée et dernière action de l'utilisateur : le moteur s'en sert pour
/// redessiner le moins possible et rendre la mémoire quand on ne s'en sert pas
static FOCUS: AtomicBool = AtomicBool::new(false);
static PAGE: AtomicUsize = AtomicUsize::new(0);
static TOUCHED: AtomicU64 = AtomicU64::new(0);
fn clock() -> u64 { static START: OnceLock<Instant> = OnceLock::new(); START.get_or_init(Instant::now).elapsed().as_millis() as u64 }
pub fn touch() { TOUCHED.store(clock(), Ordering::Relaxed); }
pub fn set_focus(on: bool) { FOCUS.store(on, Ordering::Relaxed); if on { touch(); } }
pub fn focused() -> bool { FOCUS.load(Ordering::Relaxed) }
pub fn set_page(page: usize) { PAGE.store(page, Ordering::Relaxed); }
pub fn page() -> usize { PAGE.load(Ordering::Relaxed) }
/// Quelqu'un s'en sert : fenêtre à l'écran, active, et touchée depuis moins de 8 secondes
pub fn in_use() -> bool { visible() && focused() && clock().saturating_sub(TOUCHED.load(Ordering::Relaxed)) < 8000 }
/// Mode jeu : un programme en plein écran sans barre de titre est devant, sur l'écran de la fenêtre de G3
pub fn game_over_window() -> bool {
    let main = window();
    if !open(main) { return false; }
    unsafe {
        let front = GetForegroundWindow();
        let mut pid = 0;
        GetWindowThreadProcessId(front, Some(&mut pid));
        if front.0.is_null() || pid == std::process::id() || GetWindowLongW(front, GWL_STYLE) as u32 & WS_CAPTION.0 == WS_CAPTION.0 { return false; }
        // Le Bureau couvre aussi tout l'écran
        let mut class = [0u16; 32];
        let n = GetClassNameW(front, &mut class) as usize;
        if matches!(String::from_utf16_lossy(&class[..n]).as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd") { return false; }
        let screen = MonitorFromWindow(front, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        let mut r = RECT::default();
        if !GetMonitorInfoW(screen, &mut info).as_bool() || GetWindowRect(front, &mut r).is_err() { return false; }
        let m = info.rcMonitor;
        r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom && main.map_or(false, |h| MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST) == screen)
    }
}

/// Écrit directement dans le registre : lancer reg.exe deux fois figeait le menu sur les vieux PC
pub fn set_autostart(on: bool) {
    const NAME: PCWSTR = w!("G3Control");
    let run = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
    let own = w!("Software\\G3Control");
    let write = |key: PCWSTR, name: PCWSTR, value: &str| {
        let data: Vec<u16> = value.encode_utf16().chain([0]).collect();
        unsafe { let _ = RegSetKeyValueW(HKEY_CURRENT_USER, key, name, REG_SZ.0, Some(data.as_ptr() as *const _), (data.len() * 2) as u32); }
    };
    let erase = |key: PCWSTR, name: PCWSTR| unsafe { let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, key, name); };
    if on {
        if let Ok(exe) = std::env::current_exe() { write(run, NAME, &format!("\"{}\" --background", exe.display())); }
        erase(own, w!("NoAutostart"));
    } else {
        erase(run, NAME);
        write(own, w!("NoAutostart"), "1");
    }
}

/// Faux si G3 Control tourne déjà (on lui demande alors d'ouvrir sa fenêtre).
pub fn single_instance(wants_window: bool) -> Option<HANDLE> {
    unsafe {
        let event = CreateEventW(None, false, false, w!("G3ControlOpen")).ok()?;
        let _mutex = CreateMutexW(None, true, w!("G3ControlInstance")).ok()?;
        if GetLastError() == ERROR_ALREADY_EXISTS { if wants_window { let _ = SetEvent(event); } return None; }
        Some(event)
    }
}

pub fn spawn(event: HANDLE, ui: EventLoopProxy<Wake>, rgba: &'static [u8]) {
    let (second, raw) = (ui.clone(), event.0 as isize);
    // Une deuxième instance a été lancée : on montre la fenêtre
    std::thread::spawn(move || loop {
        unsafe { WaitForSingleObject(HANDLE(raw as *mut _), INFINITE); }
        let _ = second.send_event(Wake::Show);
    });
    std::thread::spawn(move || {
        let click = Mutex::new(ui);
        TrayIconEvent::set_event_handler(Some(move |e: TrayIconEvent| {
            let ui = click.lock().unwrap();
            match e {
                TrayIconEvent::DoubleClick { button: MouseButton::Left, .. } => { let _ = ui.send_event(Wake::Show); }
                TrayIconEvent::Click { button: MouseButton::Right, button_state: MouseButtonState::Up, position, .. } => { let _ = ui.send_event(Wake::Menu(position.x, position.y)); }
                _ => {}
            }
        }));
        // La barre des tâches peut ne pas être prête à l'ouverture de session
        let _icon = loop {
            let icon = Icon::from_rgba(rgba.to_vec(), 64, 64).unwrap();
            match TrayIconBuilder::new().with_tooltip("G3 Control").with_icon(icon).build() {
                Ok(i) => break i,
                Err(_) => std::thread::sleep(std::time::Duration::from_secs(2)),
            }
        };
        unsafe {
            let mut m = MSG::default();
            while GetMessageW(&mut m, HWND::default(), 0, 0).as_bool() {
                let _ = TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    /// Écrit dans le registre de la machine : lancé seulement sur les serveurs d'essai
    #[test]
    #[ignore]
    fn demarrage_avec_windows() {
        super::set_autostart(true);
        assert!(crate::auto::autostart());
        super::set_autostart(false);
        assert!(!crate::auto::autostart());
    }
}
