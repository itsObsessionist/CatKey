//! App state, config files, the shortcut-effects dispatcher and window management.

use crate::{hook, tray, win};
use catkey_core::engine::Effect;
use catkey_core::{compile, Compiled, Config, Settings};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, RunEvent, WebviewUrl, WebviewWindowBuilder, WindowEvent};

/// True while the window (and its webview) exists.
pub static UI_OPEN: AtomicBool = AtomicBool::new(false);
/// Set while a backup is being restored: nothing in memory may overwrite the restored files.
pub static NO_SAVE: AtomicBool = AtomicBool::new(false);

pub const POWERTOYS_ENGINE: &str = "PowerToys.KeyboardManagerEngine.exe";

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    #[serde(default)]
    pub day: String,
    #[serde(default)]
    pub today: u64,
    #[serde(default)]
    pub total: u64,
    #[serde(default)]
    pub per_rule: HashMap<String, u64>,
    #[serde(skip)]
    pub dirty: bool,
}

pub struct AppState {
    pub dir: PathBuf,
    pub config: Mutex<Config>,
    pub compiled: Mutex<Arc<Compiled>>,
    pub stats: Mutex<Stats>,
    pub first_run: bool,
    pub config_reset: bool,
    /// config.json came from an older Cat Key and was brought up to date (the UI says so once).
    pub upgraded: AtomicBool,
    pub icons: Mutex<HashMap<String, Option<String>>>,
}

/// %APPDATA%\CatKey on Windows, ~/Library/Application Support/CatKey on a Mac,
/// ~/.config/CatKey on Linux (or wherever XDG_CONFIG_HOME points).
pub fn config_dir() -> PathBuf {
    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME")
            .map(|h| PathBuf::from(h).join("Library").join("Application Support"))
            .unwrap_or_else(std::env::temp_dir)
            .join("CatKey")
    }
    #[cfg(target_os = "linux")]
    {
        std::env::var_os("XDG_CONFIG_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
            .unwrap_or_else(std::env::temp_dir)
            .join("CatKey")
    }
    #[cfg(windows)]
    {
        std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("CatKey")
    }
}

pub fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())
}

pub fn save_config_file(dir: &Path, cfg: &Config) -> Result<(), String> {
    if NO_SAVE.load(Ordering::SeqCst) {
        return Ok(());
    }
    let text = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    write_atomic(&dir.join("config.json"), &text)
}

/// (config, first run?, was the file broken and replaced?)
/// (config, first run, file was damaged, upgraded from an older version)
fn load_config(dir: &Path) -> (Config, bool, bool, bool) {
    let path = dir.join("config.json");
    match std::fs::read_to_string(&path) {
        Ok(text) => match serde_json::from_str::<Config>(&text) {
            Ok(mut c) => {
                let upgraded = c.migrate();
                c.normalize();
                (c, false, false, upgraded)
            }
            Err(e) => {
                crate::log(&format!("config.json could not be read ({e}); keeping a copy and starting fresh"));
                let _ = std::fs::copy(&path, dir.join("config.broken.json"));
                (Config::default(), false, true, false)
            }
        },
        Err(_) => (Config::default(), true, false, false),
    }
}

fn load_stats(dir: &Path) -> Stats {
    std::fs::read_to_string(dir.join("stats.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

pub fn save_stats(app: &AppHandle) {
    if NO_SAVE.load(Ordering::SeqCst) {
        return;
    }
    let state = app.state::<AppState>();
    let snapshot = {
        let mut s = state.stats.lock().unwrap();
        if !s.dirty {
            return;
        }
        s.dirty = false;
        s.clone()
    };
    if let Ok(text) = serde_json::to_string(&snapshot) {
        let _ = write_atomic(&state.dir.join("stats.json"), &text);
    }
}

fn bump_stats(app: &AppHandle, rule_id: Option<&str>) {
    let state = app.state::<AppState>();
    let mut s = state.stats.lock().unwrap();
    let today = win::local_date();
    if s.day != today {
        s.day = today;
        s.today = 0;
    }
    s.today += 1;
    s.total += 1;
    if let Some(id) = rule_id {
        *s.per_rule.entry(id.to_string()).or_insert(0) += 1;
    }
    s.dirty = true;
}

/// One change of the settings at a time, so that two changes made at once (a key set in Cat Spot while
/// a pin is added, or the fixes at start) never write over each other.
pub static CONFIG_WRITE: Mutex<()> = Mutex::new(());

/// Change the settings as they are right now with `f` (which says whether it changed anything), apply
/// and save them, and tell every window. Returns the saved settings when something changed.
pub fn update_config(app: &AppHandle, f: impl FnOnce(&mut Config) -> bool) -> Option<Config> {
    let _one = CONFIG_WRITE.lock().unwrap_or_else(|e| e.into_inner());
    let mut cfg = app.state::<AppState>().config.lock().ok()?.clone();
    if !f(&mut cfg) {
        return None;
    }
    match apply_config(app, cfg) {
        Ok(cfg) => {
            let _ = app.emit("ck://settings", &cfg.settings);
            Some(cfg)
        }
        Err(e) => {
            crate::log(&format!("settings: couldn't save a change ({e})"));
            None
        }
    }
}

/// The whole settings from the main window. Your own Cat Spot keys are not the main window's to
/// replace (it may hold a copy from before a key was set in Cat Spot): they stay as they are now, and
/// change only through Cat Spot's spot_set_key.
pub fn replace_config(app: &AppHandle, cfg: Config) -> Result<Config, String> {
    let _one = CONFIG_WRITE.lock().unwrap_or_else(|e| e.into_inner());
    let mut cfg = cfg;
    if let Ok(now) = app.state::<AppState>().config.lock() {
        cfg.settings.cat_spot.keys = now.settings.cat_spot.keys.clone();
    }
    apply_config(app, cfg)
}

/// Apply a config from the UI: normalize, hand to the keyboard thread, save.
pub fn apply_config(app: &AppHandle, cfg: Config) -> Result<Config, String> {
    let state = app.state::<AppState>();
    let mut cfg = cfg;
    cfg.normalize();
    let compiled = Arc::new(compile(&cfg));
    hook::send(hook::Cmd::Config(compiled.clone()));
    hook::send(hook::Cmd::Enabled(cfg.enabled));
    *state.compiled.lock().unwrap() = compiled;
    let old = {
        let mut g = state.config.lock().unwrap();
        std::mem::replace(&mut *g, cfg.clone())
    };
    save_config_file(&state.dir, &cfg)?;
    // Asleep, the whole cat sleeps: the shortcuts, and everything you didn't keep awake in
    // Sleep's choices (the island, the taskbar, widgets, the wallpaper, the switcher, paws,
    // tips, the cat ball, key sounds, ambience). Your settings stay as they are for waking.
    let awake = awake_settings(&cfg);
    crate::coach::set_settings(&awake);
    crate::dock::set_settings(&awake.dock);
    crate::paws::set_settings(&awake.paws);
    crate::switcher::set_settings(&awake.switcher);
    crate::island::set_settings(&awake.island);
    crate::drift::set_settings(&awake.drift);
    crate::appdock::set_settings(&awake.app_dock);
    crate::widgets::set_settings(&awake.widgets);
    crate::wallpaper::set_settings(&awake.wallpaper);
    let keys_asleep = !cfg.enabled && cfg.settings.sleep.key_sounds;
    crate::keysound::configure(&cfg.settings.key_sounds, !keys_asleep && cfg.settings.sounds, cfg.settings.sound_volume);
    crate::ambience::configure(&cfg.settings.ambience, cfg.settings.purr_volume);
    nap_ambience(!cfg.enabled && cfg.settings.sleep.ambience);
    if old.settings.launch_at_startup != cfg.settings.launch_at_startup
        || old.settings.admin_mode != cfg.settings.admin_mode
    {
        let s = cfg.settings.clone();
        spawn!(move || {
            if let Err(e) = apply_startup(&s) {
                crate::log(&format!("startup setting: {e}"));
            }
        });
    }
    tray::refresh(app);
    Ok(cfg)
}

/// The settings each part runs with right now: yours, with what sleeps switched off while
/// the cat is asleep.
pub fn awake_settings(cfg: &Config) -> Settings {
    let mut a = cfg.settings.clone();
    if cfg.enabled {
        return a;
    }
    let z = cfg.settings.sleep.clone();
    if z.coach {
        a.coach = false;
    }
    if z.dock {
        a.dock.on = false;
    }
    if z.paws {
        a.paws.on = false;
        a.paws.cursor = false;
        a.paws.style = 0;
    }
    if z.switcher {
        a.switcher.on = false;
    }
    if z.island {
        a.island.on = false;
    }
    if z.taskbar {
        a.app_dock.on = false;
    }
    if z.widgets {
        a.widgets.on = false;
    }
    if z.wallpaper {
        a.wallpaper.on = false;
    }
    a
}

/// The ambience naps with the cat, and what was playing comes back when it wakes.
static NAPPED: Mutex<Option<Vec<String>>> = Mutex::new(None);
fn nap_ambience(nap: bool) {
    let mut g = NAPPED.lock().unwrap();
    if nap && g.is_none() {
        let on: Vec<String> = crate::ambience::state().layers.iter().filter(|l| l.on).map(|l| l.id.to_string()).collect();
        if !on.is_empty() {
            crate::ambience::stop_all();
        }
        *g = Some(on);
    } else if !nap {
        if let Some(on) = g.take() {
            for id in on {
                crate::ambience::set(&id, Some(true), None);
            }
        }
    }
}

pub fn set_enabled(app: &AppHandle, enabled: bool) {
    let mut cfg = app.state::<AppState>().config.lock().unwrap().clone();
    if cfg.enabled == enabled {
        return;
    }
    cfg.enabled = enabled;
    if apply_config(app, cfg).is_ok() {
        let _ = app.emit("ck://enabled", enabled);
    }
}

/// When a page last reached the app (ms since the app started).
static PULSE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
fn since_start_ms() -> u64 {
    static T0: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    T0.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64
}

/// A page says it can still reach the app (asked for by `watch_answers`).
#[tauri::command]
pub fn pulse() {
    PULSE.store(since_start_ms(), Ordering::SeqCst);
}

/// Can Cat Key's pages still reach the app? Now and then one of them is asked to say so. If
/// none can for a minute, the app looks alive (everything still draws and animates) but no
/// window can open, no setting gets through and no picture loads: the log says so, once when
/// it stops and once if it comes back.
fn watch_answers(app: AppHandle) {
    spawn!(move || {
        let mut misses = 0u32;
        let mut stuck = false;
        loop {
            std::thread::sleep(Duration::from_secs(20));
            let Some(w) = ["appdock", "island", "widgets", "main", "dock"].iter().find_map(|l| app.get_webview_window(l)) else {
                misses = 0;
                continue;
            };
            let asked = since_start_ms();
            let _ = w.eval("window.__TAURI__ && window.__TAURI__.core.invoke('pulse')");
            std::thread::sleep(Duration::from_secs(10));
            if PULSE.load(Ordering::SeqCst) >= asked {
                if stuck {
                    crate::log("its pages reach the app again");
                }
                misses = 0;
                stuck = false;
            } else {
                misses += 1;
                if misses == 3 && !stuck {
                    stuck = true;
                    crate::log(&format!("Cat Key's pages can't reach the app any more ({} s after it started): windows can't open, settings don't get through and pictures don't load until Cat Key is restarted", asked / 1000));
                }
            }
        }
    });
}

pub fn toggle_enabled(app: &AppHandle) {
    let on = app.state::<AppState>().config.lock().unwrap().enabled;
    set_enabled(app, !on);
}

/// Make "start with Windows" match the settings (Run key, or a logon task in admin mode).
pub fn apply_startup(settings: &Settings) -> Result<(), String> {
    let elevated = win::is_elevated();
    if !settings.launch_at_startup {
        win::set_run_entry(None);
        if elevated {
            win::delete_admin_task()?;
        }
        return Ok(());
    }
    if settings.admin_mode && elevated {
        // Also when it still starts another copy (a portable one from before an install).
        if !win::admin_task_exists() || !win::admin_task_is_ours() {
            win::create_admin_task()?;
        }
        win::set_run_entry(None);
    } else {
        let cmd = win::autostart_command();
        if win::get_run_entry().as_deref() != Some(cmd.as_str()) && !win::set_run_entry(Some(&cmd)) {
            return Err("couldn't write the startup entry".into());
        }
        if elevated && !settings.admin_mode {
            win::delete_admin_task()?;
        }
    }
    Ok(())
}

/// "on" | "off" | "blocked" (Windows switched it off in Startup apps) | "missing"
pub fn startup_status(settings: &Settings) -> &'static str {
    if !settings.launch_at_startup {
        return "off";
    }
    if settings.admin_mode && win::is_elevated() {
        return if win::admin_task_exists() && win::admin_task_is_ours() { "on" } else { "missing" };
    }
    match win::get_run_entry() {
        Some(cmd) if cmd == win::autostart_command() => {
            if win::startup_approved() == Some(false) {
                "blocked"
            } else {
                "on"
            }
        }
        _ => "missing",
    }
}

static CREATING: AtomicBool = AtomicBool::new(false);

pub fn show_main(app: &AppHandle) {
    crate::updater::nudge();
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }
    if CREATING.swap(true, Ordering::SeqCst) {
        return; // already being created
    }
    // On Windows, creating a webview from the main thread inside an event handler
    // (tray click, menu, second-instance callback) deadlocks. Build it from a thread.
    let app = app.clone();
    spawn!(move || {
        build_main(&app);
        CREATING.store(false, Ordering::SeqCst);
    });
}

fn build_main(app: &AppHandle) {
    let built = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
        .additional_browser_args(crate::WEB_ARGS)
        .title("Cat Key")
        .inner_size(1040.0, 720.0)
        .min_inner_size(820.0, 600.0)
        .decorations(false)
        .shadow(true)
        .resizable(true)
        .center()
        .visible(false)
        // See-through, so the Liquid glass look can show what's behind it (every other look
        // paints the whole window itself).
        .transparent(true)
        .build();
    match built {
        Ok(w) => {
            UI_OPEN.store(true, Ordering::SeqCst);
            w.on_window_event(|e| {
                if let WindowEvent::Destroyed = e {
                    UI_OPEN.store(false, Ordering::SeqCst);
                    hook::set_capture(false);
                    hook::send(hook::Cmd::StopRecord);
                }
            });
            // If the page is slow to say it's ready, show the window anyway.
            std::thread::sleep(Duration::from_millis(1800));
            if !w.is_visible().unwrap_or(false) {
                let _ = w.show();
                let _ = w.set_focus();
            }
        }
        Err(e) => crate::log(&format!("could not open the window: {e}")),
    }
}

#[derive(Serialize, Clone)]
struct RecordPayload {
    phase: &'static str,
    shortcut: Option<String>,
}

/// A shortcut that opens one of Cat Key's own tools ("catkey://switch").
fn cat_tool(app: &AppHandle, tool: &str) {
    match tool.trim().trim_end_matches('/').to_lowercase().as_str() {
        "switch" | "switcher" => crate::switcher::from_shortcut(),
        "start" | "catstart" => crate::catstart::toggle(),
        "finder" | "catfinder" => crate::finder::open(app, None),
        "hub" | "catgpt-app" | "terminal" => crate::term::open_hub(app, if tool.contains("terminal") { Some("terminal") } else { None }),
        t if t.starts_with("hub/") => crate::term::open_hub(app, Some(&t[4..])),
        "catgpt" => crate::catgpt::from_shortcut(""),
        "drift" | "bubble" => crate::drift::drift_now(),
        "island" => crate::island::open_from_shortcut(""),
        t if t.starts_with("island/") => crate::island::open_from_shortcut(&t[7..]),
        t if t.starts_with("catgpt/") => crate::catgpt::from_shortcut(&t[7..]),
        "window" | "open" | "" => show_main(app),
        other => crate::log(&format!("no Cat Key tool called {other}")),
    }
}

/// Is this one of the names a Cat Key tool goes by ("start" and "catstart" are one)?
fn same_tool(target: &str, tool: &str) -> bool {
    let Some(t) = target.trim().strip_prefix("catkey://") else { return false };
    let t = t.trim_end_matches('/').to_lowercase();
    let want = tool.trim().trim_end_matches('/').to_lowercase();
    let plain = |x: &str| x.strip_prefix("cat").filter(|r| matches!(*r, "start" | "finder")).map(str::to_string).unwrap_or_else(|| x.to_string());
    plain(&t) == plain(&want)
}

/// The keys that open one of Cat Key's own tools ("start", "finder"…), for its own page to
/// show ("⌘ ⌥ Space opens this"). Empty when none do, or Cat Key is napping.
#[tauri::command]
pub fn tool_keys(state: tauri::State<'_, AppState>, tool: String) -> Vec<String> {
    let cfg = state.config.lock().unwrap();
    if !cfg.enabled {
        return Vec::new();
    }
    cfg.rules
        .iter()
        .filter(|r| r.enabled && matches!(&r.action, catkey_core::config::Action::Launch { target, .. } if same_tool(target, &tool)))
        .map(|r| r.trigger.to_string())
        .collect()
}

/// "Give it keys": Cat Key opens on a new shortcut that already opens this tool.
#[tauri::command]
pub fn tool_keys_set(app: AppHandle, tool: String, name: String) {
    show_main(&app);
    let target = format!("catkey://{}", tool.trim().trim_end_matches('/'));
    let a = app.clone();
    // The page may still be waking up: say it twice, it opens one editor.
    spawn!(move || {
        for wait in [150u64, 900] {
            std::thread::sleep(Duration::from_millis(wait));
            let _ = a.emit_to("main", "ck://new-rule", serde_json::json!({ "target": target, "name": name }));
        }
    });
}

fn start_dispatcher(app: AppHandle, rx: Receiver<Effect>) {
    std::thread::Builder::new()
        .name("catkey-effects".into())
        .spawn(move || {
            #[cfg(windows)]
            unsafe {
                use windows_sys::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE};
                CoInitializeEx(std::ptr::null(), (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) as u32);
            }
            while let Ok(e) = rx.recv() {
                match e {
                    Effect::Fired { rule } => {
                        let id = {
                            let state = app.state::<AppState>();
                            let c = state.compiled.lock().unwrap();
                            c.rule_ids.get(rule as usize).cloned()
                        };
                        bump_stats(&app, id.as_deref());
                        if UI_OPEN.load(Ordering::Relaxed) {
                            let _ = app.emit("ck://fired", id);
                        }
                    }
                    Effect::Launch { target, args } => {
                        // Cat Key's own tools, for shortcuts: catkey://switch …
                        if let Some(tool) = target.strip_prefix("catkey://") {
                            cat_tool(&app, tool);
                            continue;
                        }
                        if let Err(err) = win::launch(&target, &args) {
                            crate::log(&format!("open {target}: {err}"));
                            let _ = app.emit("ck://error", format!("Couldn't open {target}: {err}"));
                        }
                    }
                    Effect::Toggled { enabled } => {
                        let a = app.clone();
                        // Called from the keyboard thread's pause hotkey: config + tray + UI.
                        let mut cfg = a.state::<AppState>().config.lock().unwrap().clone();
                        cfg.enabled = enabled;
                        let _ = apply_config(&a, cfg);
                        let _ = a.emit("ck://enabled", enabled);
                    }
                    Effect::RecordUpdate { shortcut } => {
                        let _ = app.emit("ck://record", RecordPayload { phase: "update", shortcut: Some(shortcut) });
                    }
                    Effect::RecordDone { shortcut } => {
                        let _ = app.emit("ck://record", RecordPayload { phase: "done", shortcut });
                    }
                    Effect::RecordCancelled => {
                        let _ = app.emit("ck://record", RecordPayload { phase: "cancel", shortcut: None });
                    }
                }
            }
        })
        .expect("start effects thread");
}

pub fn run(args: Vec<String>) {
    let autostart = args.iter().any(|a| a == "--autostart" || a == "--hidden");
    // For automated testing only: keys typed by other programs count as real presses.
    let beside_exe = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("catkey-test-keys")));
    if args.iter().any(|a| a == "--test-keys") || beside_exe.map(|f| f.exists()).unwrap_or(false) {
        hook::set_test_keys(true);
        crate::log("test mode: keys typed by other programs are remapped too");
    }
    win::opt_out_of_power_throttling_for_process();
    let dir = config_dir();
    let _ = std::fs::create_dir_all(&dir);
    let (mut cfg, first_run, config_reset, upgraded) = load_config(&dir);
    let mut seeded_now = false;
    // The Cat Dock starts with File Explorer and your browser on it, once.
    if !cfg.settings.app_dock.seeded {
        if cfg.settings.app_dock.pinned.is_empty() {
            cfg.settings.app_dock.pinned = crate::appdock::starter_pins();
        }
        cfg.settings.app_dock.seeded = true;
        seeded_now = true;
    }

    if args.iter().any(|a| a == "--autostart") && !cfg.settings.launch_at_startup {
        // Started by a leftover startup entry after the user turned it off.
        let _ = apply_startup(&cfg.settings);
        return;
    }
    // A second copy only wakes the first one up (single-instance plugin) and exits.
    let second = win::another_instance_running();
    // Admin mode, but this copy has no admin rights (you opened Cat Key, or an update
    // restarted it): the "when opened" task starts it as administrator without Windows
    // asking, and this copy steps aside.
    #[cfg(windows)]
    if !second && cfg.settings.admin_mode && !win::is_elevated() && !args.iter().any(|a| a == "--no-elevate") {
        let note = dir.join("handoff.json");
        let _ = std::fs::write(&note, format!("{{\"pid\":{},\"show\":{}}}", std::process::id(), !autostart));
        if win::start_through_now_task() {
            crate::log("admin mode: started as administrator through its task (Windows didn't need to ask)");
            return;
        }
        let _ = std::fs::remove_file(&note);
    }
    if second {
        // We were started by the user, so we may hand the foreground to the first copy.
        win::allow_any_foreground();
    }
    if (first_run || upgraded || seeded_now) && !second {
        // Save the starter set (or an upgrade) once, so it isn't offered again after the user changes it.
        if let Err(e) = save_config_file(&dir, &cfg) {
            crate::log(&format!("couldn't save config.json: {e}"));
        }
    }

    // The keyboard works from here on, before any window exists.
    let compiled = Arc::new(compile(&cfg));
    let (tx, rx) = mpsc::channel::<Effect>();
    if !second {
        hook::start(compiled.clone(), cfg.enabled, tx);
    }

    // Started asleep: what naps with the cat starts napping.
    let coach_settings = awake_settings(&cfg);
    let settings = coach_settings.clone();
    crate::ambience::configure(&cfg.settings.ambience, cfg.settings.purr_volume);
    let keys_asleep = !cfg.enabled && cfg.settings.sleep.key_sounds;
    crate::keysound::configure(&cfg.settings.key_sounds, !keys_asleep && cfg.settings.sounds, cfg.settings.sound_volume);
    let state = AppState {
        stats: Mutex::new(load_stats(&dir)),
        dir,
        config: Mutex::new(cfg),
        compiled: Mutex::new(compiled),
        first_run,
        config_reset,
        upgraded: AtomicBool::new(upgraded),
        icons: Mutex::new(HashMap::new()),
    };

    let app = tauri::Builder::default()
        // The window library would take the raw keyboard and mouse for its own window (for
        // events Cat Key never uses), away from the keyboard watchdog and the paws: it doesn't
        // need them, and every mouse move it handled cost a little.
        .device_event_filter(tauri::DeviceEventFilter::Always)
        // Every window's page naps while its window is hidden or minimized (see nap.rs).
        .on_page_load(|_webview, _payload| {
            #[cfg(windows)]
            if _payload.event() == tauri::webview::PageLoadEvent::Finished {
                crate::nap::watch(_webview);
            }
        })
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            if !argv.iter().any(|a| a == "--autostart") {
                show_main(app);
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        // Your wallpaper videos, from Cat Key's wallpapers folder only.
        .register_uri_scheme_protocol("ckwall", |_ctx, req| crate::wallpaper::serve(&req))
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            pulse,
            crate::commands::get_state,
            crate::commands::get_status,
            crate::commands::get_stats,
            crate::commands::save_config,
            crate::commands::set_enabled,
            crate::commands::start_recording,
            crate::commands::stop_recording,
            crate::commands::running_apps,
            crate::commands::installed_apps,
            crate::commands::app_icon,
            crate::commands::pick_program,
            crate::commands::import_powertoys,
            crate::commands::import_file,
            crate::commands::export_file,
            crate::commands::restore_defaults,
            crate::commands::set_admin_mode,
            crate::commands::mac_allow,
            crate::commands::keyboard_pulse,
            crate::shape::shape_window,
            crate::commands::restart_normal,
            crate::commands::ui_ready,
            crate::commands::window_minimize,
            crate::commands::window_toggle_maximize,
            crate::commands::window_close,
            crate::commands::quit_app,
            crate::commands::app_relaunch,
            crate::commands::open_link,
            crate::commands::open_ai_app,
            crate::commands::open_system_page,
            crate::commands::repair_startup,
            crate::commands::restart_app,
            crate::commands::key_log,
            crate::commands::key_log_take,
            crate::commands::save_text,
            crate::commands::open_text_file,
            crate::commands::powertoys_rules,
            crate::commands::clipboard_seq,
            crate::commands::read_clipboard,
            crate::commands::own_keys,
            crate::glass::glass_here,
            crate::glass::glass_grab,
            crate::glass::glass_hide_from_capture,
            crate::commands::focus_window,
            crate::commands::set_tracked,
            crate::commands::tracked_counts,
            crate::commands::coach_stats,
            crate::commands::set_coach_dict,
            crate::commands::coach_demo,
            crate::commands::coach_last,
            crate::commands::coach_forget,
            crate::commands::purr_set,
            crate::commands::key_sound_preview,
            crate::updater::update_check,
            crate::switcher::bow_edge,
            crate::switcher::switch_keys_live,
            crate::switcher::switch_capture_key,
            crate::switcher::bow_alive,
            crate::switcher::switch_minimize,
            crate::switcher::switch_pin,
            crate::switcher::switch_open_pin,
            crate::catgpt::editor_open,
            crate::catgpt::editor_item,
            crate::catgpt::editor_bytes,
            crate::catgpt::editor_save,
            crate::commands::log_tail,
            crate::commands::cursor_styles,
            crate::updater::update_install,
            crate::commands::purr_state,
            crate::commands::data_info,
            crate::commands::open_data_folder,
            crate::commands::save_progress,
            crate::commands::load_progress,
            crate::commands::backup_now,
            crate::commands::restore_backup,
            crate::commands::set_capture,
            crate::commands::coach_hide,
            crate::commands::coach_ignore,
            crate::commands::coach_adjust,
            crate::commands::coach_take_adjust,
            crate::dock::dock_info,
            crate::island::island_info,
            crate::island::island_notch,
            crate::island::island_room,
            crate::perms::permissions_list,
            crate::perms::permissions_kept,
            crate::perms::permission_allow,
            crate::perms::permission_revoke,
            crate::permit::guide_ready,
            crate::permit::guide_close,
            crate::permit::guide_drag,
            crate::island::island_slim,
            crate::island::island_vitals,
            crate::island::island_catgpt,
            crate::island::island_open_catgpt,
            crate::appdock::appdock_info,
            crate::appdock::appdock_icon,
            crate::appdock::appdock_click,
            crate::commands::page_log,
            crate::switcher::switch_do,
            crate::appdock::appdock_tray,
            crate::appdock::appdock_tray_click,
            crate::appdock::appdock_finder,
            crate::appdock::appdock_trash,
            crate::appdock::appdock_room,
            crate::appdock::appdock_open_with,
            crate::appdock::appdock_menu,
            crate::appdock::appdock_new,
            crate::appdock::appdock_close,
            crate::appdock::appdock_pin,
            crate::appdock::appdock_open_settings,
            crate::appdock::appdock_taskbar_settings,
            crate::appdock::appdock_system,
            crate::appdock::appdock_status,
            crate::appdock::appdock_catgpt,
            crate::appdock::appdock_catgpt_island,
            crate::catstart::catstart_toggle,
            crate::catstart::catstart_hide,
            crate::catstart::catstart_info,
            crate::catstart::catstart_apps,
            crate::catstart::catstart_open,
            crate::catstart::catstart_web,
            crate::catstart::catstart_pin,
            crate::catstart::catstart_power,
            crate::catstart::catstart_settings,
            crate::catstart::catstart_system,
            crate::catstart::catstart_files,
            crate::catstart::catstart_windows_start,
            crate::finder::finder_open,
            crate::finder::finder_list,
            crate::finder::finder_details,
            crate::finder::finder_places,
            crate::finder::finder_search,
            crate::finder::finder_drag_out,
            crate::term::term_shells,
            crate::term::term_open,
            crate::term::term_attach,
            crate::term::term_write,
            crate::term::term_resize,
            crate::term::term_close,
            crate::term::term_rename,
            crate::term::term_list,
            crate::term::term_pick_folder,
            crate::term::hub_open,
            crate::catgpt::area_done,
            crate::catgpt::catgpt_note_set,
            crate::catgpt::catgpt_copy,
            crate::dock::dock_copy_items,
            crate::term::hub_term_here,
            crate::term::hub_take_cwd,
            crate::term::hub_ai_windows,
            crate::term::hub_focus,
            crate::term::hub_window,
            crate::catgpt::hub_open_chat,
            crate::finder::finder_launch,
            crate::finder::finder_reveal,
            crate::finder::finder_native,
            crate::finder::finder_copy,
            crate::finder::finder_paste,
            crate::finder::finder_move,
            crate::finder::finder_delete,
            crate::finder::finder_rename,
            crate::finder::finder_new_folder,
            crate::finder::finder_thumb,
            crate::finder::finder_window,
            crate::control::control_state,
            crate::control::control_set,
            crate::control::control_open,
            crate::islandweb::islandweb_open,
            crate::islandweb::islandweb_close,
            crate::islandweb::islandweb_go,
            crate::islandweb::islandweb_nav,
            crate::widgets::widgets_info,
            crate::widgets::widgets_cursor,
            crate::widgets::widgets_todos,
            crate::widgets::widgets_todos_save,
            crate::widgets::widgets_copy,
            tool_keys,
            tool_keys_set,
            crate::widgets::widgets_typing,
            crate::widgets::widgets_move,
            crate::widgets::widgets_open_settings,
            crate::wallpaper::wallpaper_info,
            crate::wallpaper::wallpaper_status,
            crate::wallpaper::wallpaper_paused,
            crate::wallpaper::wallpaper_files,
            crate::wallpaper::wallpaper_add_file,
            crate::wallpaper::wallpaper_download,
            crate::wallpaper::wallpaper_remove,
            crate::wallpaper::wallpaper_pick,
            crate::wallpaper::wallpaper_open_folder,
            crate::ambience::ambience_state,
            crate::ambience::ambience_set,
            crate::ambience::ambience_volume,
            crate::ambience::ambience_stop,
            crate::island::island_open_settings,
            crate::island::island_keys,
            crate::ctl_lists::control_audio,
            crate::ctl_lists::control_audio_use,
            crate::ctl_lists::control_wifi_list,
            crate::ctl_lists::control_wifi_join,
            crate::ctl_lists::control_bt_list,
            crate::notify::notices_list,
            crate::notify::notices_open,
            crate::notify::notices_system,
            crate::drift::drift_fx_ready,
            crate::drift::drift_fx_done,
            crate::drift::drift_grab,
            crate::drift::drift_info,
            crate::drift::drift_menu,
            crate::drift::drift_now,
            crate::drift::drift_all_back,
            crate::drift::drift_count,
            crate::drift::drift_dots_click,
            crate::island::island_open_profile,
            crate::island::island_body,
            crate::catgpt::catgpt_rec_state,
            crate::switcher::spot_settings,
            crate::switcher::spot_save_keys,
            crate::spotkeys::spot_set_key,
            crate::switcher::spot_show,
            crate::catgpt::catgpt_rec_system,
            crate::catgpt::catgpt_dim_now,
            crate::catgpt::catgpt_rec_mic,
            crate::catgpt::catgpt_rec_pause,
            crate::catgpt::catgpt_rec_level,
            crate::catgpt::catgpt_rec_set,
            crate::permit::permit_ready,
            crate::permit::permit_close,
            crate::catgpt::catgpt_annotate,
            crate::media::media_now,
            crate::media::media_do,
            crate::dock::dock_open,
            crate::dock::dock_peek,
            crate::dock::dock_pin,
            crate::dock::dock_tab,
            crate::dock::dock_press,
            crate::dock::dock_add_text,
            crate::dock::dock_remove,
            crate::dock::dock_set_cut,
            crate::dock::dock_clear,
            crate::dock::dock_paste,
            crate::dock::dock_clear_all,
            crate::dock::dock_open_item,
            crate::dock::dock_reveal,
            crate::dock::dock_copy_item,
            crate::dock::dock_drag_out,
            crate::dock::dock_purr_volume,
            crate::dock::clip_copy,
            crate::dock::dock_keep_clip,
            crate::dock::clip_pin,
            crate::dock::clip_delete,
            crate::dock::clip_clear,
            crate::dock::clip_pause,
            crate::dock::timer_start,
            crate::dock::timer_pause,
            crate::dock::timer_resume,
            crate::dock::timer_stop,
            crate::dock::walk_last,
            crate::dock::walk_dismiss,
            crate::dock::walk_test,
            crate::dock::dock_set_end,
            crate::dock::dock_hide,
            crate::catgpt::catgpt_info,
            crate::catgpt::catgpt_ask_capture,
            crate::catgpt::catgpt_shot,
            crate::catgpt::catgpt_draw,
            crate::catgpt::catgpt_record,
            crate::catgpt::catgpt_note,
            crate::catgpt::catgpt_add_files,
            crate::catgpt::catgpt_pick_files,
            crate::catgpt::catgpt_remove,
            crate::catgpt::catgpt_clear,
            crate::catgpt::catgpt_open_folder,
            crate::catgpt::catgpt_open_item,
            crate::catgpt::catgpt_image,
            crate::catgpt::catgpt_send,
            crate::catgpt::catgpt_recent,
            crate::catgpt::catgpt_wheel_last,
            crate::catgpt::catgpt_wheel_hide,
            crate::catgpt::catgpt_canvas_bg,
            crate::catgpt::catgpt_canvas_new,
            crate::catgpt::catgpt_canvas_save,
            crate::catgpt::catgpt_canvas_close,
            crate::catgpt::catgpt_wheel_open,
            crate::paws::paws_try,
            crate::paws::paws_colors,
            crate::switcher::switch_state,
            crate::switcher::switch_ready,
            crate::switcher::switch_to,
            crate::switcher::switch_close_window,
            crate::switcher::switch_hide,
            crate::switcher::switch_try,
            crate::switcher::alttab_pick,
            crate::commands::take_inbox,
            crate::commands::mcp_info,
            crate::commands::mcp_connect,
        ])
        .setup(move |app| {
            if second {
                std::process::exit(0);
            }
            let handle = app.handle().clone();
            // The keyboard watchdog listened before the app was built; building it took the
            // raw keyboard away (see device_event_filter above): take it back.
            #[cfg(windows)]
            hook::send(hook::Cmd::Rewatch);
            #[cfg(windows)]
            crate::nap::start_reaper(&handle);
            #[cfg(windows)]
            crate::privacy::start(&handle);
            #[cfg(windows)]
            crate::usage::start(handle.clone());
            tray::create(&handle)?;
            start_dispatcher(handle.clone(), rx);
            crate::coach::start(handle.clone(), handle.state::<AppState>().dir.clone(), &coach_settings);
            // For the release check: "--dock-test" shows the Dock, a cat walk and a short timer.
            let dock_test = std::env::args().any(|a| a == "--dock-test");
            let mut dock_settings = coach_settings.dock.clone();
            if dock_test {
                dock_settings.on = true;
            }
            crate::dock::start(&handle, handle.state::<AppState>().dir.clone(), &dock_settings);
            crate::paws::start(&handle, &coach_settings.paws);
            crate::switcher::start(&handle, &coach_settings.switcher);
            // Your own Cat Spot keys and pins that point into an app's version folder follow the app.
            #[cfg(windows)]
            {
                let h = handle.clone();
                spawn!(move || {
                    std::thread::sleep(std::time::Duration::from_secs(3));
                    crate::spotkeys::settle(&h);
                });
            }
            crate::ambience::start(&handle);
            crate::island::start(&handle, &settings.island);
            crate::perms::watch(handle.clone());
            // For the release checks: a real shell in the CatGPT app's terminal answers; then quit.
            if std::env::args().any(|a| a == "--term-check") {
                spawn!(|| {
                    std::thread::sleep(std::time::Duration::from_secs(3));
                    let ok = crate::term::self_check();
                    std::process::exit(if ok { 0 } else { 3 });
                });
            }
            // For the Mac checks: once the app is up, what Cat Finder asks about each file in a
            // folder, on the threads Cat Finder itself uses; then quit.
            #[cfg(target_os = "macos")]
            if let Some(dir) = std::env::args().skip_while(|a| a != "--finder-check").nth(1) {
                spawn!(move || {
                    std::thread::sleep(std::time::Duration::from_secs(4));
                    crate::finder::check(&dir);
                    eprintln!("finder check: all done");
                    std::process::exit(0);
                });
            }
            crate::taskbar::recover();
            crate::catstart::start(&handle);
            crate::notify::start(&handle);
            crate::drift::start(&handle);
            crate::appdock::start(&handle, &settings.app_dock);
            crate::widgets::start(&handle, &settings.widgets);
            crate::wallpaper::start(&handle, &settings.wallpaper);
            if !cfg!(debug_assertions) {
                crate::updater::start_background(handle.clone());
            }
            crate::catgpt::start(&handle);
            watch_answers(handle.clone());
            // For the Mac checks' pictures: "--show-off" puts the desktop on show after a while
            // (this window hidden, the widgets and the wallpaper on), then opens Cat Start.
            if std::env::args().any(|a| a == "--show-off") {
                let h = handle.clone();
                spawn!(move || {
                    std::thread::sleep(Duration::from_secs(36));
                    if let Some(w) = h.get_webview_window("main") {
                        let _ = w.hide();
                    }
                    crate::log("show-off: the desktop, with the widgets and the wallpaper");
                    let ws: catkey_core::config::WidgetSettings = serde_json::from_value(serde_json::json!({})).unwrap_or_default();
                    crate::widgets::set_settings(&ws);
                    let wp: catkey_core::config::WallpaperSettings = serde_json::from_value(serde_json::json!({ "on": true })).unwrap_or_default();
                    crate::wallpaper::set_settings(&wp);
                    std::thread::sleep(Duration::from_secs(14));
                    crate::log("show-off: Cat Start");
                    crate::catstart::toggle();
                });
            }
            if dock_test {
                let h = handle.clone();
                spawn!(move || {
                    std::thread::sleep(Duration::from_secs(3));
                    crate::dock::walk(&h, "Release check: the cat walks.".into());
                    crate::dock::timer_start(h.clone(), 0.1, "Release check".into());
                    crate::log("dock: test walk and timer started");
                    // The paws too: the paw pointer and a print next to the pointer.
                    crate::paws::set_settings(&catkey_core::config::PawSettings { on: true, cursor: true, style: 0, colors: Vec::new() });
                    crate::paws::paws_try();
                    crate::log("dock: test paws tried");
                    // A picture of the walk (and the Dock) for the run's artifacts.
                    std::thread::sleep(Duration::from_millis(1500));
                    crate::catgpt::ci_picture("walk");
                    // And the app switcher: the list of windows, and its panel once.
                    std::thread::sleep(Duration::from_secs(1));
                    crate::switcher::self_test(&h);
                    // And a coach tip.
                    std::thread::sleep(Duration::from_secs(2));
                    crate::coach::demo();
                    let mut tip = false;
                    for _ in 0..20 {
                        std::thread::sleep(Duration::from_millis(500));
                        tip = h.get_webview_window("coach").and_then(|w| w.is_visible().ok()).unwrap_or(false);
                        if tip {
                            break;
                        }
                    }
                    crate::log(&format!("dock: coach tip shown {tip}"));
                    // And CatGPT: the basket, a screenshot, the wheel, the canvas, a short recording.
                    std::thread::sleep(Duration::from_secs(1));
                    crate::catgpt::ci_test();
                    // Opening at login: the checkup must read back what Fix it writes.
                    let s = Settings { launch_at_startup: true, ..Settings::default() };
                    match apply_startup(&s) {
                        Ok(()) => crate::log(&format!("dock: login item after Fix it: {}", startup_status(&s))),
                        Err(e) => crate::log(&format!("dock: login item after Fix it: error {e}")),
                    }
                    // Mac: Allow can clear Cat Key's own old permission entry (nothing else).
                    #[cfg(target_os = "macos")]
                    crate::win::reset_permissions(&["ScreenCapture"]);
                });
            }
            // For the release check of a new install: every part up on the settings a new install gets.
            if std::env::args().any(|a| a == "--fresh-check") {
                let h = handle.clone();
                spawn!(move || crate::fresh::check(&h));
            }
            // For the demo film's footage (P-153): Cat Key used as a person would, while the build records.
            #[cfg(windows)]
            if std::env::args().any(|a| a == "--demo-film") {
                let h = handle.clone();
                spawn!(move || crate::demo::run(h));
            }
            let saver = handle.clone();
            spawn!(move || loop {
                std::thread::sleep(Duration::from_secs(120));
                save_stats(&saver);
            });
            // Packs an AI app sent through Cat Key's MCP connection: show them.
            let inbox = handle.clone();
            std::thread::Builder::new()
                .name("catkey-inbox".into())
                .spawn(move || {
                    let mut told: Option<std::time::Instant> = None;
                    loop {
                        std::thread::sleep(Duration::from_millis(1500));
                        if !crate::mcp::inbox_waiting() {
                            told = None;
                            continue;
                        }
                        if told.is_some_and(|t| t.elapsed() < Duration::from_secs(15)) {
                            continue;
                        }
                        told = Some(std::time::Instant::now());
                        show_main(&inbox);
                        let _ = inbox.emit_to("main", "ck://inbox", ());
                    }
                })
                .ok();
            spawn!(move || {
                if let Err(e) = apply_startup(&settings) {
                    crate::log(&format!("startup setting: {e}"));
                }
                // Admin mode: the task that spares you Windows' question next time.
                #[cfg(windows)]
                if win::is_elevated() {
                    if settings.admin_mode {
                        if let Err(e) = win::ensure_now_task() {
                            crate::log(&format!("admin mode: couldn't make its task ({e}); Windows will ask each time"));
                        }
                    } else {
                        win::delete_now_task();
                    }
                }
            });
            if !autostart {
                show_main(&handle);
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("Cat Key failed to start");

    app.run(|app, event| match event {
        RunEvent::ExitRequested { code, api, .. } => {
            // Closing the window just hides Cat Key in the tray; only Quit exits.
            if code.is_none() {
                api.prevent_exit();
            }
        }
        RunEvent::Exit => {
            // The normal pointer back, if it was a paw.
            #[cfg(windows)]
            crate::paw_cursor::apply(false, &[]);
            hook::send(hook::Cmd::Quit);
            save_stats(app);
            crate::coach::flush(true);
            crate::ambience::stop_all();
            crate::wallpaper::stop();
            crate::appdock::stop();
            crate::term::close_all();
            crate::drift::stop();
            // Windows' own three-finger swipe back while Cat Key isn't there.
            #[cfg(windows)]
            crate::trackpad::quitting();
            std::thread::sleep(Duration::from_millis(60));
        }
        // Mac: clicking Cat Key in the Dock brings the window back.
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { .. } => show_main(app),
        _ => {}
    });
}

