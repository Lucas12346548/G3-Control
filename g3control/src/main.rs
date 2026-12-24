#![windows_subsystem = "windows"]
mod auto;
mod cable;
mod capture;
mod engine;
mod icons;
mod render;
mod sound;
mod tray;
mod ui;
mod update;

use engine::{Cmd, Shared};
use sound::*;
use std::{fs, sync::{atomic::{AtomicBool, Ordering}, mpsc::{channel, Sender}, Arc, Mutex}, time::{Duration, Instant}};
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use winit::dpi::LogicalSize;
use winit::event::{Event, WindowEvent};
use winit::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy, EventLoopWindowTarget};
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::{Icon, Theme, Window, WindowBuilder};

const ICON: &[u8] = include_bytes!("../icon.rgba");
/// 60 images par seconde au maximum
const FRAME: Duration = Duration::from_millis(16);

pub enum Wake { Show, Hide, Changed }

/// Tout ce qui n'existe que fenêtre ouverte. Détruit quand elle passe près de l'horloge.
struct Gui {
    window: Window,
    ctx: egui::Context,
    input: egui_winit::State,
    renderer: render::Renderer,
    assets: ui::Assets,
    next: Option<Instant>,
    last: Instant,
    shown: bool,
    /// Vrai quand le dessin est demandé par nous : seule la zone modifiée est alors recopiée
    ours: bool,
}

impl Gui {
    fn new(target: &EventLoopWindowTarget<Wake>, view: &mut ui::View) -> Option<Gui> {
        let window = WindowBuilder::new()
            .with_title(tray::TITLE)
            .with_inner_size(LogicalSize::new(1040.0, 640.0))
            .with_min_inner_size(LogicalSize::new(860.0, 560.0))
            .with_window_icon(Icon::from_rgba(ICON.to_vec(), 64, 64).ok())
            .with_theme(Some(Theme::Dark))
            .with_visible(false)
            .build(target).ok()?;
        let ctx = egui::Context::default();
        ui::setup(&ctx);
        let input = egui_winit::State::new(ctx.clone(), egui::ViewportId::ROOT, &window, Some(window.scale_factor() as f32), Some(1024));
        view.auto = tray::autostart();
        view.outputs = names(false);
        view.inputs = names(true);
        let assets = ui::Assets::new(&ctx, ICON, view.page);
        let now = Instant::now();
        Some(Gui { window, ctx, input, renderer: Default::default(), assets, next: Some(now), last: now - FRAME, shown: false, ours: false })
    }
    fn schedule(&mut self, delay: Duration) {
        let at = (Instant::now() + delay).max(self.last + FRAME);
        if self.next.map_or(true, |n| at < n) { self.next = Some(at); }
    }
    fn draw(&mut self, shared: &Mutex<Shared>, view: &mut ui::View, tx: &Sender<Cmd>) {
        let size = self.window.inner_size();
        if size.width == 0 || size.height == 0 || self.window.is_minimized() == Some(true) { return; }
        self.last = Instant::now();
        let raw = self.input.take_egui_input(&self.window);
        let mut cmds = Vec::new();
        let mut out = {
            let mut s = shared.lock().unwrap();
            let assets = &mut self.assets;
            self.ctx.run(raw, |ctx| ui::draw(ctx, &mut s, view, assets, &mut cmds))
        };
        for c in cmds { let _ = tx.send(c); }
        if let Some(url) = out.platform_output.open_url.take() {
            unsafe { ShellExecuteW(HWND::default(), w!("open"), &HSTRING::from(url.url), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL); }
        }
        self.input.handle_platform_output(&self.window, out.platform_output);
        self.renderer.set_textures(&out.textures_delta);
        let prims = self.ctx.tessellate(out.shapes, out.pixels_per_point);
        let changed = self.renderer.paint(&prims, out.pixels_per_point, size.width as usize, size.height as usize, ui::BG);
        self.renderer.free_textures(&out.textures_delta);
        // Demande de Windows (fenêtre découverte) : toute l'image. Sinon, la zone modifiée.
        let all = [0, 0, size.width as usize, size.height as usize];
        let ours = std::mem::take(&mut self.ours);
        if !self.shown { self.shown = true; self.window.set_visible(true); self.present(all); }
        else if !ours { self.present(all); }
        else { for area in changed { self.present(area); } }
        if let Some(v) = out.viewport_output.get(&egui::ViewportId::ROOT) {
            if v.repaint_delay < Duration::from_secs(3600) { self.schedule(v.repaint_delay); }
        }
    }
    /// Copie l'image dans la fenêtre avec GDI
    fn present(&self, [x0, y0, x1, y1]: [usize; 4]) {
        let [w, h] = self.renderer.size;
        if w == 0 || self.renderer.fb.len() < w * h || x1 > w || y1 > h { return; }
        let Ok(handle) = self.window.window_handle() else { return };
        let RawWindowHandle::Win32(handle) = handle.as_raw() else { return };
        let hwnd = HWND(handle.hwnd.get() as *mut _);
        let mut info = BITMAPINFO::default();
        info.bmiHeader = BITMAPINFOHEADER { biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32, biWidth: w as i32, biHeight: -((y1 - y0) as i32), biPlanes: 1, biBitCount: 32, ..Default::default() };
        unsafe {
            let dc = GetDC(hwnd);
            SetDIBitsToDevice(dc, x0 as i32, y0 as i32, (x1 - x0) as u32, (y1 - y0) as u32, x0 as i32, 0, 0, (y1 - y0) as u32, self.renderer.fb[y0 * w..].as_ptr() as *const _, &info, DIB_RGB_COLORS);
            ReleaseDC(hwnd, dc);
        }
    }
}

/// Boîtes de dialogue, ouvertes sans bloquer la table
fn dialog(gui: &Gui, shared: &Arc<Mutex<Shared>>, request: ui::Dialog, tx: &Sender<Cmd>, proxy: &EventLoopProxy<Wake>) {
    let picker = || rfd::FileDialog::new().set_parent(&gui.window);
    match request {
        ui::Dialog::Sound(i) => {
            if let Some(f) = picker().add_filter("Audio", &["wav", "mp3", "ogg", "flac"]).pick_file() { shared.lock().unwrap().p.pads[i].file = Some(f); }
        }
        ui::Dialog::Export => {
            if let Some(f) = picker().add_filter("Profil G3", &["g3profil"]).set_file_name("MonG3.g3profil").save_file() {
                let p = shared.lock().unwrap().p.clone();
                let msg = export_file(&p, &f).unwrap_or_else(|e| e);
                shared.lock().unwrap().msg = msg;
            }
        }
        ui::Dialog::Cable => {
            // Le téléchargement se fait à part : la table et la fenêtre restent utilisables
            static BUSY: AtomicBool = AtomicBool::new(false);
            if BUSY.swap(true, Ordering::SeqCst) { return; }
            shared.lock().unwrap().msg = "Téléchargement de VB-CABLE…".into();
            let (shared, proxy) = (shared.clone(), proxy.clone());
            std::thread::spawn(move || {
                let msg = cable::install().err().unwrap_or("Clique sur Install Driver, puis redémarre le PC");
                shared.lock().unwrap().msg = msg.into();
                let _ = proxy.send_event(Wake::Changed);
                BUSY.store(false, Ordering::SeqCst);
            });
        }
        ui::Dialog::Import => {
            // profile.json : un ancien dossier g3-profil
            let Some(f) = picker().add_filter("Profil G3", &["g3profil", "json"]).pick_file() else { return };
            let sounds = data_dir().join("sons");
            let r = if f.extension().map_or(false, |e| e.eq_ignore_ascii_case("json")) {
                let d = f.parent().unwrap_or(std::path::Path::new("."));
                read_profile(&f).and_then(|mut p| {
                    for pad in &mut p.pads { if let Some(s) = &pad.file { pad.file = Some(d.join(s)); } }
                    bundle(&p, &sounds, false)
                })
            } else { import_file(&f, &sounds) };
            let (outputs, inputs) = (names(false), names(true));
            let mut s = shared.lock().unwrap();
            match r {
                Ok(mut p) => {
                    adapt_devices(&mut p, &outputs, &inputs);
                    // L'état de ce PC reste : câble en place et pistes coupées en ce moment
                    (p.wired, p.auto_done, p.mutes) = (s.p.wired, s.p.auto_done, s.p.mutes);
                    let old = std::mem::replace(&mut s.p, p);
                    for i in 0..4 {
                        for name in old.assign[i].iter().filter(|n| !s.p.assign[i].contains(n)) { let _ = tx.send(Cmd::Release(i, name.clone())); }
                        let _ = tx.send(Cmd::Assigned(i));
                    }
                    let _ = tx.send(Cmd::Reopen); let _ = tx.send(Cmd::Device);
                    s.msg = "Profil importé".into();
                }
                Err(e) => s.msg = e,
            }
        }
    }
}

fn main() {
    // Question posée par l'installateur : le câble est-il déjà là ? Code 0 pour oui.
    if std::env::args().any(|a| a == "--has-cable") {
        std::process::exit(!names(false).iter().any(|n| is_cable_in(n)) as i32);
    }
    // Demandé par le désinstallateur : rendre à Windows le vrai micro
    if std::env::args().any(|a| a == "--restore-mic") {
        unsafe { let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED); }
        let path = data_dir().join("profile.json");
        if let Ok(mut p) = read_profile(&path) { auto::restore(&mut p); let _ = write_profile(&path, &p); }
        return;
    }
    // Second processus de mise à jour : il travaille puis s'arrête
    if std::env::args().any(|a| a == "--maj-verifier") { std::process::exit(update::run_check()); }
    if std::env::args().any(|a| a == "--maj-installer") { std::process::exit(update::run_install()); }
    let background = std::env::args().any(|a| a == "--background");
    let Some(event) = tray::single_instance(!background) else { return };
    let path = data_dir().join("profile.json");
    let mut p = read_profile(&path).unwrap_or_else(|_| { if path.exists() { let _ = fs::copy(&path, path.with_extension("bak")); } Profile::default() });
    // Le son part vers le câble virtuel ; l'ancienne sortie (le casque) devient le retour
    use_cable(&mut p, &names(false));
    if p.monitor_dev.is_empty() {
        use rodio::cpal::traits::{DeviceTrait, HostTrait};
        p.monitor_dev = rodio::cpal::default_host().default_output_device().and_then(|d| d.name().ok()).filter(|n| !is_virtual(n)).unwrap_or_default();
    }
    let shared = Arc::new(Mutex::new(Shared { p, level: [50; 4], ..Default::default() }));
    let (tx, rx) = channel();
    let Ok(event_loop) = EventLoopBuilder::<Wake>::with_user_event().build() else { return };
    let proxy = event_loop.create_proxy();
    let (s2, p2) = (shared.clone(), proxy.clone());
    std::thread::spawn(move || engine::run(s2, rx, move || { let _ = p2.send_event(Wake::Changed); }));
    tray::spawn(event, shared.clone(), tx.clone(), proxy.clone(), ICON);
    let p3 = Mutex::new(proxy.clone());
    update::start(move || { let _ = p3.lock().unwrap().send_event(Wake::Changed); });
    let mut view = ui::View::default();
    // En arrière-plan, aucune interface n'est chargée tant qu'on ne la demande pas
    let mut gui = if background { None } else { Gui::new(&event_loop, &mut view) };
    // Une fenêtre cachée ne reçoit pas de demande de dessin : la première image est faite ici
    if let Some(g) = &mut gui { g.draw(&shared, &mut view, &tx); }
    let _ = event_loop.run(move |event, target| {
        match event {
            Event::UserEvent(Wake::Show) => match &mut gui {
                None => { gui = Gui::new(target, &mut view); if let Some(g) = &mut gui { g.draw(&shared, &mut view, &tx); } }
                Some(g) => { g.window.set_visible(true); g.window.set_minimized(false); g.window.focus_window(); g.schedule(Duration::ZERO); }
            },
            Event::UserEvent(Wake::Hide) => gui = None,
            Event::UserEvent(Wake::Changed) => if let Some(g) = &mut gui { g.schedule(Duration::ZERO) },
            Event::WindowEvent { window_id, event } => {
                let Some(g) = gui.as_mut().filter(|g| g.window.id() == window_id) else { return };
                match event {
                    WindowEvent::CloseRequested => {
                        if shared.lock().unwrap().p.quit_on_close { let _ = tx.send(Cmd::Quit); }
                        gui = None;
                    }
                    WindowEvent::RedrawRequested => {
                        g.draw(&shared, &mut view, &tx);
                        if let Some(request) = view.dialog.take() { dialog(g, &shared, request, &tx, &proxy); g.schedule(Duration::ZERO); }
                    }
                    event => {
                        if let WindowEvent::Resized(size) = &event { if size.width == 0 || size.height == 0 { g.renderer.release(); } }
                        if g.input.on_window_event(&g.window, &event).repaint { g.schedule(Duration::ZERO); }
                    }
                }
            }
            _ => {}
        }
        let mut flow = ControlFlow::Wait;
        if let Some(g) = &mut gui {
            // Rien n'est programmé tant que la fenêtre est réduite
            if g.window.is_minimized() == Some(true) { g.next = None; }
            if let Some(at) = g.next {
                if at <= Instant::now() { g.next = None; g.ours = true; g.window.request_redraw(); } else { flow = ControlFlow::WaitUntil(at); }
            }
        }
        target.set_control_flow(flow);
    });
}
