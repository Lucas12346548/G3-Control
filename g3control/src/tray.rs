//! Icône près de l'horloge, démarrage automatique, instance unique.
use crate::{engine::{Cmd, Shared}, Wake};
use winit::event_loop::EventLoopProxy;
use std::{sync::{mpsc::Sender, Arc, Mutex}, os::windows::process::CommandExt, process::Command};
use tray_icon::{menu::{CheckMenuItem, Menu, MenuEvent, MenuItem}, Icon, MouseButton, TrayIconBuilder, TrayIconEvent};
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS, HANDLE, HWND};
use windows::Win32::System::Threading::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub const TITLE: &str = "G3 Control · Mixage";
const RUN: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

fn window() -> Option<HWND> { unsafe { FindWindowW(PCWSTR::null(), &HSTRING::from(TITLE)).ok() } }
pub fn visible() -> bool { window().map_or(false, |h| unsafe { IsWindowVisible(h).as_bool() && !IsIconic(h).as_bool() }) }
pub fn minimized() -> bool { window().map_or(false, |h| unsafe { IsIconic(h).as_bool() }) }

fn reg(args: &[&str]) -> bool { Command::new("reg").args(args).creation_flags(0x08000000).output().map_or(false, |o| o.status.success()) }
pub fn autostart() -> bool { reg(&["query", RUN, "/v", "G3Control"]) }
pub fn set_autostart(on: bool) {
    let exe = std::env::current_exe().map(|p| format!("\"{}\" --background", p.display())).unwrap_or_default();
    if on { reg(&["add", RUN, "/v", "G3Control", "/d", &exe, "/f"]); reg(&["delete", r"HKCU\Software\G3Control", "/v", "NoAutostart", "/f"]); }
    else { reg(&["delete", RUN, "/v", "G3Control", "/f"]); reg(&["add", r"HKCU\Software\G3Control", "/v", "NoAutostart", "/d", "1", "/f"]); }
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

fn update_text() -> String {
    match crate::update::state() {
        crate::update::State::Available(v) => format!("Installer la version {v}"),
        _ => "Chercher une mise à jour".into(),
    }
}

pub fn spawn(event: HANDLE, shared: Arc<Mutex<Shared>>, tx: Sender<Cmd>, ui: EventLoopProxy<Wake>, rgba: &'static [u8]) {
    let (second, raw) = (ui.clone(), event.0 as isize);
    // Une deuxième instance a été lancée : on montre la fenêtre
    std::thread::spawn(move || loop {
        unsafe { WaitForSingleObject(HANDLE(raw as *mut _), INFINITE); }
        let _ = second.send_event(Wake::Show);
    });
    std::thread::spawn(move || {
        let menu = Menu::new();
        let auto = CheckMenuItem::with_id("auto", "Démarrer avec Windows", true, autostart(), None);
        let item = |id: &str, text: &str| MenuItem::with_id(id, text, true, None);
        let update = item("update", &update_text());
        let _ = menu.append_items(&[&item("open", "Ouvrir G3 Control"), &item("hide", "Masquer la fenêtre"), &auto,
            &item("check", "Vérifier la connexion MAONO G3"), &item("restart", "Redémarrer la connexion à la G3")]);
        if crate::update::enabled() { let _ = menu.append(&update); }
        let _ = menu.append(&item("quit", "Quitter"));
        let click = Mutex::new(ui.clone());
        TrayIconEvent::set_event_handler(Some(move |e: TrayIconEvent| {
            if matches!(e, TrayIconEvent::DoubleClick { button: MouseButton::Left, .. }) { let _ = click.lock().unwrap().send_event(Wake::Show); }
        }));
        let t = tx.clone();
        let ui = Mutex::new(ui);
        MenuEvent::set_event_handler(Some(move |e: MenuEvent| match e.id.0.as_str() {
            "open" => { let _ = ui.lock().unwrap().send_event(Wake::Show); }
            "hide" => { let _ = ui.lock().unwrap().send_event(Wake::Hide); }
            "auto" => { let on = !autostart(); set_autostart(on); }
            "check" => {
                let ok = shared.lock().unwrap().connected;
                std::thread::spawn(move || unsafe {
                    let text = if ok { w!("La MAONO G3 est connectée.") } else { w!("MAONO G3 introuvable. Vérifie le câble USB.") };
                    MessageBoxW(HWND::default(), text, w!("Connexion"), MB_OK);
                });
            }
            "restart" => { let _ = t.send(Cmd::Reconnect); }
            "update" => match crate::update::state() {
                crate::update::State::Available(_) => crate::update::install(),
                _ => { crate::update::look(); let _ = ui.lock().unwrap().send_event(Wake::Show); }
            },
            "quit" => { let _ = t.send(Cmd::Quit); }
            _ => {}
        }));
        // La barre des tâches peut ne pas être prête à l'ouverture de session
        let _icon = loop {
            let icon = Icon::from_rgba(rgba.to_vec(), 64, 64).unwrap();
            match TrayIconBuilder::new().with_menu(Box::new(menu.clone())).with_menu_on_left_click(false).with_tooltip("G3 Control").with_icon(icon).build() {
                Ok(i) => break i,
                Err(_) => std::thread::sleep(std::time::Duration::from_secs(2)),
            }
        };
        unsafe {
            let mut m = MSG::default();
            while GetMessageW(&mut m, HWND::default(), 0, 0).as_bool() {
                // La coche du menu suit le réglage, même changé dans la fenêtre
                auto.set_checked(crate::auto::autostart());
                update.set_text(update_text());
                let _ = TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
    });
}
