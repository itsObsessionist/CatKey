//! The app switcher: rest the pointer in a corner (or the middle of an edge) and a little
//! cat panel of your open windows pops up right there; click one to jump to it. It pops
//! up without taking the keyboard and goes away when the pointer leaves.
//!
//! A shortcut can open it too (a rule that opens `catkey://switch`): then it has the
//! keyboard, so the arrows, Enter, the numbers and typing to search all work.
//!
//! One small thread looks at the pointer a few times a second with the system's own calls
//! (no hook, no window), so it costs next to nothing.

use catkey_core::config::SwitcherSettings;
use catkey_core::switcher::{self as geo, Dwell, Rect};
use serde::Serialize;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use crate::shape::SeeThrough;

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SwitchItem {
    /// The window (Windows: its handle) or the app (Mac: its process id).
    pub id: String,
    pub title: String,
    /// The app's name ("Google Chrome").
    pub app: String,
    pub exe: String,
    pub path: String,
    /// In front right now.
    pub front: bool,
    /// Minimised (Windows), or hidden / with no window on screen (Mac).
    pub min: bool,
    pub can_close: bool,
    /// Its app is pinned to the Cat Taskbar / Cat Dock.
    #[serde(default)]
    pub pinned: bool,
    /// A pinned app that isn't open (the row opens it).
    #[serde(default)]
    pub closed: bool,
    /// Your own key for it in Cat Spot ("" for none), found by its app whatever its version
    /// (spotkeys.rs), and the name that key is kept under in the settings.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub own: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub own_id: String,
}

/// A screen, in the units the system's pointer uses (Windows: pixels; Mac: points).
#[derive(Clone, Copy, Debug)]
pub struct Screen {
    pub full: Rect,
    pub work: Rect,
    /// Pixels per point, for sizes: the display scale on Windows, 1 on a Mac.
    pub scale: f64,
}

/// The panel, in points.
const W: f64 = 344.0;
const HEAD: f64 = 66.0;
const ROW: f64 = 48.0;
const FOOT: f64 = 36.0;
const SEARCH: f64 = 40.0;
const MAX_H: f64 = 580.0;
/// Away from the screen's edges, so the very corner stays free for what's there.
const GAP: f64 = 10.0;
/// How far the pointer may wander off the panel before it goes.
const SLACK: f64 = 30.0;
/// Beside the pointer: this far from it.
/// Brought up by its own key: a wide panel in the very middle of the screen, always the same
/// size (nothing jumps as you type), in points.
const CENTER_W: f64 = 720.0;
const CENTER_H: f64 = 628.0;
/// Clear room around the panel inside its window, so its shadow falls whole (it was cut off
/// at the window's edge): sides, top, bottom (the shadow falls downward). The page draws
/// the panel this far in, and a click out there puts it away.
const CENTER_PAD: (f64, f64, f64) = (48.0, 32.0, 72.0);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum How {
    /// The pointer rested in the hot spot.
    Spot,
    /// A shortcut: it has the keyboard.
    Keys,
    /// "Try it" in the settings: shown at the spot until the pointer has had a look.
    Try,
    /// Its own key (the Windows key, ⌘ Space…): beside the pointer, with the keyboard. An app's
    /// key opens it, Space searches, and moving the pointer away puts it away.
    Near,
}

impl How {
    fn name(self) -> &'static str {
        match self {
            How::Spot => "spot",
            How::Keys => "keys",
            How::Try => "try",
            How::Near => "center",
        }
    }
}

struct State {
    settings: SwitcherSettings,
    open: bool,
    how: How,
    /// Where the panel is (system units).
    panel: Rect,
    /// The spot it opened at ("center" for a shortcut) and the pointer then.
    at: String,
    anchor: (f64, f64),
    opened: Instant,
    /// The pointer has been over the panel since it opened.
    visited: bool,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Payload {
    gen: u64,
    how: &'static str,
    /// The spot it opened at ("top-left" …, or "center"): it grows out of there.
    at: String,
    items: Vec<SwitchItem>,
    /// Icons already known, by `icon_key`.
    icons: HashMap<String, String>,
    platform: &'static str,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);
static APP: Mutex<Option<AppHandle>> = Mutex::new(None);
static PAYLOAD: Mutex<Option<Payload>> = Mutex::new(None);
static ICONS: Mutex<Option<HashMap<String, Option<String>>>> = Mutex::new(None);
static GEN: AtomicU64 = AtomicU64::new(0);
static READY: AtomicU64 = AtomicU64::new(0);
static BUILDING: AtomicBool = AtomicBool::new(false);
static OPENING: AtomicBool = AtomicBool::new(false);

const PLATFORM: &str = if cfg!(target_os = "macos") { "mac" } else if cfg!(target_os = "linux") { "linux" } else { "windows" };

/// The key that brings it up beside the pointer, and the key it swallowed going down (its
/// way up, and its repeats, are swallowed too).
static SUMMON: Mutex<geo::Summon> = Mutex::new(geo::Summon::Off);
static SUMMON_DOWN: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

fn set_summon(s: &SwitcherSettings) {
    let k = geo::summon_of(&s.summon, cfg!(target_os = "macos"));
    if let Ok(mut g) = SUMMON.lock() {
        if *g != k {
            crate::log(&format!("switch: its own key is now {:?} ({})", k, s.summon));
        }
        *g = k;
    }
    #[cfg(any(windows, target_os = "linux"))]
    crate::hook::WIN_PAW.store(k == geo::Summon::LoneWin, Ordering::SeqCst);
}

/// From the keyboard hooks: is this key the switcher's own (see `set_summon`)? `held`: the
/// modifiers held (the hooks' left/right bits). Swallowed when it is.
pub fn summon_key(vk: u8, down: bool, held: impl FnOnce() -> u8) -> bool {
    let want = SUMMON.lock().map(|g| *g).unwrap_or(geo::Summon::Off);
    let geo::Summon::Combo { mods, vk: key } = want else { return false };
    if vk != key {
        return false;
    }
    if !down {
        return SUMMON_DOWN.swap(0, Ordering::SeqCst) == vk;
    }
    if SUMMON_DOWN.load(Ordering::SeqCst) == vk {
        return true; // held down: its repeats
    }
    if geo::families(held()) != mods {
        return false;
    }
    SUMMON_DOWN.store(vk, Ordering::SeqCst);
    summon();
    true
}

/// The Windows key on its own (from the keyboard hook), when that's the switcher's key.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn from_win_key() {
    summon();
}

/// Cat Spot in the middle, as its key opens it (the welcome's "Try Cat Spot").
#[tauri::command]
pub fn spot_show() {
    show_near();
}

/// Up beside the pointer if it isn't out already (never puts it away).
pub fn show_near() {
    let Some(app) = app_handle() else { return };
    spawn!(move || {
        if !with(|s| s.open).unwrap_or(false) {
            open(&app, How::Near);
        }
    });
}

/// Its own key: up beside the pointer, or away again if it's out.
fn summon() {
    let Some(app) = app_handle() else { return };
    spawn!(move || {
        if with(|s| s.open).unwrap_or(false) {
            hide_panel();
            return;
        }
        open(&app, How::Near);
    });
}

fn app_handle() -> Option<AppHandle> {
    APP.lock().ok()?.clone()
}

fn with<R>(f: impl FnOnce(&mut State) -> R) -> Option<R> {
    let mut g = STATE.lock().ok()?;
    g.as_mut().map(f)
}

/// A click on an icon in Cat Key's Alt+Tab row (Windows).
#[tauri::command]
pub fn alttab_pick(index: usize) {
    #[cfg(windows)]
    crate::alttab::pick(index);
    #[cfg(not(windows))]
    let _ = index;
}

/// An item's icon, from the switcher's own store or read now (for the Alt+Tab row).
#[cfg(windows)]
pub fn icon_now(it: &SwitchItem) -> (String, Option<String>) {
    let key = icon_key(it);
    if let Some(got) = ICONS.lock().ok().and_then(|g| g.as_ref().and_then(|m| m.get(&key).cloned())) {
        return (key, got);
    }
    let icon = if it.path.is_empty() {
        crate::win::window_icon(&it.id)
    } else if it.path.starts_with("shell:") {
        crate::win::thumbnail(&it.path, 64)
    } else {
        crate::win::icon_data_url(&it.path)
    };
    if let Ok(mut g) = ICONS.lock() {
        g.get_or_insert_with(HashMap::new).insert(key.clone(), icon.clone());
    }
    (key, icon)
}

/// An item's icon if the store has it already.
#[cfg(windows)]
pub fn icon_known(it: &SwitchItem) -> (String, Option<String>) {
    let key = icon_key(it);
    let got = ICONS.lock().ok().and_then(|g| g.as_ref().and_then(|m| m.get(&key).cloned())).flatten();
    (key, got)
}

fn icon_key(it: &SwitchItem) -> String {
    if it.path.is_empty() {
        format!("w:{}", it.id)
    } else {
        it.path.to_lowercase()
    }
}

/// The middle of the screen's free area, at the summoned panel's size (never bigger than
/// the screen leaves room for).
fn center_rect(work: Rect, k: f64) -> Rect {
    let (sx, top, bottom) = (CENTER_PAD.0 * k, CENTER_PAD.1 * k, CENTER_PAD.2 * k);
    let w = (CENTER_W * k).min(work.w - 40.0 * k);
    let h = (CENTER_H * k).min(work.h - 40.0 * k);
    // The panel itself in the very middle; the window reaches past it by the room above.
    let (px, py) = (work.x + (work.w - w) / 2.0, work.y + (work.h - h) / 2.0);
    Rect::new((px - sx).round(), (py - top).round(), (w + 2.0 * sx).round(), (h + top + bottom).round())
}

/// The panel's height in points: a row per window, and the search box when it has the keys.
fn height_for(rows: usize, how: How) -> f64 {
    let search = if matches!(how, How::Keys | How::Near) { SEARCH } else { 0.0 };
    // Beside the pointer it has room for what a search finds, however few windows are open.
    let rows = if how == How::Near { rows.max(7) } else { rows };
    geo::panel_height(rows, HEAD + search, ROW, FOOT, MAX_H)
}

// ------------------------------------------------------------------ start, settings, window

/// Called once at start-up.
pub fn start(app: &AppHandle, s: &SwitcherSettings) {
    *APP.lock().unwrap() = Some(app.clone());
    *STATE.lock().unwrap() = Some(State {
        settings: s.clone(),
        open: false,
        how: How::Spot,
        panel: Rect::new(0.0, 0.0, 0.0, 0.0),
        at: String::new(),
        anchor: (0.0, 0.0),
        opened: Instant::now(),
        visited: false,
    });
    set_summon(s);
    if s.on || geo::summon_of(&s.summon, cfg!(target_os = "macos")) != geo::Summon::Off {
        prepare(app);
    }
    place_bow_later();
    std::thread::Builder::new().name("catkey-switch".into()).spawn(watch).ok();
    #[cfg(windows)]
    crate::alttab::start(app, s.alt_tab, s.alt_tab_peek, s.alt_tab_glass);
    #[cfg(windows)]
    crate::trackpad::set_on(s.alt_tab && s.alt_tab_swipe);
}

/// Settings changed in the main window.
pub fn set_settings(s: &SwitcherSettings) {
    let turned_on = with(|st| {
        let was = st.settings.on;
        st.settings = s.clone();
        s.on && !was
    })
    .unwrap_or(false);
    set_summon(s);
    if turned_on {
        if let Some(app) = app_handle() {
            prepare(&app);
        }
    }
    place_bow_later();
    #[cfg(windows)]
    crate::alttab::set_on(s.alt_tab, s.alt_tab_peek, s.alt_tab_glass);
    #[cfg(windows)]
    crate::trackpad::set_on(s.alt_tab && s.alt_tab_swipe);
}

/// Make the window ahead of time, so the first pop-up is as quick as the rest.
fn prepare(app: &AppHandle) {
    let app = app.clone();
    spawn!(move || {
        build(&app);
    });
}

fn build(app: &AppHandle) -> Option<WebviewWindow> {
    if let Some(w) = app.get_webview_window("switch") {
        return Some(w);
    }
    if BUILDING.swap(true, Ordering::SeqCst) {
        // Someone else is making it: wait for them.
        for _ in 0..80 {
            std::thread::sleep(Duration::from_millis(50));
            if let Some(w) = app.get_webview_window("switch") {
                return Some(w);
            }
        }
        return None;
    }
    let b = WebviewWindowBuilder::new(app, "switch", WebviewUrl::App("switch.html".into()))
        .additional_browser_args(crate::WEB_ARGS)
        .title("Switch")
        .inner_size(W, 300.0)
        .decorations(false)
        .see_through()
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .focused(false)
        .visible(false);
    #[cfg(windows)]
    let b = b.disable_drag_drop_handler();
    // The first click on the panel picks a window (it doesn't just wake Cat Key up).
    #[cfg(target_os = "macos")]
    let b = b.accept_first_mouse(true);
    let made = b.build();
    BUILDING.store(false, Ordering::SeqCst);
    let w = made.map_err(|e| crate::log(&format!("switch window: {e}"))).ok()?;
    #[cfg(windows)]
    crate::dock_drop::tool_window(&w);
    #[cfg(target_os = "macos")]
    let _ = w.set_visible_on_all_workspaces(true);
    w.on_window_event(|e| {
        // Opened with a shortcut: clicking anywhere else puts it away.
        if let tauri::WindowEvent::Focused(false) = e {
            spawn!(|| {
                std::thread::sleep(Duration::from_millis(150));
                let keys = with(|s| s.open && matches!(s.how, How::Keys | How::Near)).unwrap_or(false);
                let focused = app_handle()
                    .and_then(|a| a.get_webview_window("switch"))
                    .and_then(|w| w.is_focused().ok())
                    .unwrap_or(false);
                if keys && !focused {
                    hide_panel();
                }
            });
        }
    });
    // Let the page load before the first list arrives.
    std::thread::sleep(Duration::from_millis(350));
    crate::log("switch: window ready");
    Some(w)
}

fn set_rect(w: &WebviewWindow, r: Rect) {
    #[cfg(windows)]
    {
        // Move first, so the size is taken on the screen it ends up on.
        let pos = tauri::PhysicalPosition::new(r.x.round() as i32, r.y.round() as i32);
        let _ = w.set_position(pos);
        let _ = w.set_size(tauri::PhysicalSize::new(r.w.round() as u32, r.h.round() as u32));
        let _ = w.set_position(pos);
    }
    #[cfg(not(windows))]
    {
        // Sized first: a Mac keeps a window's bottom-left corner where it is when it's resized,
        // so sizing after moving left the bottom paws hanging above the screen's edge.
        let _ = w.set_size(tauri::LogicalSize::new(r.w, r.h));
        let _ = w.set_position(tauri::LogicalPosition::new(r.x, r.y));
    }
}

fn show(w: &WebviewWindow, focus: bool) {
    #[cfg(windows)]
    {
        if focus {
            let _ = w.show();
            let _ = w.set_focus();
        } else {
            crate::coach::show_quietly(w);
        }
    }
    #[cfg(not(windows))]
    {
        let _ = w.show();
        if focus {
            let _ = w.set_focus();
        }
    }
}

/// The part of the screen free of the taskbar (Windows) or the menu bar and Dock (Mac).
fn work_area(app: &AppHandle, scr: &Screen, px: f64, py: f64) -> Rect {
    #[cfg(windows)]
    {
        let _ = (app, px, py);
        scr.work
    }
    #[cfg(not(windows))]
    {
        if let Ok(mons) = app.available_monitors() {
            for m in mons {
                let k = m.scale_factor().max(0.5);
                let (p, s) = (m.position(), m.size());
                let full = Rect::new(p.x as f64 / k, p.y as f64 / k, s.width as f64 / k, s.height as f64 / k);
                if full.contains(px, py) {
                    let wa = m.work_area();
                    let mut r = Rect::new(
                        wa.position.x as f64 / k,
                        wa.position.y as f64 / k,
                        wa.size.width as f64 / k,
                        wa.size.height as f64 / k,
                    );
                    // The Cat Dock on the main screen: the switcher opens clear of it.
                    #[cfg(target_os = "macos")]
                    if full.x == 0.0 && full.y == 0.0 {
                        if let Some((edge, room)) = crate::appdock::room_now() {
                            match edge.as_str() {
                                "left" => {
                                    let cut = (full.x + room - r.x).max(0.0);
                                    r = Rect::new(r.x + cut, r.y, r.w - cut, r.h);
                                }
                                "right" => r = Rect::new(r.x, r.y, r.w.min(full.right() - room - r.x), r.h),
                                _ => r = Rect::new(r.x, r.y, r.w, r.h.min(full.bottom() - room - r.y)),
                            }
                        }
                    }
                    return r;
                }
            }
        }
        // No monitor said: keep clear of the menu bar.
        let f = scr.work;
        Rect::new(f.x, f.y + 25.0, f.w, f.h - 25.0)
    }
}

// ------------------------------------------------------------------ open and close

/// Open it (from any thread but the main one: it waits a moment for the page).
fn open(app: &AppHandle, how: How) {
    if OPENING.swap(true, Ordering::SeqCst) {
        return;
    }
    open_inner(app, how);
    OPENING.store(false, Ordering::SeqCst);
}

fn open_inner(app: &AppHandle, how: How) {
    let t0 = Instant::now();
    let Some(spot) = with(|s| s.settings.spot.clone()) else { return };
    let Some((px, py)) = crate::win::pointer() else { return };
    let Some(scr) = crate::win::screen_at(px, py) else { return };
    let spots = geo::spot_list(&spot);
    // It grows out of the spot the pointer rested in (with several, the one it was in).
    let hit = HIT.lock().ok().and_then(|h| h.clone()).filter(|h| spots.contains(&h.as_str()));
    let at = match (how, spots.first()) {
        (How::Near, _) => String::new(),
        (How::Keys, _) | (_, None) => "center".to_string(),
        (How::Spot, Some(first)) => hit.unwrap_or_else(|| first.to_string()),
        (_, Some(first)) => first.to_string(),
    };
    let work = work_area(app, &scr, px, py);
    let items = crate::spotkeys::annotate(app, crate::appdock::with_pins(with_own(crate::win::switch_windows())));
    let k = scr.scale;
    let h = height_for(items.len(), how) * k;
    let (rect, at) = if how == How::Near {
        (center_rect(work, k), "center".to_string())
    } else {
        (geo::panel_rect(&at, work, px, py, W * k, h, GAP * k), at)
    };
    let gen = GEN.fetch_add(1, Ordering::SeqCst) + 1;
    let (icons, missing) = known_icons(&items);
    let payload = Payload { gen, how: how.name(), at: at.clone(), items, icons, platform: PLATFORM };
    if let Ok(mut p) = PAYLOAD.lock() {
        *p = Some(payload.clone());
    }
    with(|s| {
        s.open = true;
        s.how = how;
        s.panel = rect;
        s.at = at.clone();
        s.anchor = (px, py);
        s.opened = Instant::now();
        s.visited = false;
    });
    let Some(w) = build(app) else {
        with(|s| s.open = false);
        return;
    };
    set_rect(&w, rect);
    let _ = w.emit("ck://switch-open", payload);
    // Wait for the page to draw the new list, so the last one never flashes up. Beside the
    // pointer it has to be quick (the last one went with a fade, so nothing old shows).
    let t = Instant::now();
    let wait = Duration::from_millis(if how == How::Near { 60 } else { 180 });
    while READY.load(Ordering::SeqCst) < gen && t.elapsed() < wait {
        std::thread::sleep(Duration::from_millis(4));
    }
    if !with(|s| s.open).unwrap_or(false) || GEN.load(Ordering::SeqCst) != gen {
        return;
    }
    show(&w, matches!(how, How::Keys | How::Near));
    // Open under the pointer (not with the keyboard): the number keys go to it.
    NUMBERS.store(!matches!(how, How::Keys | How::Near), Ordering::SeqCst);
    if how == How::Near {
        crate::log(&format!("switch: up in the middle of the screen ({} ms)", t0.elapsed().as_millis()));
        // Its own key was the Windows key: Windows must not think it's still held (the next
        // key typed into the panel would be Win + that key).
        #[cfg(windows)]
        spawn!(|| {
            for ms in [40, 260] {
                std::thread::sleep(Duration::from_millis(ms));
                crate::hook::unstick_win();
            }
        });
    }
    if !missing.is_empty() {
        fetch_icons(missing);
    }
}

/// The list again in a moment (a key set or taken off shows on its app).
pub fn refresh_soon() {
    spawn!(|| {
        std::thread::sleep(Duration::from_millis(120));
        refresh();
    });
}

/// The list again (after closing a window), keeping the panel where it is.
fn refresh() {
    let Some(app) = app_handle() else { return };
    let Some((open, how, at, (px, py), panel)) = with(|s| (s.open, s.how, s.at.clone(), s.anchor, s.panel)) else { return };
    if !open {
        return;
    }
    let Some(scr) = crate::win::screen_at(panel.x + 1.0, panel.y + 1.0) else { return };
    let work = work_area(&app, &scr, px, py);
    let items = crate::spotkeys::annotate(&app, crate::appdock::with_pins(with_own(crate::win::switch_windows())));
    let k = scr.scale;
    let h = height_for(items.len(), how) * k;
    let rect = if how == How::Near { center_rect(work, k) } else { geo::panel_rect(&at, work, px, py, W * k, h, GAP * k) };
    let (icons, missing) = known_icons(&items);
    let gen = GEN.load(Ordering::SeqCst);
    let payload = Payload { gen, how: how.name(), at, items, icons, platform: PLATFORM };
    if let Ok(mut p) = PAYLOAD.lock() {
        *p = Some(payload.clone());
    }
    with(|s| s.panel = rect);
    if let Some(w) = app.get_webview_window("switch") {
        let _ = w.emit("ck://switch-items", payload);
        std::thread::sleep(Duration::from_millis(30));
        set_rect(&w, rect);
    }
    if !missing.is_empty() {
        fetch_icons(missing);
    }
}

/// The switcher is open under the pointer: a number key (1–9, 0 for 10) goes to the app with
/// that number, and the key goes no further.
pub static NUMBERS: AtomicBool = AtomicBool::new(false);

/// The keys the switcher's apps have right now ("1"…"0", "A"…"Z"), as their key codes.
static LIVE_KEYS: Mutex<Vec<u8>> = Mutex::new(Vec::new());
/// Asking for an app's own key: the next letter or number pressed is its.
static CAPTURE: AtomicBool = AtomicBool::new(false);
/// A key swallowed going down: its way up is swallowed too.
static SWALLOWED: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// A letter or number key's name ("7", "K"), number pad too.
fn key_label(vk: u8) -> Option<char> {
    match vk {
        0x30..=0x39 => Some(vk as char),
        0x60..=0x69 => Some((b'0' + vk - 0x60) as char),
        0x41..=0x5A => Some(vk as char),
        _ => None,
    }
}

/// The page says which keys its apps have (only those are Cat Key's while it's out).
/// What Cat Spot needs from the settings: your keys, what's hidden, and the Cat Taskbar's pins
/// in their order (the automatic numbers follow it).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpotNow {
    keys: std::collections::BTreeMap<String, catkey_core::config::SpotKey>,
    hidden: Vec<String>,
    pins: Vec<String>,
}

#[tauri::command]
pub fn spot_settings(app: AppHandle) -> SpotNow {
    let state = app.state::<crate::app::AppState>();
    let c = state.config.lock().unwrap();
    SpotNow {
        keys: c.settings.cat_spot.keys.clone(),
        hidden: c.settings.cat_spot.hidden.clone(),
        pins: c.settings.app_dock.pinned.iter().map(|p| p.path.to_lowercase()).collect(),
    }
}

/// Keys that Cat Spot's own window kept before 2.25.11: they join the settings where they fill a
/// gap. (Up to 2.25.12 this took the page's whole copy of your keys and saved it over the settings, so
/// a copy from before a change elsewhere could undo it. Keys are set one at a time now: spot_set_key.)
#[tauri::command]
pub fn spot_save_keys(app: AppHandle, keys: std::collections::BTreeMap<String, catkey_core::config::SpotKey>) -> Result<(), String> {
    crate::spotkeys::import(&app, keys);
    Ok(())
}

#[tauri::command]
pub fn switch_keys_live(keys: Vec<String>) {
    let codes: Vec<u8> = keys
        .iter()
        .filter_map(|k| k.trim().chars().next())
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_uppercase() as u8)
        .collect();
    if let Ok(mut l) = LIVE_KEYS.lock() {
        *l = codes;
    }
}

/// The page is asking for an app's own key (or stopped asking).
#[tauri::command]
pub fn switch_capture_key(on: bool) {
    CAPTURE.store(on, Ordering::SeqCst);
}

fn tell_switch(event: &'static str, what: String) {
    spawn!(move || {
        if let Some(w) = app_handle().and_then(|a| a.get_webview_window("switch")) {
            let _ = w.emit_to("switch", event, what);
        }
    });
}

/// Is the switcher listening to the keyboard (or owes a key its way up)?
pub fn keys_busy() -> bool {
    NUMBERS.load(Ordering::Relaxed) || SWALLOWED.load(Ordering::Relaxed) != 0
}

/// From the keyboard hooks: is this key the switcher's? (`mods`: a modifier is held.)
pub fn number_key(vk: u8, down: bool, mods: bool) -> bool {
    if !down && vk != 0 && SWALLOWED.load(Ordering::SeqCst) == vk {
        SWALLOWED.store(0, Ordering::SeqCst);
        return true;
    }
    if !NUMBERS.load(Ordering::SeqCst) {
        return false;
    }
    // Asking for an app's own key: the next key is the answer (only letters and numbers do).
    if CAPTURE.load(Ordering::SeqCst) {
        // Modifiers alone go by.
        if matches!(vk, 0x10..=0x12 | 0x14 | 0x5B | 0x5C | 0xA0..=0xA5) {
            return false;
        }
        if down {
            CAPTURE.store(false, Ordering::SeqCst);
            SWALLOWED.store(vk, Ordering::SeqCst);
            let what = match (vk, key_label(vk)) {
                (_, Some(c)) if !mods => c.to_string(),
                (0x1B, _) => "Escape".into(),
                (0x08, _) | (0x2E, _) => "Backspace".into(),
                _ => "other".into(),
            };
            tell_switch("ck://switch-capture", what);
        }
        return true;
    }
    if mods {
        return false;
    }
    let Some(c) = key_label(vk) else { return false };
    let mine = LIVE_KEYS.lock().map(|l| l.contains(&(c as u8))).unwrap_or(false);
    if !mine {
        return false;
    }
    if down {
        SWALLOWED.store(vk, Ordering::SeqCst);
        tell_switch("ck://switch-number", c.to_string());
    }
    true
}

fn hide_panel() {
    NUMBERS.store(false, Ordering::SeqCst);
    CAPTURE.store(false, Ordering::SeqCst);
    let Some(app) = app_handle() else { return };
    let was = with(|s| std::mem::replace(&mut s.open, false)).unwrap_or(false);
    if !was {
        return;
    }
    let Some(w) = app.get_webview_window("switch") else { return };
    let _ = w.emit("ck://switch-close", ());
    spawn!(move || {
        // Let it fade, unless it opened again meanwhile.
        std::thread::sleep(Duration::from_millis(120));
        if !with(|s| s.open).unwrap_or(false) {
            crate::shape::hide(&w);
        }
    });
}

/// From a shortcut (`catkey://switch`): open it with the keyboard, or put it away.
pub fn from_shortcut() {
    let Some(app) = app_handle() else { return };
    if with(|s| s.open).unwrap_or(false) {
        hide_panel();
        return;
    }
    spawn!(move || open(&app, How::Keys));
}

// ------------------------------------------------------------------ icons

fn known_icons(items: &[SwitchItem]) -> (HashMap<String, String>, Vec<(String, String, String)>) {
    let mut known = HashMap::new();
    let mut missing = Vec::new();
    let g = ICONS.lock().ok();
    let cache = g.as_ref().and_then(|g| g.as_ref());
    for it in items {
        let key = icon_key(it);
        match cache.and_then(|c| c.get(&key)) {
            Some(Some(url)) => {
                known.insert(key, url.clone());
            }
            Some(None) => {}
            None => {
                if !missing.iter().any(|(k, _, _)| *k == key) {
                    missing.push((key, it.path.clone(), it.id.clone()));
                }
            }
        }
    }
    (known, missing)
}

fn fetch_icons(missing: Vec<(String, String, String)>) {
    spawn!(move || {
        let mut got = HashMap::new();
        for (key, path, id) in missing {
            #[cfg(windows)]
            let icon = if path.starts_with("catkey:") {
                own_icon(&path)
            } else if path.is_empty() {
                crate::win::window_icon(&id)
            } else if path.starts_with("shell:") {
                crate::win::thumbnail(&path, 64)
            } else {
                crate::win::icon_data_url(&path)
            };
            #[cfg(not(windows))]
            let icon = if path.starts_with("catkey:") {
                own_icon(&path)
            } else if path.is_empty() {
                crate::win::window_icon(&id)
            } else {
                crate::win::icon_data_url(&path)
            };
            if let Ok(mut g) = ICONS.lock() {
                let m = g.get_or_insert_with(HashMap::new);
                if m.len() > 600 {
                    m.clear();
                }
                m.insert(key.clone(), icon.clone());
            }
            if let Some(url) = icon {
                got.insert(key, url);
            }
        }
        if got.is_empty() {
            return;
        }
        if let Ok(mut p) = PAYLOAD.lock() {
            if let Some(p) = p.as_mut() {
                p.icons.extend(got.clone());
            }
        }
        if let Some(w) = app_handle().and_then(|a| a.get_webview_window("switch")) {
            let _ = w.emit("ck://switch-icons", got);
        }
    });
}

// ------------------------------------------------------------------ the pointer watcher

fn watch() {
    let mut dwell = Dwell::default();
    let mut wait: u64 = 45;
    let mut away: Option<Instant> = None;
    let t0 = Instant::now();
    loop {
        let Some((s, is_open, how, panel, opened, visited, _anchor)) =
            with(|st| (st.settings.clone(), st.open, st.how, st.panel, st.opened, st.visited, st.anchor))
        else {
            std::thread::sleep(Duration::from_millis(500));
            continue;
        };
        if !s.on && !(is_open && how != How::Keys) {
            // Nothing to watch: look again now and then, in case it gets turned on.
            dwell = Dwell::default();
            std::thread::sleep(Duration::from_millis(400));
            continue;
        }
        std::thread::sleep(Duration::from_millis(if is_open { 30 } else { wait }));
        let Some((px, py)) = crate::win::pointer() else { continue };
        let Some(scr) = crate::win::screen_at(px, py) else { continue };
        let k = scr.scale.max(1.0);
        // The spots (and the paws peeking in) are all at the screen's edges: far from them the
        // pointer needs a moment to get there, so it's looked at less often.
        let f = scr.full;
        let edge = (px - f.x).min(f.right() - px).min(py - f.y).min(f.bottom() - py) / k;
        wait = if edge < 80.0 { 45 } else if edge < 240.0 { 80 } else { 130 };
        let on_bow = if s.bow { BOW.lock().ok().and_then(|b| b.iter().find(|(r, _, _)| r.contains(px, py)).map(|(_, _, sp)| sp.clone())) } else { None };
        let hit = geo::spot_at(&s.spot, scr.full, px, py, 2.0 * k).map(str::to_string).or(on_bow);
        let hot = s.on && hit.is_some();
        // The paw at that spot bows (shows its toe beans) while the pointer rests there, and
        // while the switcher it opened is out.
        if s.bow {
            let spot = if hot { hit.clone() } else if is_open && how == How::Spot { HIT.lock().ok().and_then(|g| g.clone()) } else { None };
            let idx = spot.and_then(|sp| BOW.lock().ok().and_then(|b| b.iter().position(|(_, _, x)| *x == sp)));
            bow_hover(idx);
        }
        if let (Some(h), false) = (hit, is_open) {
            if let Ok(mut g) = HIT.lock() {
                *g = Some(h);
            }
        }
        if !is_open && t0.elapsed().as_millis() as u64 / 2000 != BOW_TICK.load(Ordering::Relaxed) {
            // Now and then: keep the bow where the screen's edge is (and out of games' way).
            BOW_TICK.store(t0.elapsed().as_millis() as u64 / 2000, Ordering::Relaxed);
            place_bow_later();
        }
        if is_open {
            if hot {
                dwell.spend();
            }
            if how == How::Keys {
                continue;
            }
            // Brought up by its own key, in the middle: it stays until Esc, a click somewhere
            // else (the focus going) or its key again; the pointer moving doesn't matter.
            if how == How::Near {
                continue;
            }
            let over = panel.grow(SLACK * k).contains(px, py);
            if over && !visited {
                with(|st| st.visited = true);
            }
            // "Try it": wait a few seconds for the pointer to come and have a look.
            let waiting = how == How::Try && !visited && opened.elapsed() < Duration::from_millis(4000);
            if geo::still_there(panel, SLACK * k, hot && how == How::Spot, px, py) || waiting {
                away = None;
            } else if away.get_or_insert_with(Instant::now).elapsed() >= Duration::from_millis(280) {
                away = None;
                hide_panel();
            }
            continue;
        }
        away = None;
        let now = t0.elapsed().as_millis() as u64;
        let down = hot && crate::win::mouse_down();
        if dwell.step(hot, down, now, s.delay_ms as u64) {
            // Out of the way of games and films.
            #[cfg(windows)]
            if unsafe { crate::coach::full_screen_app() } {
                continue;
            }
            if let Some(app) = app_handle() {
                open(&app, How::Spot);
            }
        }
    }
}

// ------------------------------------------------------------------ the cat bow

/// Where the bows are (system units): each one's rectangle, the edge it peeks from and its
/// spot. The first is the window "bow", the others "bow-1", "bow-2"…
static BOW: Mutex<Vec<(Rect, &'static str, String)>> = Mutex::new(Vec::new());
/// The spot the pointer last rested in (with several spots, the panel grows out of it).
static HIT: Mutex<Option<String>> = Mutex::new(None);
static BOW_TICK: AtomicU64 = AtomicU64::new(0);
static BOW_BUSY: AtomicBool = AtomicBool::new(false);

fn bow_label(i: usize) -> String {
    if i == 0 {
        "bow".into()
    } else {
        format!("bow-{i}")
    }
}

/// The bow's rectangle for `spot` on screen `full` (k = pixels per point), and its edge.
fn bow_rect(spot: &str, full: Rect, k: f64) -> Option<(Rect, &'static str)> {
    let (long, short) = (60.0 * k, 46.0 * k);
    let (x0, y0, x1, y1) = (full.x, full.y, full.right(), full.bottom());
    let (cx, cy) = (full.x + full.w / 2.0, full.y + full.h / 2.0);
    Some(match spot {
        "top" => (Rect::new(cx - long / 2.0, y0, long, short), "top"),
        "top-left" => (Rect::new(x0 + 6.0 * k, y0, long, short), "top"),
        "top-right" => (Rect::new(x1 - long - 6.0 * k, y0, long, short), "top"),
        "bottom-left" => (Rect::new(x0 + 6.0 * k, y1 - short, long, short), "bottom"),
        "bottom-right" => (Rect::new(x1 - long - 6.0 * k, y1 - short, long, short), "bottom"),
        "left" => (Rect::new(x0, cy - long / 2.0, short, long), "left"),
        "right" => (Rect::new(x1 - short, cy - long / 2.0, short, long), "right"),
        _ => return None,
    })
}

fn place_bow_later() {
    if BOW_BUSY.swap(true, Ordering::SeqCst) {
        return;
    }
    spawn!(|| {
        place_bow();
        BOW_BUSY.store(false, Ordering::SeqCst);
    });
}

/// Show a bow at each spot (on the main screen), or put them away.
fn place_bow() {
    let Some(app) = app_handle() else { return };
    let Some(s) = with(|st| st.settings.clone()) else { return };
    #[cfg(windows)]
    let hidden_by_game = unsafe { crate::coach::full_screen_app() };
    #[cfg(not(windows))]
    let hidden_by_game = false;
    let want = s.on && s.bow && !hidden_by_game;
    let scr = crate::win::screen_at(1.0, 1.0);
    let wanted: Vec<(Rect, &'static str, String)> = if want {
        geo::spot_list(&s.spot)
            .into_iter()
            .filter_map(|sp| scr.and_then(|scr| bow_rect(sp, scr.full, scr.scale.max(1.0))).map(|(r, e)| (r, e, sp.to_string())))
            .collect()
    } else {
        Vec::new()
    };
    let before = BOW.lock().map(|b| b.clone()).unwrap_or_default();
    if let Ok(mut b) = BOW.lock() {
        *b = wanted.clone();
    }
    // Bows no longer wanted go away.
    for i in wanted.len()..before.len().max(wanted.len()).max(8) {
        if let Some(w) = app.get_webview_window(&bow_label(i)) {
            if w.is_visible().unwrap_or(false) {
                crate::shape::hide(&w);
            }
        }
    }
    for (i, (rect, edge, _)) in wanted.iter().enumerate() {
        let label = bow_label(i);
        let same = before.get(i).map(|(r, e, _)| r == rect && e == edge).unwrap_or(false);
        let w = match app.get_webview_window(&label) {
            Some(w) => w,
            None => {
                let b = WebviewWindowBuilder::new(&app, &label, WebviewUrl::App("bow.html".into()))
        .additional_browser_args(crate::WEB_ARGS)
                    .title("Cat bow")
                    .inner_size(64.0, 34.0)
                    .decorations(false)
                    .see_through()
                    .shadow(false)
                    .always_on_top(true)
                    .skip_taskbar(true)
                    .resizable(false)
                    .focused(false)
                    .visible(false);
                #[cfg(windows)]
                let b = b.disable_drag_drop_handler();
                let Ok(w) = b.build().map_err(|e| crate::log(&format!("bow window: {e}"))) else { continue };
                #[cfg(windows)]
                crate::dock_drop::tool_window(&w);
                #[cfg(target_os = "macos")]
                let _ = w.set_visible_on_all_workspaces(true);
                std::thread::sleep(Duration::from_millis(300));
                w
            }
        };
        if !same || !w.is_visible().unwrap_or(false) {
            set_rect(&w, *rect);
            let _ = w.emit("ck://bow", *edge);
            show(&w, false);
            #[cfg(windows)]
            crate::dock_drop::keep_tool_window(&w);
            if !same {
                crate::log(&format!("switcher: the {label} paw at {} ({:.0},{:.0} {:.0}x{:.0})", wanted[i].2, rect.x, rect.y, rect.w, rect.h));
            }
        } else {
            // Out where it should be? (Something moved it, or Windows put it back somewhere else
            // after the screen changed: then it's set right again.)
            #[cfg(windows)]
            if let (Ok(p), Ok(sz)) = (w.outer_position(), w.outer_size()) {
                let off = (p.x as f64 - rect.x).abs() > 2.0 || (p.y as f64 - rect.y).abs() > 2.0 || (sz.width as f64 - rect.w).abs() > 2.0 || (sz.height as f64 - rect.h).abs() > 2.0;
                if off {
                    crate::log(&format!("switcher: the {label} paw had moved to {},{} {}x{}; putting it back", p.x, p.y, sz.width, sz.height));
                    set_rect(&w, *rect);
                }
            }
            keep_bow_alive(&w, &label);
        }
    }
}

/// Tell the paw under the pointer to bow, and the one that was to stand back up.
fn bow_hover(now: Option<usize>) {
    static LAST: Mutex<Option<usize>> = Mutex::new(None);
    let Ok(mut last) = LAST.lock() else { return };
    if *last == now {
        return;
    }
    let Some(app) = app_handle() else { return };
    if let Some(i) = *last {
        if let Some(w) = app.get_webview_window(&bow_label(i)) {
            let _ = w.emit_to(w.label(), "ck://bow-hover", false);
        }
    }
    if let Some(i) = now {
        if let Some(w) = app.get_webview_window(&bow_label(i)) {
            let _ = w.emit_to(w.label(), "ck://bow-hover", true);
        }
    }
    *last = now;
}

/// When each bow's page last answered (ms since the app started), by label.
static BOW_ALIVE: Mutex<Vec<(String, u64)>> = Mutex::new(Vec::new());

fn since_start_ms() -> u64 {
    static T0: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    T0.get_or_init(Instant::now).elapsed().as_millis() as u64
}

/// A bow's page says it's alive and drawn.
#[tauri::command]
pub fn bow_alive(window: tauri::WebviewWindow) {
    let label = window.label().to_string();
    let now = since_start_ms();
    if let Ok(mut a) = BOW_ALIVE.lock() {
        match a.iter_mut().find(|(l, _)| *l == label) {
            Some(e) => e.1 = now,
            None => a.push((label, now)),
        }
    }
}

/// A bow that's out: keep it over other always-on-top windows (Cat Key's own taskbar, a
/// video player), and ask its page now and then whether it's still drawing. A page that
/// stopped answering (its web view crashed or went blank after sleep) is made again.
fn keep_bow_alive(w: &WebviewWindow, label: &str) {
    // Never one of the apps in Alt+Tab or Task View.
    #[cfg(windows)]
    if crate::dock_drop::keep_tool_window(w) {
        crate::log(&format!("switcher: the {label} paw was showing in Alt+Tab; hidden from it again"));
    }
    #[cfg(windows)]
    if let Ok(h) = w.hwnd() {
        use windows_sys::Win32::UI::WindowsAndMessaging::{SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE};
        unsafe { SetWindowPos(h.0 as _, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE) };
    }
    let now = since_start_ms();
    let last = BOW_ALIVE.lock().ok().and_then(|a| a.iter().find(|(l, _)| l == label).map(|e| e.1));
    match last {
        // Asked a while ago and no answer since: make it again (the next round places it).
        Some(t) if now.saturating_sub(t) > 30_000 => {
            crate::log(&format!("switcher: the {label} paw stopped answering; making it again"));
            if let Ok(mut a) = BOW_ALIVE.lock() {
                a.retain(|(l, _)| l != label);
            }
            let _ = w.destroy();
        }
        None => {
            // First time: start counting from now.
            if let Ok(mut a) = BOW_ALIVE.lock() {
                a.push((label.to_string(), now));
            }
        }
        _ => {}
    }
    let _ = w.eval("window.__TAURI__ && window.__TAURI__.core.invoke('bow_alive')");
}

/// A bow's page asks which edge it is on.
#[tauri::command]
pub fn bow_edge(window: tauri::WebviewWindow) -> String {
    let label = window.label().to_string();
    let i = if label == "bow" { 0 } else { label.trim_start_matches("bow-").parse::<usize>().unwrap_or(0) };
    BOW.lock().ok().and_then(|b| b.get(i).map(|(_, e, _)| e.to_string())).unwrap_or_else(|| "top".into())
}

// ------------------------------------------------------------------ commands

/// The panel's header buttons: "desktop" (show the desktop) or "finder" (Cat Finder).
#[tauri::command]
pub fn switch_do(app: AppHandle, what: String) {
    hide_panel();
    match what.as_str() {
        #[cfg(windows)]
        "desktop" => crate::taskbar::chord(&[0x5B, 0x44]),
        // A Mac has no key for it by default: Mission Control's own "Show Desktop".
        #[cfg(target_os = "macos")]
        "desktop" => mac_show_desktop(),
        #[cfg(target_os = "linux")]
        "desktop" => crate::win::show_desktop(),
        "finder" => crate::finder::open(&app, None),
        // The computer's own file manager: File Explorer, the Mac's Finder, or Linux's own.
        "files" => {
            #[cfg(windows)]
            let _ = crate::win::launch("explorer.exe", "");
            #[cfg(target_os = "macos")]
            let _ = crate::win::launch("/System/Library/CoreServices/Finder.app", "");
            #[cfg(target_os = "linux")]
            let _ = crate::win::open_files();
        }
        _ => {}
    }
}

/// The Mac's "Show Desktop" (as the gesture does), from Mission Control itself; if that can't
/// be reached, every other app hides instead, which leaves the desktop in view too.
#[cfg(target_os = "macos")]
fn mac_show_desktop() {
    spawn!(|| {
        for mc in ["/System/Applications/Mission Control.app/Contents/MacOS/Mission Control", "/Applications/Mission Control.app/Contents/MacOS/Mission Control"] {
            if std::path::Path::new(mc).exists() && std::process::Command::new(mc).arg("1").spawn().is_ok() {
                return;
            }
        }
        let _ = std::process::Command::new("osascript")
            .args(["-e", "tell application \"System Events\" to set visible of every process whose visible is true and name is not \"Finder\" to false"])
            .spawn();
    });
}

/// Minimise a window from the panel (it stays open).
#[tauri::command]
pub fn switch_minimize(id: String) {
    #[cfg(windows)]
    if let Ok(h) = id.parse::<usize>() {
        use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindowAsync, SW_MINIMIZE};
        unsafe { ShowWindowAsync(h as _, SW_MINIMIZE) };
    }
    #[cfg(not(windows))]
    let _ = id;
    spawn!(|| {
        std::thread::sleep(Duration::from_millis(250));
        refresh();
    });
}

/// Pin an app to the Cat Taskbar from the panel, or take it off.
#[tauri::command(async)]
pub fn switch_pin(app: AppHandle, path: String, name: String, pin: bool) {
    crate::appdock::appdock_pin(app, path, name, pin, None);
    spawn!(|| {
        std::thread::sleep(Duration::from_millis(150));
        refresh();
    });
}

/// Open a pinned app that isn't open yet.
#[tauri::command(async)]
pub fn switch_open_pin(path: String) -> Result<(), String> {
    hide_panel();
    crate::appdock::open_pinned(&path)
}

/// The page (re)loaded: what to show.
#[tauri::command]
pub fn switch_state() -> Option<Payload> {
    PAYLOAD.lock().ok()?.clone()
}

/// The page drew list `gen`.
#[tauri::command]
pub fn switch_ready(gen: u64) {
    READY.fetch_max(gen, Ordering::SeqCst);
}

/// Jump to a window (or app).
#[tauri::command]
pub async fn switch_to(id: String, reopen: bool) -> bool {
    // Linux: Cat Spot goes first, so the desktop doesn't hand the keyboard back to the window
    // that was in front before it after the one asked for has come forward.
    #[cfg(target_os = "linux")]
    if !id.starts_with("catkey:") {
        hide_panel();
        std::thread::sleep(Duration::from_millis(90));
        return crate::win::switch_to(&id, reopen);
    }
    let ok = if id.starts_with("catkey:") { own_switch(&id, false) } else { crate::win::switch_to(&id, reopen) };
    hide_panel();
    ok
}

/// Close a window (Mac: quit the app), then show the list again.
#[tauri::command]
pub async fn switch_close_window(id: String) -> bool {
    let ok = if id.starts_with("catkey:") { own_switch(&id, true) } else { crate::win::switch_close(&id) };
    std::thread::sleep(Duration::from_millis(400));
    refresh();
    ok
}

#[tauri::command]
pub fn switch_hide() {
    hide_panel();
}

/// "Try it" in the settings: show it at the chosen spot.
#[tauri::command]
pub fn switch_try(app: AppHandle) {
    spawn!(move || open(&app, How::Try));
}

/// For the release check: put the panel away as a click outside would.
pub fn ci_close() {
    hide_panel();
}

/// For the start-up check: list the windows and open the panel once.
pub fn self_test(app: &AppHandle) {
    let n = crate::win::switch_windows().len();
    crate::log(&format!("switch: {n} windows to switch to"));
    let app = app.clone();
    spawn!(move || {
        open(&app, How::Try);
        let shown = app.get_webview_window("switch").and_then(|w| w.is_visible().ok()).unwrap_or(false);
        crate::log(&format!("switch: panel shown {shown}"));
    });
}

// ------------------------------------------------------------------ Cat Key's own apps

/// Cat Key's own windows that are apps in their own right (Cat Finder, CatGPT): label, the
/// path the switcher and the taskbar know them by, and their name.
const OWN: &[(&str, &str, &str)] = &[("finder", "catkey:finder", "Cat Finder"), ("catgpt-hub", "catkey:catgpt", "CatGPT")];

/// The ones open now, as the switcher lists windows (they can be switched to, closed and
/// pinned like any app's).
pub fn own_windows() -> Vec<SwitchItem> {
    let Some(app) = app_handle() else { return Vec::new() };
    let mut out = Vec::new();
    for &(label, path, name) in OWN {
        let Some(w) = app.get_webview_window(label) else { continue };
        #[cfg(windows)]
        let (shown, min, front) = {
            use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, IsIconic, IsWindowVisible};
            let Ok(h) = w.hwnd() else { continue };
            let hwnd = h.0 as windows_sys::Win32::Foundation::HWND;
            unsafe { (IsWindowVisible(hwnd) != 0, IsIconic(hwnd) != 0, GetForegroundWindow() == hwnd) }
        };
        #[cfg(not(windows))]
        let (shown, min, front) = (w.is_visible().unwrap_or(false), w.is_minimized().unwrap_or(false), w.is_focused().unwrap_or(false));
        if !shown && !min {
            continue;
        }
        out.push(SwitchItem {
            id: path.into(),
            title: name.into(),
            app: name.into(),
            exe: "catkey".into(),
            path: path.into(),
            front,
            min,
            can_close: true,
            pinned: false,
            closed: false,
            own: String::new(),
            own_id: String::new(),
        });
    }
    out
}

/// The system's windows with Cat Key's own apps among them: in front if one is, otherwise
/// just after the window in front (where a just-used window sits).
pub fn with_own(mut items: Vec<SwitchItem>) -> Vec<SwitchItem> {
    for it in own_windows() {
        let at = if it.front { 0 } else { items.len().min(1) };
        items.insert(at, it);
    }
    items
}

/// Bring one forward (or open it), or close it. `id` is its "catkey:…" path.
pub fn own_switch(id: &str, close: bool) -> bool {
    let Some(app) = app_handle() else { return false };
    let Some(&(label, _, _)) = OWN.iter().find(|o| o.1 == id) else { return false };
    if close {
        return app.get_webview_window(label).map(|w| w.close().is_ok()).unwrap_or(false);
    }
    match app.get_webview_window(label) {
        Some(w) => {
            let _ = w.unminimize();
            let _ = w.show();
            let _ = w.set_focus();
            #[cfg(windows)]
            if let Ok(h) = w.hwnd() {
                crate::win::switch_to(&(h.0 as usize).to_string(), false);
            }
            true
        }
        None => own_open(id.trim_start_matches("catkey:")).is_ok(),
    }
}

/// Open Cat Finder or CatGPT (a pinned one on the taskbar, a shortcut).
pub fn own_open(what: &str) -> Result<(), String> {
    let app = app_handle().ok_or("Cat Key isn't ready yet.")?;
    match what {
        "finder" => crate::finder::open(&app, None),
        "catgpt" => crate::term::open_hub(&app, None),
        _ => return Err("Unknown.".into()),
    }
    Ok(())
}

/// Their icons: drawn here, in Cat Key's look.
pub fn own_icon(path: &str) -> Option<String> {
    let glyph = match path {
        "catkey:finder" => r##"<circle cx="29" cy="29" r="11" fill="none" stroke="#FF8CC6" stroke-width="5"/><path d="M37 37l9 9" stroke="#FF8CC6" stroke-width="6" stroke-linecap="round"/><path d="M21 20l2-7 5 4M37 20l-2-7-5 4" fill="none" stroke="#FF8CC6" stroke-width="3" stroke-linejoin="round"/>"##,
        "catkey:catgpt" => r##"<path d="M32 12c1.6 8 4 10.4 12 12-8 1.6-10.4 4-12 12-1.6-8-4-10.4-12-12 8-1.6 10.4-4 12-12z" fill="#FF8CC6"/><path d="M46 36c.8 4 2 5.2 6 6-4 .8-5.2 2-6 6-.8-4-2-5.2-6-6 4-.8 5.2-2 6-6z" fill="#B79CFF"/>"##,
        _ => return None,
    };
    let svg = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><rect x="2" y="2" width="60" height="60" rx="16" fill="#17131A"/><rect x="2.5" y="2.5" width="59" height="59" rx="15.5" fill="none" stroke="#FF8CC6" stroke-opacity=".35"/>{glyph}</svg>"##);
    let enc: String = svg.bytes().map(|b| if b.is_ascii_alphanumeric() || b" -_.,:;=/()".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect();
    Some(format!("data:image/svg+xml,{enc}"))
}
