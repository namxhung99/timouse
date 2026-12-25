//! Tray icon, settings window and the UI <-> native bridge.
//! The webview only exists while the window is open, so idling costs very little.

use crate::config::{self, Config};
use crate::runtime::{Notice, Runtime};
use crate::{import, keys, platform};
use serde_json::{json, Value};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};
use tao::dpi::LogicalSize;
use tao::event::{Event, StartCause, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy, EventLoopWindowTarget};
use tao::window::{Theme, Window, WindowBuilder};
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder, TrayIconEvent};
use wry::{WebView, WebViewBuilder};

const HTML: &str = include_str!("../ui/index.html");
const CSS: &str = include_str!("../ui/style.css");
const JS: &str = include_str!("../ui/app.js");
const TRAY_RGBA: &[u8] = include_bytes!("../assets/tray.rgba");
const TRAY_SIZE: u32 = 44;

enum UserEvent {
    Ipc(String),
    Notice(Notice),
    Menu(MenuEvent),
    Tray(TrayIconEvent),
}

pub fn page() -> String {
    HTML.replace("/*CSS*/", CSS).replace("/*JS*/", JS)
}

/// Accepts a BetterMouse export or a TiMouse config.
pub fn import_bytes(bytes: &[u8], base: Config) -> Result<import::Imported, String> {
    if bytes.iter().find(|b| !b.is_ascii_whitespace()) == Some(&b'{') {
        let config = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        return Ok(import::Imported { config, notes: Vec::new() });
    }
    import::better_mouse(bytes, base)
}

fn tr<'a>(language: &str, vi: &'a str, en: &'a str) -> &'a str {
    if language == "en" { en } else { vi }
}

/// `None` follows the operating system.
fn window_theme(theme: &str) -> Option<Theme> {
    match theme {
        "light" => Some(Theme::Light),
        "dark" => Some(Theme::Dark),
        _ => None,
    }
}

struct Ui {
    // The webview must drop before its window.
    webview: WebView,
    window: Window,
}

struct App {
    rt: Arc<Runtime>,
    proxy: EventLoopProxy<UserEvent>,
    ui: Option<Ui>,
    show: MenuItem,
    toggle: MenuItem,
    quit: MenuItem,
    last_status: String,
    /// Listing running apps is comparatively expensive, so it is cached.
    conflicts: (Option<Instant>, Vec<String>),
}

impl App {
    fn open(&mut self, target: &EventLoopWindowTarget<UserEvent>) {
        if let Some(ui) = &self.ui {
            ui.window.set_visible(true);
            ui.window.set_minimized(false);
            ui.window.set_focus();
            return;
        }
        let theme = window_theme(&self.rt.engine().config.theme);
        let window = WindowBuilder::new()
            .with_title("TiMouse")
            .with_theme(theme)
            .with_inner_size(LogicalSize::new(1040.0, 700.0))
            .with_min_inner_size(LogicalSize::new(900.0, 600.0))
            .build(target);
        let Ok(window) = window else { return };
        let proxy = self.proxy.clone();
        let webview = WebViewBuilder::new()
            .with_html(page())
            .with_ipc_handler(move |req| {
                let _ = proxy.send_event(UserEvent::Ipc(req.into_body()));
            })
            .build(&window);
        match webview {
            Ok(webview) => {
                window.set_focus();
                self.ui = Some(Ui { webview, window });
            }
            Err(e) => eprintln!("cannot open the settings window: {e}"),
        }
    }

    fn close(&mut self) {
        self.ui = None;
        self.rt.engine().capturing = false;
    }

    fn send(&self, message: Value) {
        if let Some(ui) = &self.ui {
            let _ = ui.webview.evaluate_script(&format!("window.native({message})"));
        }
    }

    fn language(&self) -> String {
        self.rt.engine().config.language.clone()
    }

    fn toast(&self, text: impl Into<String>) {
        self.send(json!({ "type": "toast", "text": text.into() }));
    }

    fn status(&mut self) -> Value {
        if self.conflicts.0.is_none_or(|at| at.elapsed() > Duration::from_secs(5)) {
            self.conflicts = (Some(Instant::now()), platform::conflicting_apps());
        }
        json!({
            "type": "status",
            "trusted": platform::trusted(),
            "hooked": self.rt.hooked.load(std::sync::atomic::Ordering::Relaxed),
            "conflicts": self.conflicts.1,
        })
    }

    fn send_state(&mut self) {
        let config = self.rt.engine().config.clone();
        self.send(json!({
            "type": "state",
            "config": config,
            "platform": platform::NAME,
            "version": env!("CARGO_PKG_VERSION"),
            "keys": keys::all_names(),
        }));
        let status = self.status();
        self.last_status = status.to_string();
        self.send(status);
    }

    /// Makes `config` live, persists it and applies anything that changed.
    fn apply(&mut self, config: Config) {
        let old = {
            let mut engine = self.rt.engine();
            std::mem::replace(&mut engine.config, config.clone())
        };
        if let Err(e) = config::save(&config) {
            self.toast(format!("{}: {e}", tr(&config.language, "Không lưu được cấu hình", "Could not save settings")));
        }
        if old.launch_at_login != config.launch_at_login {
            if let Err(e) = platform::set_autostart(config.launch_at_login) {
                self.toast(format!("Autostart: {e}"));
            }
        }
        if old.theme != config.theme {
            if let Some(ui) = &self.ui {
                ui.window.set_theme(window_theme(&config.theme));
            }
        }
        if old.pointer != config.pointer {
            platform::apply_pointer(&config.pointer);
        }
        self.update_menu();
    }

    fn update_menu(&self) {
        let (on, lang) = {
            let engine = self.rt.engine();
            (engine.config.enabled, engine.config.language.clone())
        };
        self.show.set_text(tr(&lang, "Mở TiMouse", "Open TiMouse"));
        self.toggle.set_text(if on { tr(&lang, "Tạm dừng", "Pause") } else { tr(&lang, "Tiếp tục", "Resume") });
        self.quit.set_text(tr(&lang, "Thoát", "Quit"));
    }

    fn ipc(&mut self, body: &str) {
        let Ok(msg) = serde_json::from_str::<Value>(body) else { return };
        match msg["cmd"].as_str().unwrap_or("") {
            "ready" => {
                eprintln!("TiMouse: settings window ready");
                self.send_state();
            }
            "save" => match serde_json::from_value::<Config>(msg["config"].clone()) {
                Ok(c) => self.apply(c),
                Err(e) => self.toast(format!("{}: {e}", tr(&self.language(), "Cấu hình không hợp lệ", "Invalid settings"))),
            },
            "capture" => self.rt.engine().capturing = msg["on"].as_bool().unwrap_or(false),
            "apps" => {
                let apps: Vec<Value> = platform::running_apps()
                    .into_iter()
                    .map(|(id, name)| json!({ "id": id, "name": name }))
                    .collect();
                self.send(json!({ "type": "apps", "apps": apps }));
            }
            "permission" => platform::request_permission(),
            "import" => {
                let bytes: Vec<u8> = serde_json::from_value(msg["bytes"].clone()).unwrap_or_default();
                let base = self.rt.engine().config.clone();
                match import_bytes(&bytes, base) {
                    Ok(got) => {
                        self.apply(got.config);
                        self.send_state();
                        self.send(json!({ "type": "imported", "notes": got.notes }));
                    }
                    Err(e) => self.toast(format!("{}: {e}", tr(&self.language(), "Không nhập được", "Import failed"))),
                }
            }
            "export" => {
                let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" });
                let path = std::path::PathBuf::from(home.unwrap_or_default())
                    .join("Downloads/timouse-config.json");
                let data = serde_json::to_vec_pretty(&self.rt.engine().config).unwrap_or_default();
                match std::fs::write(&path, data) {
                    Ok(()) => self.toast(format!("{} {}", tr(&self.language(), "Đã lưu", "Saved"), path.display())),
                    Err(e) => self.toast(e.to_string()),
                }
            }
            "open_url" => {
                if let Some(url) = msg["url"].as_str().filter(|u| u.starts_with("https://")) {
                    platform::open_target(url);
                }
            }
            _ => {}
        }
    }
}

pub fn run(hidden: bool) {
    let mut builder = EventLoopBuilder::<UserEvent>::with_user_event();
    #[allow(unused_mut)]
    let mut event_loop = builder.build();
    #[cfg(target_os = "macos")]
    {
        use tao::platform::macos::{ActivationPolicy, EventLoopExtMacOS};
        event_loop.set_activation_policy(ActivationPolicy::Accessory);
    }

    let proxy = event_loop.create_proxy();
    let notify = proxy.clone();
    let cfg = config::load();
    let rt = Runtime::start(cfg.clone(), Box::new(move |n| {
        let _ = notify.send_event(UserEvent::Notice(n));
    }));
    platform::apply_pointer(&cfg.pointer);
    // Re-registered on each launch so it follows the app if it was moved.
    if let Err(e) = platform::set_autostart(cfg.launch_at_login) {
        eprintln!("TiMouse: autostart: {e}");
    }
    let hook = rt.clone();
    thread::Builder::new()
        .name("hook".into())
        .spawn(move || platform::run_hook(hook))
        .expect("spawn hook thread");

    let menu_proxy = proxy.clone();
    MenuEvent::set_event_handler(Some(move |e| {
        let _ = menu_proxy.send_event(UserEvent::Menu(e));
    }));
    let tray_proxy = proxy.clone();
    TrayIconEvent::set_event_handler(Some(move |e| {
        let _ = tray_proxy.send_event(UserEvent::Tray(e));
    }));

    let mut app = App {
        rt,
        proxy,
        ui: None,
        show: MenuItem::with_id("open", "TiMouse", true, None),
        toggle: MenuItem::with_id("toggle", "TiMouse", true, None),
        quit: MenuItem::with_id("quit", "TiMouse", true, None),
        last_status: String::new(),
        conflicts: (None, Vec::new()),
    };
    let mut _tray: Option<TrayIcon> = None;
    #[cfg(target_os = "macos")]
    let mut _app_menu: Option<Menu> = None;

    event_loop.run(move |event, target, flow| {
        let tick = if app.rt.engine().config.profiles.is_empty() { 750 } else { 250 };
        *flow = ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(tick));
        match event {
            Event::NewEvents(StartCause::Init) => {
                let menu = Menu::new();
                let _ = menu.append_items(&[
                    &app.show,
                    &app.toggle,
                    &PredefinedMenuItem::separator(),
                    &app.quit,
                ]);
                let icon = Icon::from_rgba(TRAY_RGBA.to_vec(), TRAY_SIZE, TRAY_SIZE).expect("tray icon");
                _tray = TrayIconBuilder::new()
                    .with_tooltip("TiMouse")
                    .with_icon(icon)
                    .with_icon_as_template(true)
                    .with_menu(Box::new(menu))
                    .with_menu_on_left_click(cfg!(target_os = "macos"))
                    .build()
                    .ok();
                app.update_menu();
                #[cfg(target_os = "macos")]
                {
                    _app_menu = Some(edit_menu());
                }
                if !hidden {
                    app.open(target);
                }
                if !platform::trusted() {
                    platform::prompt_permission();
                }
            }
            Event::NewEvents(StartCause::ResumeTimeReached { .. }) => {
                if tick == 250 {
                    let front = platform::frontmost_app();
                    app.rt.engine().app = front;
                }
                let show = config::dir().join("show");
                if show.exists() {
                    let _ = std::fs::remove_file(show);
                    app.open(target);
                }
                if app.ui.is_some() {
                    let status = app.status();
                    if status.to_string() != app.last_status {
                        app.last_status = status.to_string();
                        app.send(status);
                    }
                }
            }
            Event::UserEvent(UserEvent::Ipc(body)) => app.ipc(&body),
            Event::UserEvent(UserEvent::Notice(n)) => match n {
                Notice::Captured { button, key, mods } => app.send(json!({
                    "type": "captured", "button": button, "key": key, "mods": mods,
                })),
                Notice::ConfigChanged => {
                    app.update_menu();
                    app.send_state();
                }
            },
            Event::UserEvent(UserEvent::Menu(e)) => match e.id().as_ref() {
                "open" => app.open(target),
                "toggle" => {
                    let mut cfg = app.rt.engine().config.clone();
                    cfg.enabled = !cfg.enabled;
                    app.apply(cfg);
                    app.send_state();
                }
                "quit" => {
                    // Hand the pointer settings back before leaving.
                    platform::apply_pointer(&Default::default());
                    _tray = None;
                    *flow = ControlFlow::Exit;
                }
                _ => {}
            },
            Event::UserEvent(UserEvent::Tray(e)) => {
                use tray_icon::{MouseButton, MouseButtonState};
                let clicked = matches!(
                    e,
                    TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. }
                );
                if cfg!(windows) && clicked {
                    app.open(target);
                }
            }
            #[cfg(target_os = "macos")]
            Event::Reopen { .. } => app.open(target),
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => app.close(),
            _ => {}
        }
    });
}

/// Without an Edit menu, macOS text fields ignore copy and paste shortcuts.
#[cfg(target_os = "macos")]
fn edit_menu() -> Menu {
    use tray_icon::menu::Submenu;
    let menu = Menu::new();
    let edit = Submenu::new("Edit", true);
    let _ = edit.append_items(&[
        &PredefinedMenuItem::cut(None),
        &PredefinedMenuItem::copy(None),
        &PredefinedMenuItem::paste(None),
        &PredefinedMenuItem::select_all(None),
        &PredefinedMenuItem::close_window(None),
    ]);
    let _ = menu.append(&edit);
    menu.init_for_nsapp();
    menu
}
