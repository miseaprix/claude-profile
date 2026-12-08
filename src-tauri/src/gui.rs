//! Menu bar icon, windows, commands for the interface, and the watcher.
use crate::error::{Error, Result};
use crate::import::{self, Candidate};
use crate::manage::{self, NewProfile, Removal};
use crate::profile::{Color, DEFAULT, Kind, Paths, Profile, Settings, Store};
use crate::{envfile, gateway, icon, launch, mac, procs};
use base64::Engine;
use serde::Serialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, Rect, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_notification::NotificationExt;

type Strings = HashMap<String, String>;

const PANEL_WIDTH: f64 = 340.;

// ---- Languages ----

fn pick_lang(setting: Option<&str>, system: &[String], available: &[String]) -> String {
    let wanted = setting.into_iter().chain(system.iter().map(|s| s.split(['-', '_']).next().unwrap_or(s)));
    wanted.into_iter().find(|w| available.iter().any(|a| a == w)).unwrap_or("en").into()
}

/// Every `ui/i18n/*.json`: adding a file adds a language.
fn languages(app: &AppHandle) -> HashMap<String, Strings> {
    let assets = app.asset_resolver();
    let names: Vec<String> = assets.iter().map(|(name, _)| name.trim_start_matches('/').to_string()).collect();
    let code = |n: &str| Some(n.strip_prefix("i18n/")?.strip_suffix(".json")?.to_string());
    names.iter().filter_map(|n| Some((code(n)?, serde_json::from_slice(&assets.get(n.clone())?.bytes).ok()?))).collect()
}

fn current_lang(app: &AppHandle, all: &HashMap<String, Strings>) -> String {
    let setting = Store::load(app.state::<Paths>().inner()).ok().and_then(|s| s.settings.lang);
    let system: Vec<String> = objc2_foundation::NSLocale::preferredLanguages().iter().map(|l| l.to_string()).collect();
    pick_lang(setting.as_deref(), &system, &all.keys().cloned().collect::<Vec<_>>())
}

fn t(app: &AppHandle, key: &str, name: &str) -> String {
    let all = languages(app);
    let text = all.get(&current_lang(app, &all)).and_then(|s| s.get(key));
    text.map_or(key, String::as_str).replace("{name}", name)
}

// ---- Commands ----

#[derive(Serialize)]
struct View {
    #[serde(flatten)]
    profile: Profile,
    running: bool,
    icon: Option<String>,
    env_warning: bool,
    /// Never opened: the interface guides the first sign-in.
    first_run: bool,
}

#[derive(Serialize)]
struct State {
    profiles: Vec<View>,
    settings: Settings,
    candidates: Vec<Candidate>,
    claude_installed: bool,
    autostart: bool,
    env_files: Vec<String>,
    terminals: Vec<&'static str>,
}

fn data_url(png: &[u8]) -> String {
    format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png))
}

fn exe() -> Result<PathBuf> {
    Ok(std::env::current_exe()?)
}

type P<'a> = tauri::State<'a, Paths>;

#[tauri::command(async)]
fn state(app: AppHandle, paths: P) -> Result<State> {
    let store = Store::load(&paths)?;
    let open = procs::list()?;
    if paths.claude_app.exists() && !paths.small_icon(DEFAULT).exists() {
        let _ = icon::claude_icon(&paths).and_then(|i| manage::save_icon(&paths, DEFAULT, &i));
    }
    let candidates = import::scan(&paths, &store);
    let env_files = std::fs::read_dir(&paths.home).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned());
    let mut env_files: Vec<_> = env_files.filter(|f| f.starts_with(".claude") && f.ends_with(".env")).map(|f| format!("~/{f}")).collect();
    env_files.sort();
    let profiles = store.profiles.into_iter().map(|p| View {
        running: procs::running(&open, &p, &paths).is_some(),
        icon: std::fs::read(paths.small_icon(&p.id)).ok().map(|b| data_url(&b)),
        env_warning: p.env_file.as_deref().is_some_and(envfile::readable_by_others),
        first_run: p.kind == Kind::Account && p.desktop_dir.as_ref().is_some_and(|d| !d.exists()),
        profile: p,
    });
    Ok(State {
        profiles: profiles.collect(),
        settings: store.settings,
        candidates,
        claude_installed: paths.claude_app.exists(),
        autostart: app.autolaunch().is_enabled().unwrap_or(false),
        env_files,
        terminals: ["iTerm"].into_iter().filter(|t| Path::new(&format!("/Applications/{t}.app")).exists()).collect(),
    })
}

#[tauri::command(async)]
fn open_desktop(app: AppHandle, paths: P, id: String) -> Result<()> {
    launch::desktop(&paths, &id)?;
    changed(&app)
}

#[tauri::command(async)]
fn open_terminal(paths: P, id: String) -> Result<()> {
    launch::terminal(&paths, &id)
}

#[tauri::command(async)]
fn create(app: AppHandle, paths: P, mut new: NewProfile) -> Result<String> {
    if let Some(rest) = new.env_file.as_ref().and_then(|f| f.strip_prefix("~").ok()) {
        new.env_file = Some(paths.home.join(rest));
    }
    let id = manage::create(&paths, new, &exe()?)?;
    changed(&app)?;
    Ok(id)
}

#[tauri::command(async)]
fn rename(app: AppHandle, paths: P, id: String, name: String) -> Result<()> {
    manage::rename(&paths, &id, &name, &exe()?)?;
    changed(&app)
}

#[tauri::command(async)]
fn change_icon(app: AppHandle, paths: P, id: String, color: Color, badge: Option<Vec<u8>>) -> Result<()> {
    manage::change_icon(&paths, &id, color, badge.as_deref(), &exe()?)?;
    changed(&app)
}

#[tauri::command(async)]
fn preview_icon(paths: P, color: Color, badge: Option<Vec<u8>>) -> Result<String> {
    let badge = badge.as_deref().map(icon::decode).transpose()?;
    Ok(data_url(&icon::encode(&icon::small(&icon::compose(&icon::claude_icon(&paths)?, color, badge.as_ref())))?))
}

#[tauri::command(async)]
fn update_key(paths: P, id: String) -> Result<()> {
    let _opening = paths.lock(&id)?;
    let store = Store::load(&paths)?;
    let p = store.get(&id)?;
    if procs::running(&procs::list()?, p, &paths).is_some() {
        return Err(Error::new("running", &p.name));
    }
    match (&p.desktop_dir, launch::gateway_env(p)?) {
        (Some(dir), Some(env)) => gateway::update_key(dir, &env),
        _ => Ok(()),
    }
}

#[tauri::command(async)]
fn fix_env_permissions(app: AppHandle, paths: P, id: String) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    if let Some(f) = &Store::load(&paths)?.get(&id)?.env_file {
        std::fs::set_permissions(f, std::fs::Permissions::from_mode(0o600))?;
    }
    changed(&app)
}

#[tauri::command(async)]
fn removal_plan(paths: P, id: String, keep_data: bool) -> Result<Removal> {
    manage::plan_removal(&paths, &Store::load(&paths)?, &id, keep_data)
}

#[tauri::command(async)]
fn remove(app: AppHandle, paths: P, id: String, keep_data: bool) -> Result<()> {
    manage::remove(&paths, &id, keep_data)?;
    changed(&app)
}

#[tauri::command(async)]
fn import_profiles(app: AppHandle, paths: P, ids: Vec<String>) -> Result<()> {
    import::import(&paths, &ids, &exe()?)?;
    changed(&app)
}

#[tauri::command(async)]
fn reveal(paths: P, id: String) -> Result<()> {
    let store = Store::load(&paths)?;
    let p = store.get(&id)?;
    let dirs = p.desktop_dir.iter().chain([&p.config_dir]).filter(|d| d.exists());
    std::process::Command::new("/usr/bin/open").arg("-R").args(dirs).status()?;
    Ok(())
}

/// Other running Claudes, by name: a sign-in link could open in any of them.
#[tauri::command(async)]
fn other_claudes(app: AppHandle, paths: P, id: String) -> Result<Vec<String>> {
    let store = Store::load(&paths)?;
    let open = procs::list()?;
    let owner = |x: &procs::Proc| store.profiles.iter().find(|p| procs::running(std::slice::from_ref(x), p, &paths).is_some());
    let name = |x: &procs::Proc| x.app.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    Ok(open
        .iter()
        .filter_map(|x| match owner(x) {
            Some(p) if p.id == id => None,
            Some(p) => Some(p.name.clone()),
            None => Some(t(&app, "other_copy", &name(x))),
        })
        .collect())
}

#[tauri::command(async)]
fn set_settings(app: AppHandle, paths: P, settings: Settings, autostart: bool) -> Result<()> {
    Store::update(&paths, |s| {
        s.settings = settings;
        Ok(())
    })?;
    let auto = app.autolaunch();
    if auto.is_enabled().unwrap_or(false) != autostart {
        let done = if autostart { auto.enable() } else { auto.disable() };
        done.map_err(|e| Error::new("io", e))?;
    }
    if let Some(tray) = app.tray_by_id("tray") {
        let _ = tray.set_menu(Some(tray_menu(&app).map_err(|e| Error::new("io", e))?));
    }
    changed(&app)
}

#[derive(Serialize)]
struct I18n {
    lang: String,
    strings: Strings,
    available: Vec<(String, String)>,
}

#[tauri::command(async)]
fn i18n(app: AppHandle) -> I18n {
    let mut all = languages(&app);
    let lang = current_lang(&app, &all);
    let mut available: Vec<_> = all.iter().map(|(code, s)| (code.clone(), s.get("language_name").cloned().unwrap_or_default())).collect();
    available.sort();
    I18n { strings: all.remove(&lang).unwrap_or_default(), lang, available }
}

#[tauri::command]
fn show_window(app: AppHandle) {
    hide_panel(&app);
    show_main(&app);
}

#[tauri::command]
fn panel_height(window: WebviewWindow, height: f64) {
    let _ = window.set_size(tauri::LogicalSize::new(PANEL_WIDTH, height.clamp(80., 640.)));
}

#[tauri::command]
fn close_panel(app: AppHandle) {
    hide_panel(&app);
}

fn changed(app: &AppHandle) -> Result<()> {
    app.emit("changed", ()).map_err(|e| Error::new("io", e))
}

// ---- Windows and menu bar ----

/// When the panel last closed: the click that closes it must not reopen it.
#[derive(Default)]
struct PanelClosed(Mutex<Option<Instant>>);

fn show_main(app: &AppHandle) {
    let window = app.get_webview_window("main").map_or_else(
        || {
            WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
                .title("claude-profile")
                .inner_size(760., 560.)
                .min_inner_size(440., 360.)
                .background_color(tauri::window::Color(7, 11, 24, 255))
                .build()
        },
        Ok,
    );
    if let Ok(w) = window {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

fn hide_panel(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("panel")
        && w.is_visible().unwrap_or(false)
    {
        let _ = w.hide();
        *app.state::<PanelClosed>().0.lock().unwrap() = Some(Instant::now());
    }
}

fn toggle_panel(app: &AppHandle, icon: Rect) {
    let Some(w) = app.get_webview_window("panel") else { return };
    let just_closed = app.state::<PanelClosed>().0.lock().unwrap().is_some_and(|t| t.elapsed() < Duration::from_millis(300));
    if w.is_visible().unwrap_or(false) {
        return hide_panel(app);
    }
    if just_closed {
        return;
    }
    let (pos, size): (PhysicalPosition<f64>, tauri::PhysicalSize<f64>) = (icon.position.to_physical(1.), icon.size.to_physical(1.));
    let screen = app.monitor_from_point(pos.x, pos.y).ok().flatten();
    let scale = screen.as_ref().map_or(1., |m| m.scale_factor());
    let width = PANEL_WIDTH * scale;
    let mut x = pos.x + size.width / 2. - width / 2.;
    if let Some(m) = &screen {
        let left = m.position().x as f64;
        x = x.min(left + m.size().width as f64 - width - 8. * scale).max(left + 8. * scale);
    }
    let _ = w.set_position(PhysicalPosition::new(x, pos.y + size.height + 4. * scale));
    let _ = changed(app);
    let _ = w.show();
    let _ = w.set_focus();
}

fn tray_menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let open = MenuItem::with_id(app, "open", t(app, "open_window", ""), true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", t(app, "quit", ""), true, None::<&str>)?;
    Menu::with_items(app, &[&open, &quit])
}

fn setup(app: &AppHandle, hidden: bool) -> tauri::Result<()> {
    WebviewWindowBuilder::new(app, "panel", WebviewUrl::App("panel.html".into()))
        .inner_size(PANEL_WIDTH, 200.)
        .decorations(false)
        .transparent(true)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .visible_on_all_workspaces(true)
        .visible(false)
        .build()?;
    TrayIconBuilder::with_id("tray")
        .icon_templated(tauri::include_image!("icons/tray.png"))
        .tooltip("claude-profile")
        .menu(&tray_menu(app)?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, e| match e.id().as_ref() {
            "quit" => app.exit(0),
            _ => show_main(app),
        })
        .on_tray_icon_event(|tray, e| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, rect, .. } = e {
                toggle_panel(tray.app_handle(), rect);
            }
        })
        .build(app)?;
    if !hidden {
        show_main(app);
    }
    let app = app.clone();
    std::thread::spawn(move || watch(&app));
    Ok(())
}

// ---- Watcher ----

/// Stops reopening a profile that keeps coming back on the wrong one.
#[derive(Default)]
struct StrayGuard(HashMap<String, Vec<Instant>>);

impl StrayGuard {
    fn allow(&mut self, id: &str, now: Instant) -> bool {
        let times = self.0.entry(id.into()).or_default();
        times.retain(|t| now.duration_since(*t) < Duration::from_secs(300));
        if times.len() >= 3 {
            return false;
        }
        times.push(now);
        true
    }
}

fn watch(app: &AppHandle) {
    let paths = app.state::<Paths>().inner().clone();
    if let (Ok(store), Ok(exe)) = (Store::load(&paths), exe()) {
        // The app may have moved since the launchers were written.
        for p in store.profiles.iter().filter(|p| !p.is_default() && p.desktop_dir.is_some()) {
            if !mac::launcher_is_current(&paths, p, &exe) {
                let _ = mac::write_launcher(&paths, p, &exe);
            }
        }
    }
    let mut guard = StrayGuard::default();
    let mut told: Vec<i32> = vec![];
    let mut last = None;
    loop {
        if let (Ok(store), Ok(open)) = (Store::load(&paths), procs::list()) {
            for (x, id) in procs::strays(&open, &store, &paths) {
                let name = store.get(&id).map(|p| p.name.clone()).unwrap_or_default();
                let fixed = !told.contains(&x.pid) && guard.allow(&id, Instant::now()) && launch::desktop(&paths, &id).is_ok();
                if fixed || !told.contains(&x.pid) {
                    let key = if fixed { "stray_fixed" } else { "stray_failed" };
                    let _ = app.notification().builder().title("claude-profile").body(t(app, key, &name)).show();
                }
                if !fixed {
                    told.push(x.pid);
                }
            }
            let running: Vec<bool> = store.profiles.iter().map(|p| procs::running(&open, p, &paths).is_some()).collect();
            let now = Some((running, store.profiles));
            if now != last {
                let _ = changed(app);
                last = now;
            }
        }
        std::thread::sleep(Duration::from_secs(3));
    }
}

pub fn run(hidden: bool) {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| show_main(app)))
        .plugin(tauri_plugin_autostart::Builder::new().args(["--hidden"]).build())
        .plugin(tauri_plugin_notification::init())
        .manage(Paths::system())
        .manage(PanelClosed::default())
        .invoke_handler(tauri::generate_handler![
            state, open_desktop, open_terminal, create, rename, change_icon, preview_icon, update_key, fix_env_permissions, removal_plan,
            remove, import_profiles, reveal, other_claudes, set_settings, i18n, show_window, panel_height, close_panel
        ])
        .on_window_event(|window, event| match event {
            WindowEvent::CloseRequested { api, .. } => {
                api.prevent_close();
                let _ = window.hide();
            }
            WindowEvent::Focused(false) if window.label() == "panel" => hide_panel(window.app_handle()),
            _ => {}
        })
        .setup(move |app| {
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            Ok(setup(app.handle(), hidden)?)
        })
        .build(tauri::generate_context!())
        .expect("claude-profile cannot start")
        .run(|app, event| {
            if let tauri::RunEvent::Reopen { .. } = event {
                show_main(app);
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::CODES;

    fn files() -> Vec<(String, Strings)> {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../ui/i18n");
        std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).map(|p| (p.display().to_string(), serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap())).collect()
    }
    fn params(s: &str) -> Vec<&str> {
        let mut v: Vec<_> = s.split('{').skip(1).filter_map(|x| x.split('}').next()).collect();
        v.sort();
        v
    }

    #[test]
    fn languages_are_complete() {
        let all = files();
        let (_, en) = all.iter().find(|(f, _)| f.ends_with("en.json")).unwrap();
        for (file, lang) in &all {
            for (k, v) in en {
                let t = lang.get(k).unwrap_or_else(|| panic!("{file}: {k} missing"));
                assert!(!t.trim().is_empty(), "{file}: {k} empty");
                assert_eq!(params(t), params(v), "{file}: {k}");
            }
            assert_eq!(lang.len(), en.len(), "{file}: unknown keys");
        }
        for (code, _) in CODES {
            assert!(en.contains_key(&format!("error.{code}")), "error.{code}");
        }
    }

    #[test]
    fn language_choice() {
        let available = ["en".to_string(), "fr".into()];
        let pick = |set, sys: &[&str]| pick_lang(set, &sys.iter().map(|s| s.to_string()).collect::<Vec<_>>(), &available);
        assert_eq!(pick(None, &["fr-FR"]), "fr");
        assert_eq!(pick(None, &["de-DE"]), "en");
        assert_eq!(pick(None, &["de-DE", "fr-CA"]), "fr");
        assert_eq!(pick(Some("en"), &["fr-FR"]), "en");
        assert_eq!(pick(Some("xx"), &["fr-FR"]), "fr");
    }

    #[test]
    fn stray_guard_stops_loops() {
        let mut g = StrayGuard::default();
        let t = Instant::now();
        assert_eq!([0, 10, 20, 30].map(|s| g.allow("a", t + Duration::from_secs(s))), [true, true, true, false]);
        assert!(g.allow("b", t));
        assert!(g.allow("a", t + Duration::from_secs(400)));
    }
}
