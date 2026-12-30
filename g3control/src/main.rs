#![windows_subsystem = "windows"]
mod auto;
mod cable;
mod capture;
mod denoise;
mod theme;
mod engine;
mod icons;
mod notes;
mod render;
mod sound;
mod table_data;
mod tray;
mod ui;
mod update;

use engine::{Cmd, Shared};
use sound::*;
use std::{fs, sync::{atomic::{AtomicBool, Ordering}, mpsc::{channel, Sender}, Arc, Mutex}, time::{Duration, Instant}};
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::{BOOL, HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{SystemParametersInfoW, SPI_GETCLIENTAREAANIMATION, SW_SHOWNORMAL, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS};
use winit::keyboard::{Key, NamedKey};
use winit::platform::windows::WindowBuilderExtWindows;
use winit::dpi::{LogicalSize, PhysicalPosition, PhysicalSize};
use winit::event::{Event, WindowEvent};
use winit::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy, EventLoopWindowTarget};
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::{Icon, Theme, Window, WindowBuilder, WindowLevel};

const ICON: &[u8] = include_bytes!("../icon.rgba");
/// Le même logo en plus grand, pour rester net dans la fenêtre à 200 %
const LOGO: &[u8] = include_bytes!("../assets/logo128.rgba");
/// 60 images par seconde au maximum
const FRAME: Duration = Duration::from_millis(16);

pub enum Wake { Show, Hide, Changed, Menu(f64, f64) }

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
    /// Menu près de l'horloge : point cliqué. None pour la fenêtre principale.
    menu: Option<(i32, i32)>,
}

fn hwnd(window: &Window) -> Option<HWND> {
    match window.window_handle().ok()?.as_raw() { RawWindowHandle::Win32(h) => Some(HWND(h.hwnd.get() as *mut _)), _ => None }
}
/// Faux si Windows désactive les animations (Accessibilité, Effets visuels)
fn system_animations() -> bool {
    let mut on = BOOL(1);
    unsafe { let _ = SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut on as *mut BOOL as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)); }
    on.as_bool()
}
/// La place libre de l'écran, sans la barre des tâches, en pixels : (gauche, haut, droite, bas)
fn work_area(at: (i32, i32)) -> Option<RECT> {
    let mut info = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
    unsafe { GetMonitorInfoW(MonitorFromPoint(POINT { x: at.0, y: at.1 }, MONITOR_DEFAULTTOPRIMARY), &mut info).as_bool().then_some(info.rcWork) }
}
/// Donne à la fenêtre une taille qui va avec l'écran, et la centre : 1040 × 640 comme avant,
/// plus grande sur un grand écran, plus petite si l'écran ne peut pas la contenir
fn fit_screen(window: &Window) {
    let Some(area) = work_area((0, 0)) else { return };
    let scale = window.scale_factor();
    let (w, h) = ((area.right - area.left) as f64 / scale, (area.bottom - area.top) as f64 / scale);
    let k = (h / 1040.0).clamp(1.0, 2.0);
    // La place du bord et de la barre de titre
    let size = LogicalSize::new((1040.0 * k).min(w - 16.0).floor(), (640.0 * k).min(h - 40.0).floor());
    let _ = window.request_inner_size(size);
    let outer = window.outer_size();
    let x = area.left + (area.right - area.left - outer.width as i32) / 2;
    let y = area.top + (area.bottom - area.top - outer.height as i32) / 2;
    window.set_outer_position(PhysicalPosition::new(x.max(area.left), y.max(area.top)));
}
/// Pose le menu contre le point cliqué, sans sortir de l'écran, avec des coins arrondis
fn place_menu(window: &Window, at: (i32, i32), size: PhysicalSize<u32>) {
    let (w, h) = (size.width as i32, size.height as i32);
    if let Some(area) = work_area(at) {
            let x = (at.0 - w / 2).min(area.right - w - 8).max(area.left + 8);
            let y = if at.1 > (area.top + area.bottom) / 2 { (at.1 - h).min(area.bottom - h - 8) } else { at.1.max(area.top + 8) };
            window.set_outer_position(PhysicalPosition::new(x, y.max(area.top)));
    }
    unsafe {
        if let Some(hwnd) = hwnd(window) {
            let round = (24.0 * window.scale_factor()) as i32;
            // Windows garde la région et la libère avec la fenêtre
            SetWindowRgn(hwnd, CreateRoundRectRgn(0, 0, w + 1, h + 1, round, round), true);
        }
    }
}

impl Gui {
    fn new(target: &EventLoopWindowTarget<Wake>, view: &mut ui::View) -> Option<Gui> {
        let window = WindowBuilder::new()
            .with_title(tray::TITLE)
            .with_inner_size(LogicalSize::new(1040.0, 640.0))
            // Tout rétrécit avec la fenêtre : elle tient sur un très petit écran
            .with_min_inner_size(LogicalSize::new(520.0, 340.0))
            .with_window_icon(Icon::from_rgba(ICON.to_vec(), 64, 64).ok())
            .with_theme(Some(Theme::Dark))
            .with_visible(false)
            .build(target).ok()?;
        fit_screen(&window);
        view.outputs = names(false);
        view.inputs = names(true);
        Gui::with(window, view, None)
    }
    fn menu(target: &EventLoopWindowTarget<Wake>, view: &mut ui::View, at: (i32, i32)) -> Option<Gui> {
        let window = WindowBuilder::new()
            .with_title(tray::MENU_TITLE)
            .with_inner_size(LogicalSize::new(ui::menu::WIDTH as f64, 420.0))
            .with_decorations(false)
            .with_resizable(false)
            .with_window_level(WindowLevel::AlwaysOnTop)
            .with_skip_taskbar(true)
            .with_visible(false)
            .build(target).ok()?;
        Gui::with(window, view, Some(at))
    }
    fn with(window: Window, view: &mut ui::View, menu: Option<(i32, i32)>) -> Option<Gui> {
        let ctx = egui::Context::default();
        ui::setup(&ctx);
        let input = egui_winit::State::new(ctx.clone(), egui::ViewportId::ROOT, &window, Some(window.scale_factor() as f32), Some(1024));
        view.auto = auto::autostart();
        view.still = !system_animations();
        let assets = ui::Assets::new(&ctx, LOGO, view.page);
        let now = Instant::now();
        Some(Gui { window, ctx, input, renderer: Default::default(), assets, next: Some(now), last: now - FRAME, shown: false, ours: false, menu })
    }
    fn schedule(&mut self, delay: Duration) {
        let at = (Instant::now() + delay).max(self.last + FRAME);
        if self.next.map_or(true, |n| at < n) { self.next = Some(at); }
    }
    fn draw(&mut self, shared: &Mutex<Shared>, view: &mut ui::View, tx: &Sender<Cmd>) {
        let size = self.window.inner_size();
        if size.width == 0 || size.height == 0 || self.window.is_minimized() == Some(true) { return; }
        self.last = Instant::now();
        // La taille du dessin suit celle de la fenêtre ; le menu, lui, garde la sienne
        let scale = self.window.scale_factor() as f32;
        if self.menu.is_none() { self.ctx.set_zoom_factor(ui::zoom(size.width as f32 / scale, size.height as f32 / scale)); }
        let mut raw = self.input.take_egui_input(&self.window);
        let zoom = if self.menu.is_none() { ui::zoom(size.width as f32 / scale, size.height as f32 / scale) } else { 1.0 };
        raw.max_texture_side = Some(ui::atlas(scale * zoom));
        let mut cmds = Vec::new();
        let mut height = 0.0;
        let is_menu = self.menu.is_some();
        let mut out = {
            let mut s = shared.lock().unwrap();
            let assets = &mut self.assets;
            self.ctx.run(raw, |ctx| if is_menu { height = ui::menu::draw(ctx, &mut s, view, assets, &mut cmds) } else { ui::draw(ctx, &mut s, view, assets, &mut cmds) })
        };
        for c in cmds { let _ = tx.send(c); }
        if let Some(url) = out.platform_output.open_url.take() {
            unsafe { ShellExecuteW(HWND::default(), w!("open"), &HSTRING::from(url.url), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL); }
        }
        self.input.handle_platform_output(&self.window, out.platform_output);
        self.renderer.set_textures(&out.textures_delta);
        let prims = self.ctx.tessellate(out.shapes, out.pixels_per_point);
        let background = if is_menu { theme::th().card } else { theme::th().bg };
        // Le fond est à part : il ne change qu'avec la taille ou le thème
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(size.width as f32, size.height as f32) / out.pixels_per_point);
        let back = self.ctx.tessellate(ui::take_backdrop().into_iter().map(|shape| egui::epaint::ClippedShape { clip_rect: screen, shape }).collect(), out.pixels_per_point);
        self.renderer.set_back(&back, out.pixels_per_point, size.width as usize, size.height as usize, background);
        // Changement de page : ce qui est encore à l'écran est gardé avant d'être redessiné
        if let Some((zone, shift, card)) = view.slide.take() {
            let k = out.pixels_per_point;
            let px = |v: f32| (v * k).round().max(0.0) as usize;
            self.renderer.slide([px(zone.min.x), px(zone.min.y), px(zone.max.x), px(zone.max.y)], (shift.x * k, shift.y * k), card, Instant::now());
        }
        let mut changed = self.renderer.paint(&prims, out.pixels_per_point, size.width as usize, size.height as usize, background);
        let mixed = self.renderer.compose(Instant::now(), &changed);
        changed.extend(mixed);
        self.renderer.free_textures(&out.textures_delta);
        // Le menu prend la hauteur de son contenu avant d'être montré
        if let Some(at) = self.menu {
            // Plus haut que l'écran (petit écran agrandi par Windows) : tout le menu rétrécit
            let room = work_area(at).map_or(f32::MAX, |a| (a.bottom - a.top - 16) as f32);
            let fit = ((room / (height * scale)).min(1.0) * 40.0).floor() / 40.0;
            if (fit - self.ctx.zoom_factor()).abs() > 0.001 {
                self.ctx.set_zoom_factor(fit);
                self.schedule(Duration::ZERO);
                return;
            }
            let wanted = PhysicalSize::new((ui::menu::WIDTH * out.pixels_per_point).round() as u32, (height * out.pixels_per_point).round() as u32);
            if wanted.height.abs_diff(size.height) > 1 || wanted.width.abs_diff(size.width) > 1 {
                let _ = self.window.request_inner_size(wanted);
                place_menu(&self.window, at, wanted);
                self.schedule(Duration::ZERO);
                return;
            }
            if !self.shown { place_menu(&self.window, at, size); }
        }
        // Demande de Windows (fenêtre découverte) : toute l'image. Sinon, la zone modifiée.
        let all = [0, 0, size.width as usize, size.height as usize];
        let ours = std::mem::take(&mut self.ours);
        if !self.shown { self.shown = true; self.window.set_visible(true); if is_menu { self.window.focus_window(); } self.present(all); }
        else if !ours { self.present(all); }
        else { for area in changed { self.present(area); } }
        if self.renderer.sliding() { self.schedule(FRAME); }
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
                let msg = cable::install(false).err().unwrap_or("Clique sur Install Driver, puis redémarre le PC");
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
                    p.paths.retain(|_, path| on_disk(path));
                    for pad in &mut p.pads { pad.file = pad.file.take().filter(|s| !remote(&s.to_string_lossy())).map(|s| d.join(s)); }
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

/// Ouvre la fenêtre principale, ou la remet devant
fn show(gui: &mut Option<Gui>, target: &EventLoopWindowTarget<Wake>, view: &mut ui::View, shared: &Mutex<Shared>, tx: &Sender<Cmd>) {
    match gui {
        None => { *gui = Gui::new(target, view); if let Some(g) = gui { g.draw(shared, view, tx); } }
        Some(g) => { g.window.set_visible(true); g.window.set_minimized(false); g.window.focus_window(); g.schedule(Duration::ZERO); }
    }
}

/// Ce qui montre qu'on se sert de la fenêtre : la souris, le clavier, ou elle devient active
fn heard(event: &WindowEvent) {
    match event {
        WindowEvent::Focused(on) => tray::set_focus(*on),
        WindowEvent::CursorMoved { .. } | WindowEvent::MouseInput { .. } | WindowEvent::MouseWheel { .. } | WindowEvent::KeyboardInput { .. } => tray::touch(),
        _ => {}
    }
}

fn main() {
    // Si le logiciel plante, la raison est écrite dans le journal au lieu de disparaître avec lui
    let usual = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| { engine::journal(format!("PLANTAGE {} : {panic}", env!("CARGO_PKG_VERSION"))); usual(panic); }));
    // Question posée par l'installateur : le câble est-il déjà là ? Code 0 pour oui.
    if std::env::args().any(|a| a == "--has-cable") {
        std::process::exit(!names(false).iter().any(|n| is_cable_in(n)) as i32);
    }
    // Demandé par l'installateur : télécharger, vérifier et poser le câble. Code 0 si c'est fait.
    if std::env::args().any(|a| a == "--install-cable") {
        std::process::exit(cable::install(true).is_err() as i32);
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
    let first = !path.exists();
    let mut p = read_profile(&path).unwrap_or_else(|_| { if path.exists() { let _ = fs::copy(&path, path.with_extension("bak")); } Profile::default() });
    if first { p.welcome = true; }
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
    tray::spawn(event, proxy.clone(), ICON);
    let p3 = Mutex::new(proxy.clone());
    update::start(move || { let _ = p3.lock().unwrap().send_event(Wake::Changed); });
    let new_install = shared.lock().unwrap().p.welcome;
    let mut view = ui::View::default();
    // Après une mise à jour, les nouveautés attendent la prochaine ouverture de la fenêtre
    view.news = notes::pending(&data_dir(), new_install).map(ui::News::after_update);
    // En arrière-plan, aucune interface n'est chargée tant qu'on ne la demande pas
    let mut gui = if background { None } else { Gui::new(&event_loop, &mut view) };
    // Une fenêtre cachée ne reçoit pas de demande de dessin : la première image est faite ici
    if let Some(g) = &mut gui { g.draw(&shared, &mut view, &tx); }
    let mut popup: Option<Gui> = None;
    let _ = event_loop.run(move |event, target| {
        match event {
            Event::UserEvent(Wake::Show) => { popup = None; show(&mut gui, target, &mut view, &shared, &tx); }
            Event::UserEvent(Wake::Hide) => gui = None,
            Event::UserEvent(Wake::Menu(x, y)) => {
                view.window = gui.is_some();
                popup = if popup.is_some() { None } else { Gui::menu(target, &mut view, (x as i32, y as i32)) };
                // Une fenêtre cachée ne reçoit pas de demande de dessin : les premières images sont faites ici
                if let Some(m) = &mut popup { m.draw(&shared, &mut view, &tx); m.draw(&shared, &mut view, &tx); }
            }
            Event::UserEvent(Wake::Changed) => {
                // Mode jeu : un jeu en plein écran est passé devant
                if std::mem::take(&mut shared.lock().unwrap().hide) { gui = None; }
                for g in gui.iter_mut().chain(popup.iter_mut()) { g.schedule(Duration::ZERO); }
            }
            Event::WindowEvent { window_id, event } if popup.as_ref().map_or(false, |m| m.window.id() == window_id) => {
                let Some(m) = popup.as_mut() else { return };
                heard(&event);
                match event {
                    WindowEvent::CloseRequested | WindowEvent::Focused(false) => popup = None,
                    WindowEvent::KeyboardInput { event: ref key, .. } if key.logical_key == Key::Named(NamedKey::Escape) => popup = None,
                    WindowEvent::RedrawRequested => {
                        m.draw(&shared, &mut view, &tx);
                        match view.action.take() {
                            Some(ui::Action::Open(page)) => { popup = None; view.page = page; show(&mut gui, target, &mut view, &shared, &tx); }
                            Some(ui::Action::Hide) => { popup = None; gui = None; }
                            Some(ui::Action::Quit) => { popup = None; let _ = tx.send(Cmd::Quit); }
                            None => {}
                        }
                    }
                    event => if m.input.on_window_event(&m.window, &event).repaint { m.schedule(Duration::ZERO); },
                }
            }
            Event::WindowEvent { window_id, event } => {
                let Some(g) = gui.as_mut().filter(|g| g.window.id() == window_id) else { return };
                heard(&event);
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
        if gui.is_none() && popup.is_none() { tray::set_focus(false); }
        tray::set_page(view.page);
        tray::set_visible(popup.is_some() || gui.as_ref().map_or(false, |g| g.window.is_minimized() != Some(true)));
        let mut flow = ControlFlow::Wait;
        for g in gui.iter_mut().chain(popup.iter_mut()) {
            // Rien n'est programmé tant que la fenêtre est réduite
            if g.window.is_minimized() == Some(true) { g.next = None; }
            if let Some(at) = g.next {
                if at <= Instant::now() { g.next = None; g.ours = true; g.window.request_redraw(); }
                else if !matches!(flow, ControlFlow::WaitUntil(t) if t <= at) { flow = ControlFlow::WaitUntil(at); }
            }
        }
        target.set_control_flow(flow);
    });
}
