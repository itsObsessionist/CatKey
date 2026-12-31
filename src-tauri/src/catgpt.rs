//! CatGPT: show Claude or ChatGPT what's on your screen, fast.
//!
//! A shortcut opens a spinning wheel at the pointer: a screenshot, drawing on the screen,
//! a very light recording, a note, a file, the basket, and Claude or ChatGPT. What you make
//! goes into the basket (Cat Key's own folder, cleared with one button). Sending opens the
//! app (a new chat, the one that's open, or a recent one), puts everything in the message
//! box and stops there, so you can still pick the model or effort; or sends it right away.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use crate::shape::SeeThrough;

static APP: Mutex<Option<AppHandle>> = Mutex::new(None);
static ITEMS: Mutex<Vec<Item>> = Mutex::new(Vec::new());
static SEQ: AtomicU64 = AtomicU64::new(0);
static WHEEL_SEQ: AtomicU64 = AtomicU64::new(0);
static BUSY: AtomicBool = AtomicBool::new(false);
/// What was in front before the wheel or the canvas came up (to give it back).
static BEFORE: Mutex<Option<String>> = Mutex::new(None);
/// The background picture for the canvas (a screenshot), and the screen it covers.
static CANVAS_BG: Mutex<Option<(PathBuf, u32, u32)>> = Mutex::new(None);
/// Drawing on just a part of the screen: that part (CSS pixels in the canvas), which is all
/// that's kept.
static CANVAS_AREA: Mutex<Option<[f64; 4]>> = Mutex::new(None);

struct Rec {
    job: crate::cg::Recording,
    item: Item,
    started: Instant,
    /// Paused since then, and how long it has been paused in all before that.
    paused_at: Option<Instant>,
    paused_for: Duration,
    gen: u64,
}

impl Rec {
    /// How long it has really been recording (pauses left out).
    fn active(&self) -> Duration {
        let paused = self.paused_for + self.paused_at.map(|t| t.elapsed()).unwrap_or_default();
        self.started.elapsed().saturating_sub(paused)
    }
}
static RECORDING: Mutex<Option<Rec>> = Mutex::new(None);
static REC_GEN: AtomicU64 = AtomicU64::new(0);
static REC_STARTING: AtomicBool = AtomicBool::new(false);
/// When the last recording stopped: a click that comes just after (a second press of Stop)
/// mustn't start a new one.
static REC_STOPPED: Mutex<Option<Instant>> = Mutex::new(None);
/// The screen being recorded (its corner and size, physical pixels).
static REC_SCREEN: Mutex<Option<(PhysicalPosition<i32>, PhysicalSize<u32>, f64)>> = Mutex::new(None);
/// Drawing over a recording: 0 no, 1 drawing (the pen takes the pointer), 2 the drawing
/// stays on screen and clicks go through to your apps.
static ANNOTATE: AtomicU8 = AtomicU8::new(0);
/// The canvas is open on the live screen (see-through), not on a picture of it.
static LIVE: AtomicBool = AtomicBool::new(false);

pub fn annotating() -> bool {
    ANNOTATE.load(Ordering::SeqCst) != 0
}

/// The longest recording (it stops by itself after this).
const MAX_REC_SECS: u64 = 600;

#[derive(Clone, Serialize, Deserialize, Default, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct Item {
    pub id: String,
    /// "shot", "canvas", "rec", "note" or "file".
    pub kind: String,
    /// The file in CatGPT's folder (empty for a note).
    pub path: String,
    pub name: String,
    /// A note's words.
    pub text: String,
    /// A recording's stills (AI chats read pictures, not videos).
    pub frames: Vec<String>,
    pub bytes: u64,
    pub added: u64,
    pub w: u32,
    pub h: u32,
    pub secs: f64,
    /// Already sent once (the basket sends the new things by default).
    pub sent: bool,
}

fn app() -> Option<AppHandle> {
    APP.lock().ok()?.clone()
}

pub fn dir() -> PathBuf {
    crate::app::config_dir().join("catgpt")
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn new_id() -> String {
    format!("{:x}{:02x}", now_ms(), SEQ.fetch_add(1, Ordering::SeqCst) % 256)
}

fn stamp() -> String {
    crate::win::local_stamp().replace([':', ' '], "-")
}

fn folder(kind: &str) -> PathBuf {
    let d = dir().join(kind);
    let _ = std::fs::create_dir_all(&d);
    d
}

pub fn start(app: &AppHandle) {
    *APP.lock().unwrap() = Some(app.clone());
    // Look for Claude and ChatGPT once, early and quietly, so the wheel never waits for it.
    spawn!(|| {
        std::thread::sleep(Duration::from_secs(6));
        detect_apps();
    });
    let list: Vec<Item> = std::fs::read(dir().join("basket.json"))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    let list: Vec<Item> = list.into_iter().filter(|i| i.kind == "note" || Path::new(&i.path).exists()).collect();
    *ITEMS.lock().unwrap() = list;
}

fn save(items: &[Item]) {
    let _ = std::fs::create_dir_all(dir());
    if let Ok(b) = serde_json::to_vec_pretty(items) {
        let tmp = dir().join("basket.json.tmp");
        if std::fs::write(&tmp, b).is_ok() {
            let _ = std::fs::rename(&tmp, dir().join("basket.json"));
        }
    }
}

fn items() -> Vec<Item> {
    ITEMS.lock().map(|i| i.clone()).unwrap_or_default()
}

fn emit() {
    if let Some(a) = app() {
        let _ = a.emit("ck://catgpt", items());
    }
}

fn add(item: Item) -> Item {
    {
        let mut list = ITEMS.lock().unwrap();
        list.insert(0, item.clone());
        list.truncate(300);
        save(&list);
    }
    emit();
    item
}

fn size_of(p: &str) -> u64 {
    std::fs::metadata(p).map(|m| m.len()).unwrap_or(0)
}

fn folder_bytes(d: &Path) -> u64 {
    let Ok(rd) = std::fs::read_dir(d) else { return 0 };
    rd.flatten()
        .map(|e| match e.metadata() {
            Ok(m) if m.is_dir() => folder_bytes(&e.path()),
            Ok(m) => m.len(),
            _ => 0,
        })
        .sum()
}

// ------------------------------------------------------------------ the AI apps

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AiApp {
    pub id: &'static str,
    pub name: &'static str,
    pub installed: bool,
    /// Opens a new chat with words already typed in (its own link).
    pub deep: bool,
}

static APPS: Mutex<Option<(Instant, Vec<AiApp>)>> = Mutex::new(None);

#[cfg(target_os = "macos")]
fn chatgpt_bundle() -> Option<&'static str> {
    // The newer ChatGPT app (it took over from the Codex app) first, then the classic one.
    ["com.openai.codex", "com.openai.chat"].into_iter().find(|b| bundle_installed(b))
}

#[cfg(target_os = "macos")]
fn bundle_installed(id: &str) -> bool {
    use objc2::rc::autoreleasepool;
    autoreleasepool(|_| {
        objc2_app_kit::NSWorkspace::sharedWorkspace().URLForApplicationWithBundleIdentifier(&objc2_foundation::NSString::from_str(id)).is_some()
    })
}

/// The apps as last seen, at once (the wheel can't wait for a slow look). The first time,
/// a quick look at their links; the full look runs in the background.
fn apps_now() -> Vec<AiApp> {
    let cached = APPS.lock().unwrap().as_ref().map(|(at, l)| (at.elapsed(), l.clone()));
    match cached {
        Some((age, list)) => {
            if age > Duration::from_secs(90) {
                spawn!(detect_apps);
            }
            list
        }
        None => {
            spawn!(detect_apps);
            let (claude, codex) = (crate::win::has_protocol("claude"), crate::win::has_protocol("codex"));
            vec![
                AiApp { id: "claude", name: "Claude", installed: claude, deep: claude },
                AiApp { id: "chatgpt", name: "ChatGPT", installed: codex, deep: codex },
                AiApp { id: "gemini", name: "Gemini", installed: true, deep: false },
            ]
        }
    }
}

fn detect_apps() -> Vec<AiApp> {
    if let Some((at, list)) = APPS.lock().unwrap().as_ref() {
        if at.elapsed() < Duration::from_secs(90) {
            return list.clone();
        }
    }
    let claude_link = crate::win::has_protocol("claude");
    let codex_link = crate::win::has_protocol("codex");
    #[cfg(target_os = "macos")]
    let (claude, chatgpt) = (claude_link || bundle_installed("com.anthropic.claudefordesktop"), chatgpt_bundle().is_some());
    #[cfg(any(windows, target_os = "linux"))]
    let (claude, chatgpt) = (
        claude_link || crate::win::start_app_id(&["Claude"]).is_some(),
        codex_link || crate::win::start_app_id(&["ChatGPT"]).is_some(),
    );
    let list = vec![
        AiApp { id: "claude", name: "Claude", installed: claude, deep: claude_link },
        AiApp { id: "chatgpt", name: "ChatGPT", installed: chatgpt, deep: codex_link },
        // Gemini lives in the browser: always there.
        AiApp { id: "gemini", name: "Gemini", installed: true, deep: false },
    ];
    *APPS.lock().unwrap() = Some((Instant::now(), list.clone()));
    list
}

/// Browsers Gemini can be open in (Windows exes, Mac bundle ids).
#[cfg_attr(not(windows), allow(dead_code))]
const BROWSERS: [&str; 11] = ["chrome.exe", "msedge.exe", "firefox.exe", "brave.exe", "arc.exe", "opera.exe", "vivaldi.exe", "zen.exe", "dia.exe", "comet.exe", "floorp.exe"];
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
const BROWSERS_MAC: [&str; 12] = [
    "com.google.chrome", "com.apple.safari", "org.mozilla.firefox", "com.microsoft.edgemac", "com.brave.browser", "company.thebrowser.browser",
    "company.thebrowser.dia", "com.vivaldi.vivaldi", "com.operasoftware.opera", "app.zen-browser.zen", "ai.perplexity.comet", "com.kagi.kagimacos",
];

/// This send goes to the AI's website in your browser, not its app (set for the one send that
/// runs at a time).
static SEND_WEB: AtomicBool = AtomicBool::new(false);

/// Is a browser the app in front (one Cat Key knows, or the system's default)?
#[cfg(target_os = "macos")]
fn browser_front() -> bool {
    let b = crate::cg::front_bundle();
    !b.is_empty() && (BROWSERS_MAC.iter().any(|x| b == *x) || crate::win::default_browser().is_some_and(|d| d == b))
}

/// The site's name in a browser window's title (Windows: is that tab in front?).
#[cfg_attr(not(windows), allow(dead_code))]
fn site_word(which: &str) -> &'static str {
    match which {
        "claude" => "Claude",
        "gemini" => "Gemini",
        _ => "ChatGPT",
    }
}

/// The AI's own website: a new chat there.
fn site_new(which: &str) -> &'static str {
    match which {
        "claude" => "https://claude.ai/new",
        "gemini" => GEMINI,
        _ => "https://chatgpt.com/",
    }
}
const GEMINI: &str = "https://gemini.google.com/app";

/// Is this app the one in front?
fn in_front(which: &str) -> bool {
    let web = which == "gemini" || SEND_WEB.load(Ordering::SeqCst);
    #[cfg(target_os = "macos")]
    {
        let b = crate::cg::front_bundle();
        if web {
            // The site is a page in the browser that was just asked to open it.
            return b.contains(which) || browser_front();
        }
        match which {
            "claude" => b == "com.anthropic.claudefordesktop",
            _ => b == "com.openai.codex" || b == "com.openai.chat",
        }
    }
    #[cfg(windows)]
    {
        let e = crate::cg::front_exe();
        if web {
            return e.contains(which) || (BROWSERS.iter().any(|b| e == *b) && crate::cg::front_title().contains(site_word(which)));
        }
        match which {
            "claude" => e.contains("claude"),
            _ => e.contains("chatgpt") || e.contains("codex") || e.contains("openai"),
        }
    }
    // Linux: the program in front (X11); a site is in front when a browser is.
    #[cfg(target_os = "linux")]
    {
        let e = crate::cg::front_bundle();
        if web {
            return e.contains(which) || ["firefox", "chrome", "chromium", "brave", "vivaldi", "opera", "zen", "librewolf", "microsoft-edge"].iter().any(|b| e.contains(b));
        }
        match which {
            "claude" => e.contains("claude"),
            _ => e.contains("chatgpt") || e.contains("codex") || e.contains("openai"),
        }
    }
}

fn wait_front(which: &str, ms: u64) -> bool {
    let until = Instant::now() + Duration::from_millis(ms);
    while Instant::now() < until {
        if in_front(which) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(80));
    }
    in_front(which)
}

/// Bring the app forward as it is (the chat that's open stays open). Opens it if it isn't running.
fn bring(which: &str) -> Result<(), String> {
    if which == "gemini" || SEND_WEB.load(Ordering::SeqCst) {
        // The site's tab that's already in front of a browser window, or a new one.
        #[cfg(windows)]
        {
            let word = site_word(which);
            let hit = crate::win::switch_windows().into_iter().find(|i| i.title.contains(word) && BROWSERS.iter().any(|b| i.exe == *b));
            if let Some(i) = hit {
                if crate::win::switch_to(&i.id, false) {
                    return Ok(());
                }
            }
        }
        #[cfg(target_os = "macos")]
        if let Some(b) = crate::win::default_browser() {
            if crate::cg::activate(&b) {
                return Ok(());
            }
        }
        return crate::win::open_url(site_new(which));
    }
    #[cfg(target_os = "macos")]
    {
        let bundle = if which == "claude" { Some("com.anthropic.claudefordesktop") } else { chatgpt_bundle() };
        let bundle = bundle.ok_or_else(|| missing(which))?;
        if crate::cg::activate(bundle) {
            Ok(())
        } else {
            Err(missing(which))
        }
    }
    #[cfg(windows)]
    {
        let words: &[&str] = if which == "claude" { &["claude"] } else { &["chatgpt", "codex", "openai"] };
        if crate::cg::activate(words) {
            return Ok(());
        }
        let name = if which == "claude" { "Claude" } else { "ChatGPT" };
        let id = crate::win::start_app_id(&[name]).ok_or_else(|| missing(which))?;
        crate::win::launch_app_id(&id)
    }
    // Linux: its window if one is open (X11), else the app from the menu.
    #[cfg(target_os = "linux")]
    {
        let words: &[&str] = if which == "claude" { &["claude"] } else { &["chatgpt", "codex", "openai"] };
        if let Some(i) = crate::win::switch_windows().into_iter().find(|i| words.iter().any(|w| i.exe.contains(w) || i.app.to_lowercase().contains(w))) {
            if crate::win::switch_to(&i.id, false) {
                return Ok(());
            }
        }
        let name = if which == "claude" { "Claude" } else { "ChatGPT" };
        let id = crate::win::start_app_id(&[name]).ok_or_else(|| missing(which))?;
        crate::win::launch_app_id(&id)
    }
}

fn missing(which: &str) -> String {
    if which == "gemini" {
        return "Couldn't open Gemini in your browser.".into();
    }
    format!("The {} app isn't on this computer. Get it from {}.", if which == "claude" { "Claude" } else { "ChatGPT" },
        if which == "claude" { "claude.com/download" } else { "chatgpt.com/download" })
}

fn enc(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 3);
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Open an app's own link (claude://, codex://) whatever its length.
fn open_link(scheme: &str, link: &str) -> Result<(), String> {
    if let Some((exe, args)) = crate::win::protocol_command(scheme, link) {
        if crate::win::run_as_user(&exe, &args).is_ok() {
            return Ok(());
        }
    }
    crate::win::open_url(link)
}

fn mods_cmd() -> &'static str {
    if cfg!(target_os = "macos") {
        "cmd"
    } else {
        "ctrl"
    }
}

/// Open the chat to send to. Returns true when the words already went in through the link.
fn open_chat(which: &str, dest: &str, text: &str) -> Result<bool, String> {
    let apps = detect_apps();
    let a = apps.iter().find(|a| a.id == which).ok_or("unknown app")?;
    let web = SEND_WEB.load(Ordering::SeqCst);
    if !a.installed && !web {
        return Err(missing(which));
    }
    let q = |key: &str| if text.is_empty() { String::new() } else { format!("?{key}={}", enc(text)) };
    if web && dest == "new" {
        // A new chat on the AI's website, in your own browser; the words go in once it's up.
        crate::win::open_url(site_new(which))?;
        return Ok(false);
    }
    match (which, dest) {
        // Gemini: a new chat in the browser; the words are pasted in after the page loads.
        ("gemini", "new") => {
            crate::win::open_url(GEMINI)?;
            Ok(false)
        }
        ("claude", "new") if a.deep => {
            open_link("claude", &format!("claude://claude.ai/new{}", q("q")))?;
            Ok(!text.is_empty())
        }
        ("claude", d) if d.starts_with("chat:") => {
            let id: String = d[5..].chars().filter(|c| c.is_ascii_hexdigit() || *c == '-').collect();
            open_link("claude", &format!("claude://claude.ai/chat/{id}"))?;
            Ok(false)
        }
        ("chatgpt", "new") if a.deep => {
            open_link("codex", &format!("codex://threads/new{}", q("prompt")))?;
            Ok(!text.is_empty())
        }
        (_, "new") => {
            bring(which)?;
            if wait_front(which, 8000) {
                std::thread::sleep(Duration::from_millis(350));
                crate::cg::press(&[mods_cmd()], "n");
            }
            Ok(false)
        }
        ("chatgpt", d) if d.starts_with("recent:") => {
            let n: u8 = d[7..].parse().unwrap_or(1).clamp(1, 6);
            bring(which)?;
            if wait_front(which, 8000) {
                std::thread::sleep(Duration::from_millis(350));
                crate::cg::press(&[mods_cmd(), "alt"], &n.to_string());
            }
            Ok(false)
        }
        _ => {
            bring(which)?;
            Ok(false)
        }
    }
}

// ------------------------------------------------------------------ sending

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct SendReq {
    /// "claude" or "chatgpt".
    pub app: String,
    /// "new", "open", "recent:N" (ChatGPT), "chat:<id>" (Claude).
    pub dest: String,
    /// Which basket items; none = the new ones (or a screenshot taken now, when there are none).
    pub ids: Vec<String>,
    /// The question to ask with them.
    pub text: String,
    /// Press Enter after (otherwise it stays as a draft).
    pub now: bool,
    /// Attach the video files of recordings too (most chats only read the stills).
    pub video: bool,
    /// Open the AI's website in your browser instead of its app (Gemini is always the web).
    pub web: bool,
    /// Send exactly `ids` (the ones you picked); none picked = a screenshot taken now.
    /// Without it, no ids means "the new ones" (the CatGPT page's way).
    #[serde(default)]
    pub exact: bool,
    /// Nothing picked: send just the words (the CatGPT app), not a screenshot.
    #[serde(default)]
    pub no_shot: bool,
}

fn pick_frames(frames: &[String], max: usize) -> Vec<String> {
    if frames.len() <= max {
        return frames.to_vec();
    }
    (0..max).map(|i| frames[i * (frames.len() - 1) / (max - 1)].clone()).collect()
}

fn send_blocking(req: SendReq) -> Result<String, String> {
    if BUSY.swap(true, Ordering::SeqCst) {
        return Err("Still sending the last one.".into());
    }
    struct Done;
    impl Drop for Done {
        fn drop(&mut self) {
            BUSY.store(false, Ordering::SeqCst);
        }
    }
    let _done = Done;
    SEND_WEB.store(req.web || req.app == "gemini", Ordering::SeqCst);
    let mut chosen: Vec<Item> = {
        let list = ITEMS.lock().unwrap();
        if req.ids.is_empty() && !req.exact {
            list.iter().filter(|i| !i.sent).cloned().collect()
        } else {
            req.ids.iter().filter_map(|id| list.iter().find(|i| &i.id == id).cloned()).collect()
        }
    };
    if chosen.is_empty() && req.no_shot {
        if req.text.trim().is_empty() {
            return Err("Pick something to send, or type a question.".into());
        }
    } else if chosen.is_empty() {
        // Nothing in the basket: show the AI the screen as it is right now.
        hide_window("catgpt");
        std::thread::sleep(Duration::from_millis(160));
        chosen.push(shot_blocking()?);
    }
    chosen.reverse(); // oldest first, the way they were made
    let mut text = req.text.trim().to_string();
    let notes: Vec<String> = chosen.iter().filter(|i| i.kind == "note" && !i.text.trim().is_empty()).map(|i| i.text.trim().to_string()).collect();
    if !notes.is_empty() {
        let n = notes.join("\n\n");
        text = if text.is_empty() { n } else { format!("{text}\n\n{n}") };
    }
    let mut files: Vec<String> = Vec::new();
    for i in &chosen {
        match i.kind.as_str() {
            "shot" | "canvas" | "file" => files.push(i.path.clone()),
            "rec" => {
                files.extend(pick_frames(&i.frames, 8));
                if req.video {
                    files.push(i.path.clone());
                }
            }
            _ => {}
        }
    }
    files.retain(|f| Path::new(f).exists());
    files.truncate(20);
    let which = match req.app.as_str() {
        "chatgpt" => "chatgpt",
        "gemini" => "gemini",
        _ => "claude",
    };
    let dest = if req.dest.is_empty() { "new" } else { req.dest.as_str() };
    let old_clip = crate::win::clipboard_text();
    let filled = open_chat(which, dest, &text)?;
    if !wait_front(which, 12000) {
        return Err(if req.web || which == "gemini" {
            format!("{} didn't open in your browser in time. Try again once the page is up.", site_word(which))
        } else {
            format!("{} didn't come to the front. Open it once, then try again.", site_word(which))
        });
    }
    // Give the message box a moment to be ready.
    // A web page needs longer than an app to get its message box ready.
    let settle = if (which == "gemini" || req.web) && dest == "new" { 2600 } else if dest == "new" || dest.starts_with("chat:") || dest.starts_with("recent:") { 1400 } else { 500 };
    std::thread::sleep(Duration::from_millis(settle));
    if !files.is_empty() {
        if !crate::win::clipboard_write_files(&files, false) {
            return Err("The clipboard was busy. Try again.".into());
        }
        std::thread::sleep(Duration::from_millis(140));
        if !in_front(which) {
            return Err("Something else came to the front, so nothing was pasted.".into());
        }
        crate::cg::paste();
        std::thread::sleep(Duration::from_millis(700 + 160 * files.len().min(10) as u64));
    }
    if !filled && !text.is_empty() {
        if crate::win::clipboard_write_text(&text) && in_front(which) {
            std::thread::sleep(Duration::from_millis(120));
            crate::cg::paste();
            std::thread::sleep(Duration::from_millis(300));
        }
    }
    if req.now {
        // Let the attachments upload first.
        std::thread::sleep(Duration::from_millis(1200 + 500 * files.len().min(8) as u64));
        if in_front(which) {
            crate::cg::press(&[], "enter");
        }
    }
    // Put back what was on the clipboard before (if it was words).
    if let Some(t) = old_clip.filter(|t| !t.is_empty()) {
        spawn!(move || {
            std::thread::sleep(Duration::from_millis(1500));
            crate::win::clipboard_write_text(&t);
        });
    }
    {
        let mut list = ITEMS.lock().unwrap();
        for i in list.iter_mut() {
            if chosen.iter().any(|c| c.id == i.id) {
                i.sent = true;
            }
        }
        save(&list);
    }
    emit();
    let what = match (files.len(), text.is_empty()) {
        (0, _) => "your words".to_string(),
        (1, true) => "1 picture".to_string(),
        (n, true) => format!("{n} files"),
        (1, false) => "1 picture and your words".to_string(),
        (n, false) => format!("{n} files and your words"),
    };
    let mut c = what.chars();
    let what_cap = c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default();
    Ok(if req.now { format!("Sent {what}.") } else { format!("{what_cap} in the message box. Pick the model if you like, then press Enter.") })
}

// ------------------------------------------------------------------ capturing

fn shot_blocking() -> Result<Item, String> {
    shot_of(None)
}

/// A screenshot of the screen under the pointer, or of an area of it (see `pick_area`).
fn shot_of(area: Option<(i32, i32, i32, i32)>) -> Result<Item, String> {
    let path = folder("shots").join(format!("Screenshot {}.jpg", stamp()));
    #[cfg(any(windows, target_os = "linux"))]
    let (w, h) = crate::cg::screenshot_area(&path, 1920, 84, area)?;
    #[cfg(target_os = "macos")]
    let (w, h) = crate::cg::screenshot_area(&path, 1920, 82, area)?;
    let p = path.to_string_lossy().to_string();
    Ok(add(Item {
        id: new_id(),
        kind: "shot".into(),
        name: path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
        bytes: size_of(&p),
        path: p,
        added: now_ms() / 1000,
        w,
        h,
        ..Default::default()
    }))
}

/// A screenshot of an area you drag around. On a Mac, macOS's own picker (the crosshair, with
/// its loupe and sizes); on Windows, Cat Key's. False when it was called off.
fn shot_area() -> Result<bool, String> {
    #[cfg(target_os = "macos")]
    {
        // Cat Key's own picker over the whole screen, then that rectangle: macOS's crosshair
        // remembered the last area recorded and kept the next pick to it.
        let Some(area) = pick_area()? else { return Ok(false) };
        let path = folder("shots").join(format!("Screenshot {}.jpg", stamp()));
        let (w, h) = crate::cg::screenshot_area(&path, 1920, 82, Some(area))?;
        let p = path.to_string_lossy().to_string();
        add(Item {
            id: new_id(),
            kind: "shot".into(),
            name: path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
            bytes: size_of(&p),
            path: p,
            added: now_ms() / 1000,
            w,
            h,
            ..Default::default()
        });
        Ok(true)
    }
    #[cfg(not(target_os = "macos"))]
    {
        match pick_area()? {
            Some(a) => shot_of(Some(a)).map(|_| true),
            None => Ok(false),
        }
    }
}

fn hide_window(label: &str) {
    if let Some(w) = app().and_then(|a| a.get_webview_window(label)) {
        crate::shape::hide(&w);
    }
}

/// Give the front back to what was there before the wheel or the canvas.
fn give_back() {
    if let Some(id) = BEFORE.lock().unwrap().take() {
        let _ = crate::win::switch_to(&id, false);
    }
}

fn remember_front() {
    if let Some(id) = crate::cg::front_id() {
        *BEFORE.lock().unwrap() = Some(id);
    }
}

// ------------------------------------------------------------------ windows: the wheel, the canvas, the recording pill

/// The screen under the pointer: (position, size) in physical pixels, and its scale.
fn screen_here(a: &AppHandle) -> Option<(PhysicalPosition<i32>, PhysicalSize<u32>, f64)> {
    let c = a.cursor_position().ok()?;
    let mons = a.available_monitors().ok()?;
    let m = mons
        .iter()
        .find(|m| {
            let (p, s) = (m.position(), m.size());
            c.x >= p.x as f64 && c.y >= p.y as f64 && c.x < p.x as f64 + s.width as f64 && c.y < p.y as f64 + s.height as f64
        })
        .or(mons.first())?;
    Some((*m.position(), *m.size(), m.scale_factor()))
}

/// Bring one of CatGPT's windows to the front with the keyboard (Windows only lets an app
/// in the background do that through the same trick the app switcher uses).
fn focus_hard(w: &WebviewWindow) {
    let _ = w.set_focus();
    #[cfg(windows)]
    if let Ok(h) = w.hwnd() {
        let _ = crate::win::switch_to(&(h.0 as usize).to_string(), false);
    }
}

fn window(a: &AppHandle, label: &str, page: &str, focus: bool) -> Option<WebviewWindow> {
    if let Some(w) = a.get_webview_window(label) {
        return Some(w);
    }
    let b = WebviewWindowBuilder::new(a, label, WebviewUrl::App(page.into()))
        .additional_browser_args(crate::WEB_ARGS)
        .title("CatGPT")
        .inner_size(440.0, 440.0)
        .decorations(false)
        .see_through()
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .focused(focus)
        .visible(false);
    #[cfg(windows)]
    let b = b.disable_drag_drop_handler();
    #[cfg(target_os = "macos")]
    let b = b.accept_first_mouse(true);
    let w = b.build().map_err(|e| crate::log(&format!("catgpt {label} window: {e}"))).ok()?;
    #[cfg(windows)]
    crate::dock_drop::tool_window(&w);
    #[cfg(target_os = "macos")]
    let _ = w.set_visible_on_all_workspaces(true);
    std::thread::sleep(Duration::from_millis(350));
    Some(w)
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WheelPayload {
    seq: u64,
    recording: bool,
    rec_secs: f64,
    fresh: usize,
    apps: Vec<AiApp>,
}

static LAST_WHEEL: Mutex<Option<WheelPayload>> = Mutex::new(None);

/// The CatGPT shortcut: everything CatGPT does is on the island now, so the island opens on
/// its CatGPT card (or, with the island off, Cat Key opens on CatGPT). While a recording
/// runs, it stops the recording.
pub fn wheel() {
    let Some(a) = app() else { return };
    spawn!(move || {
        if RECORDING.lock().map(|r| r.is_some()).unwrap_or(false) {
            let _ = record_stop();
            return;
        }
        if crate::island::showing() {
            crate::island::open_from_shortcut("ai");
        } else {
            crate::app::show_main(&a);
            let _ = a.emit_to("main", "ck://catgpt-open", ());
        }
    });
}

/// The old CatGPT wheel at the pointer (kept for the release check; the shortcut opens the
/// island now).
#[allow(dead_code)]
fn wheel_at_pointer() {
    let Some(a) = app() else { return };
    spawn!(move || {
        let Some(w) = window(&a, "catgpt", "catgpt.html", true) else { return };
        if !w.is_visible().unwrap_or(false) {
            remember_front();
        }
        let (Ok(c), Some((mp, ms, k))) = (a.cursor_position(), screen_here(&a)) else { return };
        let size = (440.0 * k).round() as i32;
        let x = (c.x.round() as i32 - size / 2).clamp(mp.x, mp.x + ms.width as i32 - size);
        let y = (c.y.round() as i32 - size / 2).clamp(mp.y, mp.y + ms.height as i32 - size);
        let _ = w.set_size(PhysicalSize::new(size as u32, size as u32));
        let _ = w.set_position(PhysicalPosition::new(x, y));
        let fresh = ITEMS.lock().map(|l| l.iter().filter(|i| !i.sent).count()).unwrap_or(0);
        let p = WheelPayload { seq: WHEEL_SEQ.fetch_add(1, Ordering::SeqCst) + 1, recording: false, rec_secs: 0.0, fresh, apps: apps_now() };
        *LAST_WHEEL.lock().unwrap() = Some(p.clone());
        let _ = w.emit("ck://wheel", p);
        let _ = w.show();
        focus_hard(&w);
    });
}

/// From the shortcut: a tool straight away ("shot", "draw", "record", "note"), or the wheel.
pub fn from_shortcut(what: &str) {
    match what {
        "shot" | "screenshot" => {
            spawn!(|| {
                if let Err(e) = shot_blocking() {
                    notify(&e);
                } else {
                    notify_as("shot", "Screenshot in the basket");
                }
            });
        }
        "draw" | "canvas" => {
            remember_front();
            *CANVAS_AREA.lock().unwrap() = None;
            spawn!(|| {
                let _ = canvas_open(false);
            });
        }
        "record" => {
            spawn!(|| {
                let on = RECORDING.lock().map(|r| r.is_some()).unwrap_or(false);
                let r = if on { record_stop().map(|_| ()) } else { record_start() };
                if let Err(e) = r {
                    notify(&e);
                }
            });
        }
        _ => wheel(),
    }
}

/// From the Cat Island's CatGPT card (the island has already stepped out of the picture):
/// "shot" takes a screenshot, "draw" opens the canvas, "record" starts or stops a recording.
pub fn from_island(what: &str) -> Result<(), String> {
    match what {
        "shot" => shot_blocking().map(|_| notify_as("shot", "Screenshot in the basket")),
        "draw" => {
            remember_front();
            *CANVAS_AREA.lock().unwrap() = None;
            canvas_open(false)
        }
        // Draw on just a part of the screen: drag it out, then the canvas dims the rest and
        // keeps only that part.
        "draw-area" => {
            remember_front();
            let a = app().ok_or("not ready")?;
            let Some((mp, _, scale)) = screen_here(&a) else { return Err("No screen under the pointer.".into()) };
            let Some((x, y, w, h)) = pick_area()? else { return Ok(()) };
            #[cfg(windows)]
            let css = [(x - mp.x) as f64 / scale, (y - mp.y) as f64 / scale, w as f64 / scale, h as f64 / scale];
            #[cfg(not(windows))]
            let css = [x as f64 - mp.x as f64 / scale, y as f64 - mp.y as f64 / scale, w as f64, h as f64];
            *CANVAS_AREA.lock().unwrap() = Some(css);
            canvas_open(false)
        }
        "record" => {
            let on = RECORDING.lock().map(|r| r.is_some()).unwrap_or(false);
            if on {
                record_stop().map(|_| ())
            } else {
                record_start()
            }
        }
        "shot-area" => shot_area().map(|got| {
            if got {
                notify_as("shot", "Screenshot of the area in the basket")
            }
        }),
        "record-area" => {
            if RECORDING.lock().map(|r| r.is_some()).unwrap_or(false) {
                return record_stop().map(|_| ());
            }
            match pick_area()? {
                Some(a) => record_start_in(Some(a)),
                None => Ok(()),
            }
        }
        "ocr" => ocr_area().inspect_err(|e| {
            crate::log(&format!("ocr: {e}"));
            notify_as("warn", e);
        }),
        other => Err(format!("CatGPT can't do “{other}” from the island.")),
    }
}

/// OCR: drag around some text on the screen; the words in it go on the clipboard.
fn ocr_area() -> Result<(), String> {
    #[cfg(windows)]
    let text = {
        let Some((x, y, w, h)) = pick_area()? else { return Ok(()) };
        crate::ocr::read_area(x, y, w, h)?
    };
    #[cfg(target_os = "macos")]
    let text = {
        let Some(area) = pick_area()? else { return Ok(()) };
        let tmp = folder("shots").join(format!(".ocr-{}.jpg", stamp()));
        // Sharp (no shrinking) for the reader.
        crate::cg::screenshot_area(&tmp, 6000, 95, Some(area))?;
        let t = crate::ocr::read_picture(&tmp);
        let _ = std::fs::remove_file(&tmp);
        match &t {
            Ok(x) => crate::log(&format!("ocr: read {}x{} at {},{}: {} characters", area.2, area.3, area.0, area.1, x.chars().count())),
            Err(e) => crate::log(&format!("ocr: {}x{} at {},{} failed: {e}", area.2, area.3, area.0, area.1)),
        }
        t?
    };
    #[cfg(target_os = "linux")]
    let text = {
        let Some(area) = pick_area()? else { return Ok(()) };
        crate::cg::read_area(area)?
    };
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    let text = String::new();
    let text = text.trim().to_string();
    if text.is_empty() {
        crate::log("ocr: no text found in the area");
        notify_as("warn", "No text found there");
        return Ok(());
    }
    if !crate::ocr::copy(&text) {
        return Err("Couldn't put the text on the clipboard.".into());
    }
    let words = text.split_whitespace().count();
    crate::log(&format!("ocr: copied {words} words"));
    notify_as("paw", &format!("Copied {words} word{}", if words == 1 { "" } else { "s" }));
    Ok(())
}

/// A short message from CatGPT: the island says it (growing from the notch and back), and
/// Cat Key's window shows it too when it's open.
fn notify(text: &str) {
    notify_as("paw", text);
}

fn notify_as(kind: &str, text: &str) {
    crate::island::notice(kind, text);
    if let Some(a) = app() {
        let _ = a.emit("ck://catgpt-note", text.to_string());
    }
}

#[tauri::command]
pub fn catgpt_wheel_last() -> Option<WheelPayload> {
    LAST_WHEEL.lock().ok()?.clone()
}

/// The wheel closes; `back` gives the front back to the app that had it.
static CI: AtomicBool = AtomicBool::new(false);

#[tauri::command]
pub fn catgpt_wheel_hide(back: bool) {
    if CI.load(Ordering::Relaxed) {
        crate::log(&format!("catgpt: the wheel asked to close (back {back})"));
    }
    hide_window("catgpt");
    if back {
        give_back();
    }
}

fn canvas_open(blank: bool) -> Result<(), String> {
    let a = app().ok_or("not ready")?;
    if ANNOTATE.swap(0, Ordering::SeqCst) != 0 {
        if let Some(w) = a.get_webview_window("canvas") {
            let _ = w.set_ignore_cursor_events(false);
        }
        pill_update();
    }
    LIVE.store(false, Ordering::SeqCst);
    hide_window("catgpt");
    std::thread::sleep(Duration::from_millis(180));
    let Some((mp, ms, _)) = screen_here(&a) else { return Err("No screen under the pointer.".into()) };
    if blank {
        *CANVAS_BG.lock().unwrap() = None;
    } else {
        let p = folder("tmp").join("canvas-bg.jpg");
        #[cfg(any(windows, target_os = "linux"))]
        let (w, h) = crate::cg::screenshot(&p, 3840, 88)?;
        #[cfg(target_os = "macos")]
        let (w, h) = crate::cg::screenshot(&p, 3840, 86)?;
        *CANVAS_BG.lock().unwrap() = Some((p, w, h));
    }
    let w = window(&a, "canvas", "canvas.html", true).ok_or("The canvas didn't open.")?;
    let _ = w.set_position(mp);
    let _ = w.set_size(ms);
    #[cfg(target_os = "macos")]
    crate::cg::float_above_all(&a, &w, 101);
    let _ = w.emit("ck://canvas", WHEEL_SEQ.fetch_add(1, Ordering::SeqCst) + 1);
    let _ = w.show();
    focus_hard(&w);
    Ok(())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CanvasBg {
    /// A data: URL of the screenshot, or empty for a blank canvas.
    image: String,
    w: u32,
    h: u32,
    /// Drawing over the screen as it is (a recording is running): see-through, no picture.
    live: bool,
    /// Just this part is kept (x, y, w, h in CSS pixels), the rest is dimmed.
    area: Option<[f64; 4]>,
}

/// The canvas asks for its background (the screen as it was).
#[tauri::command]
pub fn catgpt_canvas_bg() -> CanvasBg {
    let live = LIVE.load(Ordering::SeqCst);
    match CANVAS_BG.lock().unwrap().clone() {
        Some((p, w, h)) if !live => CanvasBg { image: data_url(&p).unwrap_or_default(), w, h, live, area: *CANVAS_AREA.lock().unwrap() },
        _ => CanvasBg { image: String::new(), w: 0, h: 0, live, area: None },
    }
}

/// A fresh canvas: the screen again, or blank paper.
#[tauri::command]
pub async fn catgpt_canvas_new(blank: bool) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        hide_window("canvas");
        *CANVAS_AREA.lock().unwrap() = None;
        std::thread::sleep(Duration::from_millis(220));
        canvas_open(blank)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// The drawing is done: keep it in the basket (a JPEG made by the canvas page).
#[tauri::command]
pub fn catgpt_canvas_save(data: String, w: u32, h: u32) -> Result<Item, String> {
    let b64 = data.split_once(',').map(|(_, b)| b).unwrap_or(&data);
    let bytes = b64_decode(b64).ok_or("The drawing couldn't be read.")?;
    let path = folder("canvases").join(format!("Canvas {}.jpg", stamp()));
    std::fs::write(&path, &bytes).map_err(|e| e.to_string())?;
    let p = path.to_string_lossy().to_string();
    Ok(add(Item {
        id: new_id(),
        kind: "canvas".into(),
        name: path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
        bytes: bytes.len() as u64,
        path: p,
        added: now_ms() / 1000,
        w,
        h,
        ..Default::default()
    }))
}

#[tauri::command]
pub fn catgpt_canvas_close(back: bool) {
    if ANNOTATE.swap(0, Ordering::SeqCst) != 0 {
        if let Some(w) = app().and_then(|a| a.get_webview_window("canvas")) {
            let _ = w.set_ignore_cursor_events(false);
        }
        pill_update();
    }
    LIVE.store(false, Ordering::SeqCst);
    hide_window("canvas");
    let _ = std::fs::remove_file(folder("tmp").join("canvas-bg.jpg"));
    if back {
        give_back();
    }
}

fn record_start() -> Result<(), String> {
    record_start_in(None)
}

fn record_start_in(area: Option<(i32, i32, i32, i32)>) -> Result<(), String> {
    if REC_STOPPED.lock().unwrap().map(|t| t.elapsed() < Duration::from_millis(1500)).unwrap_or(false) {
        crate::log("catgpt: a recording was asked for just after one stopped (a second press of Stop); not starting");
        return Ok(());
    }
    if RECORDING.lock().unwrap().is_some() || REC_STARTING.swap(true, Ordering::SeqCst) {
        return Ok(());
    }
    struct Starting;
    impl Drop for Starting {
        fn drop(&mut self) {
            REC_STARTING.store(false, Ordering::SeqCst);
        }
    }
    let _s = Starting;
    hide_window("catgpt");
    std::thread::sleep(Duration::from_millis(150));
    let name = format!("Recording {}", stamp());
    let path = folder("recordings").join(format!("{name}.mp4"));
    let frames = folder("recordings").join(&name);
    let _ = std::fs::create_dir_all(&frames);
    let want_mic = app().map(|a| a.state::<crate::app::AppState>().config.lock().map(|c| c.settings.rec.mic).unwrap_or(false)).unwrap_or(false);
    let want_sys = app().map(|a| a.state::<crate::app::AppState>().config.lock().map(|c| c.settings.rec.system).unwrap_or(false)).unwrap_or(false);
    *REC_SCREEN.lock().unwrap() = app().and_then(|a| screen_here(&a));
    let job = crate::cg::record_start(&path, &frames, MAX_REC_SECS, want_mic, want_sys, area)?;
    if let Some(why) = &job.mic_note {
        notify_as("warn", why);
    }
    if job.mic_blocked {
        if let Some(a) = app() {
            crate::permit::show(&a, "mic");
        }
    }
    let item = Item {
        id: new_id(),
        kind: "rec".into(),
        name: format!("{name}.mp4"),
        path: path.to_string_lossy().to_string(),
        added: now_ms() / 1000,
        ..Default::default()
    };
    let gen = REC_GEN.fetch_add(1, Ordering::SeqCst) + 1;
    *RECORDING.lock().unwrap() = Some(Rec { job, item, started: Instant::now(), paused_at: None, paused_for: Duration::ZERO, gen });
    if let Some(area) = area {
        dim_show(area);
    }
    pill(true);
    give_back();
    // Stop by itself at the limit (only this recording, not a later one).
    spawn!(move || {
        std::thread::sleep(Duration::from_secs(MAX_REC_SECS + 2));
        if RECORDING.lock().map(|r| r.as_ref().map(|r| r.gen) == Some(gen)).unwrap_or(false) {
            let _ = record_stop();
        }
    });
    Ok(())
}

fn record_stop() -> Result<Item, String> {
    let Some(r) = RECORDING.lock().unwrap().take() else { return Err("Nothing is recording.".into()) };
    *REC_STOPPED.lock().unwrap() = Some(Instant::now());
    dim_hide();
    pill(false);
    annotate_end();
    let secs = r.active().as_secs_f64();
    let done = r.job.stop()?;
    let mut item = r.item;
    item.bytes = size_of(&item.path);
    item.w = done.w;
    item.h = done.h;
    item.secs = if done.secs > 0.0 { done.secs } else { secs };
    item.frames = done.frames;
    let item = add(item);
    notify_as("rec", &format!("Recording in the basket · {}", mb(item.bytes)));
    Ok(item)
}

fn mb(b: u64) -> String {
    if b >= 1_000_000 {
        format!("{:.1} MB", b as f64 / 1_000_000.0)
    } else {
        format!("{} KB", (b / 1000).max(1))
    }
}

/// A recording is running.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn recording_now() -> bool {
    RECORDING.lock().map(|r| r.is_some()).unwrap_or(false)
}

/// What the recording's controls show.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecState {
    on: bool,
    /// When it started (ms since 1970).
    started: u64,
    /// Paused (the time stands still), and whether this computer's recorder can pause.
    paused: bool,
    can_pause: bool,
    /// The microphone is on in the recording.
    mic: bool,
    /// It can be switched on and off part way (Windows; a Mac sets it for the whole recording).
    can_mic: bool,
    /// The computer's own sound is in the recording, and whether this recorder can take it.
    system: bool,
    can_system: bool,
    /// "split", "left" or "right": where the controls sit beside the island.
    spot: String,
    /// How wide the island is drawn (CSS pixels; 0: no island on this screen).
    island: f64,
    /// "notch", "island" (floating) or "none".
    style: String,
    /// 0 not drawing, 1 drawing, 2 the drawing stays and clicks go through.
    draw: u8,
    /// A Mac: the controls' window is just big enough for one side (a see-through window
    /// there takes the clicks around what it shows), so "split" sits on the right.
    mac: bool,
}

fn rec_state() -> RecState {
    let rec = RECORDING.lock().unwrap();
    let a = app();
    let spot = a.as_ref().and_then(|a| a.state::<crate::app::AppState>().config.lock().ok().map(|c| c.settings.rec.spot.clone())).unwrap_or_else(|| "split".into());
    let (island, style) = pill_anchor().map(|(_, w, s)| (w, s)).unwrap_or((0.0, "none".into()));
    RecState {
        on: rec.is_some(),
        started: rec.as_ref().map(|r| now_ms().saturating_sub(r.active().as_millis() as u64)).unwrap_or(0),
        paused: rec.as_ref().map(|r| r.paused_at.is_some()).unwrap_or(false),
        can_pause: cfg!(windows),
        mic: rec.as_ref().map(|r| r.job.mic_on()).unwrap_or(false),
        can_mic: rec.as_ref().map(|r| r.job.can_switch_mic()).unwrap_or(false),
        system: rec.as_ref().map(|r| r.job.system_on()).unwrap_or(false),
        can_system: rec.as_ref().map(|r| r.job.can_switch_system()).unwrap_or(cfg!(windows)),
        spot,
        island,
        style,
        draw: ANNOTATE.load(Ordering::SeqCst),
        mac: cfg!(target_os = "macos"),
    }
}

/// Where the controls go: the island's middle (physical x), how wide it is, and its look,
/// when it's on the screen being recorded; else the middle of that screen, with no island.
fn pill_anchor() -> Option<(f64, f64, String)> {
    let (mp, ms, _) = (*REC_SCREEN.lock().unwrap())?;
    let mid = mp.x as f64 + ms.width as f64 / 2.0;
    if let Some(sp) = crate::island::spot() {
        let on_screen = sp.cx >= mp.x as f64 && sp.cx < mp.x as f64 + ms.width as f64 && (sp.top - mp.y as f64).abs() < 40.0;
        if on_screen {
            return Some((sp.cx, sp.width, sp.style));
        }
    }
    Some((mid, 0.0, "none".into()))
}

/// The controls' window: a wide strip along the top edge, cut to the controls themselves.
const PILL_W: f64 = 1240.0;
const PILL_H: f64 = 66.0;
const MAC_PILL_W: f64 = 340.0;

fn pill_update() {
    if let Some(w) = app().and_then(|a| a.get_webview_window("rec")) {
        let _ = w.emit("ck://rec", rec_state());
    }
}

/// Keep the controls above the drawing.
fn pill_raise() {
    let Some(a) = app() else { return };
    let Some(w) = a.get_webview_window("rec") else { return };
    if !w.is_visible().unwrap_or(false) {
        return;
    }
    #[cfg(windows)]
    crate::coach::show_quietly(&w);
    #[cfg(target_os = "macos")]
    crate::cg::float_above_all(&a, &w, 102);
}

/// The recording's controls, beside the island at the top of the screen: the time on one
/// side, the microphone, the pen and Stop on the other (or all on one side).
fn pill(on: bool) {
    let Some(a) = app() else { return };
    // Every window that shows it (the island's Record card) follows, however it started or
    // stopped: its own card, these controls, a shortcut, or the time running out.
    let _ = a.emit("ck://recording", on);
    if !on {
        // Finished: the controls stop their clock and the microphone's level before going.
        if let Some(w) = a.get_webview_window("rec") {
            let _ = w.emit("ck://rec", rec_state());
        }
        hide_window("rec");
        return;
    }
    let Some(w) = window(&a, "rec", "rec.html", false) else { return };
    let screen = *REC_SCREEN.lock().unwrap();
    if let (Some((mp, _, k)), Some((cx, iw, style))) = (screen, pill_anchor()) {
        if cfg!(target_os = "macos") {
            // One side only, just big enough for the controls.
            let left = a.state::<crate::app::AppState>().config.lock().map(|c| c.settings.rec.spot == "left").unwrap_or(false);
            let gap = if iw > 0.0 { iw / 2.0 + if style == "notch" { 24.0 } else { 12.0 } } else { 4.0 };
            let (pw, ph) = (MAC_PILL_W * k, PILL_H * k);
            let x = if left { cx - gap * k - pw } else { cx + gap * k };
            let _ = w.set_size(PhysicalSize::new(pw.round() as u32, ph.round() as u32));
            let _ = w.set_position(PhysicalPosition::new(x.round() as i32, mp.y));
        } else {
            let (pw, ph) = (PILL_W * k, PILL_H * k);
            let _ = w.set_size(PhysicalSize::new(pw.round() as u32, ph.round() as u32));
            let _ = w.set_position(PhysicalPosition::new((cx - pw / 2.0).round() as i32, mp.y));
        }
    }
    let _ = w.emit("ck://rec", rec_state());
    #[cfg(windows)]
    crate::coach::show_quietly(&w);
    #[cfg(target_os = "macos")]
    crate::cg::float_above_all(&a, &w, 102);
    #[cfg(target_os = "macos")]
    let _ = w.show();
}

// ------------------------------------------------------------------ commands

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Info {
    apps: Vec<AiApp>,
    items: Vec<Item>,
    dir: String,
    bytes: u64,
    recording: bool,
    rec_started: u64,
    /// Mac: Screen Recording is allowed (Windows: always true).
    can_capture: bool,
    /// Recordings take the microphone too.
    rec_mic: bool,
    rec_system: bool,
}

#[tauri::command]
pub async fn catgpt_info() -> Result<Info, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let (recording, started) = {
            let rec = RECORDING.lock().unwrap();
            (rec.is_some(), rec.as_ref().map(|r| now_ms().saturating_sub(r.active().as_millis() as u64)).unwrap_or(0))
        };
        Info {
            apps: detect_apps(),
            items: items(),
            dir: dir().to_string_lossy().to_string(),
            bytes: folder_bytes(&dir()),
            recording,
            rec_started: started,
            #[cfg(target_os = "macos")]
            can_capture: crate::cg::can_record(),
            #[cfg(any(windows, target_os = "linux"))]
            can_capture: true,
            rec_mic: app().map(|a| a.state::<crate::app::AppState>().config.lock().map(|c| c.settings.rec.mic).unwrap_or(false)).unwrap_or(false),
            rec_system: app().map(|a| a.state::<crate::app::AppState>().config.lock().map(|c| c.settings.rec.system).unwrap_or(false)).unwrap_or(false),
        }
    })
    .await
    .map_err(|e| e.to_string())
}

/// Mac: ask for Screen Recording (macOS shows its prompt), and open its page in System Settings.
#[tauri::command]
pub fn catgpt_ask_capture() -> bool {
    #[cfg(target_os = "macos")]
    {
        crate::commands::mac_allow("screen".into()).unwrap_or(false)
    }
    #[cfg(any(windows, target_os = "linux"))]
    true
}

#[tauri::command]
pub async fn catgpt_shot(area: Option<bool>) -> Result<Option<Item>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        hide_window("catgpt");
        // From the CatGPT app: it steps out of the picture, and comes back after.
        let hub = app().and_then(|a| a.get_webview_window("catgpt-hub")).filter(|w| w.is_visible().unwrap_or(false) && !w.is_minimized().unwrap_or(false));
        if let Some(w) = &hub {
            let _ = w.hide();
        }
        std::thread::sleep(Duration::from_millis(if hub.is_some() { 320 } else { 170 }));
        let r = if area.unwrap_or(false) {
            shot_area().map(|got| if got { items().into_iter().next() } else { None })
        } else {
            shot_blocking().map(Some)
        };
        if let Some(w) = &hub {
            let _ = w.show();
            let _ = w.set_focus();
        } else {
            give_back();
        }
        r
    })
    .await
    .map_err(|e| e.to_string())?
}

// ------------------------------------------------------------------ the dim around a recorded area

/// While an area is recorded: where it is on the dim window (CSS pixels), for the page.
static DIM: Mutex<Option<AreaRect>> = Mutex::new(None);

#[tauri::command]
pub fn catgpt_dim_now() -> Option<AreaRect> {
    DIM.lock().ok().and_then(|d| *d)
}

/// Everything on the screen but the area being recorded dims (a window over the whole
/// screen that the pointer goes straight through). The island and the recording's controls
/// stay bright above it.
fn dim_show(area: (i32, i32, i32, i32)) {
    let Some(a) = app() else { return };
    let Some((mp, ms, k)) = *REC_SCREEN.lock().unwrap() else { return };
    let (x, y, w, h) = (area.0 as f64, area.1 as f64, area.2 as f64, area.3 as f64);
    // The area's numbers: physical pixels on the whole desktop (Windows), points (a Mac).
    #[cfg(windows)]
    let r = AreaRect { x: (x - mp.x as f64) / k, y: (y - mp.y as f64) / k, w: w / k, h: h / k };
    #[cfg(not(windows))]
    let r = AreaRect { x: x - mp.x as f64 / k, y: y - mp.y as f64 / k, w, h };
    *DIM.lock().unwrap() = Some(r);
    let made = a.get_webview_window("dim").is_none();
    let Some(win) = window(&a, "dim", "dim.html", false) else { return };
    let _ = win.set_position(mp);
    let _ = win.set_size(ms);
    let _ = win.set_ignore_cursor_events(true);
    if !made {
        let _ = win.emit("ck://dim", Some(r));
    }
    #[cfg(windows)]
    {
        crate::coach::show_quietly(&win);
        // The island back above it (the controls come up after, above both).
        if let Some(isl) = a.get_webview_window("island") {
            if isl.is_visible().unwrap_or(false) {
                crate::coach::show_quietly(&isl);
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        crate::cg::float_above_all(&a, &win, 24);
        let _ = win.show();
    }
}

fn dim_hide() {
    *DIM.lock().unwrap() = None;
    if let Some(w) = app().and_then(|a| a.get_webview_window("dim")) {
        let _ = w.emit("ck://dim", None::<AreaRect>);
        spawn!(move || {
            // Let it fade, then put it away.
            std::thread::sleep(Duration::from_millis(260));
            if DIM.lock().map(|d| d.is_none()).unwrap_or(true) {
                crate::shape::hide(&w);
            }
        });
    }
}

// ------------------------------------------------------------------ an area of the screen

/// Who's waiting for the area picker's answer (CSS pixels on its screen, or None: Esc).
static AREA_ASK: Mutex<Option<std::sync::mpsc::Sender<Option<(f64, f64, f64, f64)>>>> = Mutex::new(None);

#[derive(Deserialize, Serialize, Clone, Copy)]
pub struct AreaRect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

/// Dim the screen under the pointer and let a drag pick an area of it. Returns it in the
/// numbers the screen capture takes (physical pixels on Windows, points on a Mac), or None
/// when it was called off.
fn pick_area() -> Result<Option<(i32, i32, i32, i32)>, String> {
    let a = app().ok_or("not ready")?;
    hide_window("catgpt");
    let Some((mp, ms, scale)) = screen_here(&a) else { return Err("No screen under the pointer.".into()) };
    let (tx, rx) = std::sync::mpsc::channel();
    *AREA_ASK.lock().unwrap() = Some(tx);
    let w = window(&a, "area", "area.html", true).ok_or("The area picker didn't open.")?;
    let _ = w.set_position(mp);
    let _ = w.set_size(ms);
    #[cfg(target_os = "macos")]
    crate::cg::float_above_all(&a, &w, 102);
    // A Mac gives the keys and the first click to the app in front: make that Cat Key, so the
    // drag starts on the first press and Esc works.
    #[cfg(target_os = "macos")]
    crate::mac_switch::raise_prompt(std::process::id() as i32);
    let _ = w.emit("ck://area", WHEEL_SEQ.fetch_add(1, Ordering::SeqCst) + 1);
    // A Mac shows a window's last picture when it comes back: give the page a moment to clear
    // the last pick first (it showed for a moment, as if the whole screen were picked).
    #[cfg(target_os = "macos")]
    std::thread::sleep(Duration::from_millis(70));
    let _ = w.show();
    focus_hard(&w);
    let got = rx.recv_timeout(Duration::from_secs(120)).unwrap_or(None);
    *AREA_ASK.lock().unwrap() = None;
    hide_window("area");
    // Let the dimming go before the picture is taken.
    std::thread::sleep(Duration::from_millis(220));
    Ok(got.filter(|r| r.2 >= 4.0 && r.3 >= 4.0).map(|(x, y, w, h)| {
        #[cfg(any(windows, target_os = "linux"))]
        let r = ((mp.x as f64 + x * scale).round() as i32, (mp.y as f64 + y * scale).round() as i32, (w * scale).round() as i32, (h * scale).round() as i32);
        #[cfg(target_os = "macos")]
        let r = ((mp.x as f64 / scale + x).round() as i32, (mp.y as f64 / scale + y).round() as i32, w.round() as i32, h.round() as i32);
        r
    }))
}

/// The area picker's answer: the area dragged (CSS pixels), or nothing (Esc).
#[tauri::command]
pub fn area_done(rect: Option<AreaRect>) {
    if let Some(tx) = AREA_ASK.lock().unwrap().take() {
        let _ = tx.send(rect.map(|r| (r.x, r.y, r.w, r.h)));
    }
}

#[tauri::command]
pub async fn catgpt_draw(blank: bool) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || canvas_open(blank)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn catgpt_record(on: bool, area: Option<bool>) -> Result<Option<Item>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        if !on {
            return record_stop().map(Some);
        }
        if area.unwrap_or(false) {
            match pick_area()? {
                Some(a) => record_start_in(Some(a)).map(|_| None),
                None => Ok(None),
            }
        } else {
            record_start().map(|_| None)
        }
    })
        .await
        .map_err(|e| e.to_string())?
}

/// The controls' page asks what to show when it loads.
#[tauri::command]
pub fn catgpt_rec_state() -> RecState {
    rec_state()
}

/// The pause button beside the island: pause the recording, or carry on. The video has no
/// gap. Returns whether it's paused now.
#[tauri::command(async)]
pub fn catgpt_rec_pause(on: bool) -> Result<bool, String> {
    {
        let mut rec = RECORDING.lock().unwrap();
        let Some(r) = rec.as_mut() else { return Err("Nothing is recording.".into()) };
        if !r.job.set_paused(on) {
            return Err("This Mac's recorder can't pause part way.".into());
        }
        match (on, r.paused_at) {
            (true, None) => r.paused_at = Some(Instant::now()),
            (false, Some(t)) => {
                r.paused_for += t.elapsed();
                r.paused_at = None;
            }
            _ => {}
        }
        crate::log(if on { "recording: paused" } else { "recording: going again" });
    }
    pill_update();
    if let Some(a) = app() {
        let _ = a.emit("ck://rec-paused", on);
    }
    Ok(on)
}

/// The microphone button beside the island: on or off, part way through a recording (and
/// from then on, for the next ones too). If the system keeps the microphone away, a small
/// window shows the way to let it in. Returns whether it's on now.
#[tauri::command(async)]
pub fn catgpt_rec_mic(app: AppHandle, on: bool) -> Result<bool, String> {
    let result = {
        let rec = RECORDING.lock().unwrap();
        match rec.as_ref() {
            Some(r) => Some((r.job.set_mic(on), r.job.can_switch_mic())),
            None => None,
        }
    };
    let mut remember = true;
    let out = match result {
        Some((Ok(()), _)) => Ok(on),
        Some((Err(e), switchable)) => {
            if e.blocked {
                crate::permit::show(&app, "mic");
            } else {
                notify_as("warn", &e.text);
            }
            crate::log(&format!("recording: microphone {}: {}", if on { "on" } else { "off" }, e.text));
            // A Mac can't add it part way: it's still the choice for the next recording.
            remember = !e.blocked && !switchable;
            Err(e.text)
        }
        None => {
            if on {
                if let Some(why) = crate::cg::mic_privacy_blocked() {
                    crate::permit::show(&app, "mic");
                    return Err(why);
                }
            }
            Ok(on)
        }
    };
    // Remember it for the next recording, unless the system said no.
    if remember {
        let state = app.state::<crate::app::AppState>();
        let cfg = state.config.lock().map_err(|e| e.to_string())?.clone();
        if cfg.settings.rec.mic != on {
            let mut cfg = cfg;
            cfg.settings.rec.mic = on;
            if let Ok(cfg) = crate::app::apply_config(&app, cfg) {
                let _ = app.emit("ck://settings", &cfg.settings);
            }
        }
    }
    pill_update();
    out
}

/// The headphones button beside the island: the computer's own sound in the recording (what
/// plays through the speakers or headphones), on or off, part way through and for the next
/// ones too. Returns whether it's on now.
#[tauri::command(async)]
pub fn catgpt_rec_system(app: AppHandle, on: bool) -> Result<bool, String> {
    let result = RECORDING.lock().unwrap().as_ref().map(|r| r.job.set_system(on));
    let out = match result {
        Some(Err(e)) => {
            notify_as("warn", &e.text);
            crate::log(&format!("recording: computer sound {}: {}", if on { "on" } else { "off" }, e.text));
            Err(e.text)
        }
        _ => Ok(on),
    };
    if out.is_ok() || !cfg!(windows) {
        if cfg!(windows) || !on {
            let state = app.state::<crate::app::AppState>();
            let cfg = state.config.lock().map_err(|e| e.to_string())?.clone();
            if cfg.settings.rec.system != on {
                let mut cfg = cfg;
                cfg.settings.rec.system = on;
                if let Ok(cfg) = crate::app::apply_config(&app, cfg) {
                    let _ = app.emit("ck://settings", &cfg.settings);
                }
            }
        }
    }
    pill_update();
    out
}

/// How loud the microphone is right now, 0–100 (for the level beside the island).
#[tauri::command]
pub fn catgpt_rec_level() -> u8 {
    RECORDING.lock().unwrap().as_ref().map(|r| r.job.level()).unwrap_or(0)
}

/// Recording settings from the island or Cat Key: the microphone, where the controls sit.
#[tauri::command(async)]
pub fn catgpt_rec_set(app: AppHandle, mic: Option<bool>, spot: Option<String>, system: Option<bool>) -> Result<(), String> {
    let state = app.state::<crate::app::AppState>();
    let mut cfg = state.config.lock().map_err(|e| e.to_string())?.clone();
    if let Some(on) = system {
        if !cfg!(windows) && on {
            return Err("On a Mac, recordings can't take the computer's own sound yet.".into());
        }
        cfg.settings.rec.system = on;
        if let Some(r) = RECORDING.lock().unwrap().as_ref() {
            if r.job.can_switch_system() {
                let _ = r.job.set_system(on);
            }
        }
    }
    if let Some(m) = mic {
        // Switched on while the system keeps the microphone away: show the way to let it in.
        if m && !cfg.settings.rec.mic {
            if crate::cg::mic_privacy_blocked().is_some() {
                crate::permit::show(&app, "mic");
            }
        }
        cfg.settings.rec.mic = m;
        // Recording now: the microphone comes in (or goes) straight away.
        if let Some(r) = RECORDING.lock().unwrap().as_ref() {
            if r.job.can_switch_mic() {
                if let Err(e) = r.job.set_mic(m) {
                    if e.blocked {
                        crate::permit::show(&app, "mic");
                    }
                }
            }
        }
    }
    if let Some(s) = spot.filter(|s| ["split", "left", "right"].contains(&s.as_str())) {
        cfg.settings.rec.spot = s;
    }
    let cfg = crate::app::apply_config(&app, cfg)?;
    let _ = app.emit("ck://settings", &cfg.settings);
    // Recording now: the controls move to their new place.
    let recording = RECORDING.lock().unwrap().is_some();
    if recording {
        pill(true);
    }
    Ok(())
}

/// The pen on the recording's controls: draw over the screen while it records (what you draw
/// is in the video). Pressed again, the drawing stays and your clicks go through to your
/// apps; again, and you draw again.
#[tauri::command(async)]
pub fn catgpt_annotate() -> Result<u8, String> {
    let a = app().ok_or("not ready")?;
    if RECORDING.lock().unwrap().is_none() {
        return Err("Drawing on a video works while it records.".into());
    }
    let now = ANNOTATE.load(Ordering::SeqCst);
    if now == 0 || a.get_webview_window("canvas").map(|w| !w.is_visible().unwrap_or(false)).unwrap_or(true) {
        remember_front();
        *CANVAS_BG.lock().unwrap() = None;
        LIVE.store(true, Ordering::SeqCst);
        let (mp, ms, _) = (*REC_SCREEN.lock().unwrap()).or_else(|| screen_here(&a)).ok_or("No screen to draw on.")?;
        let w = window(&a, "canvas", "canvas.html", true).ok_or("The pen didn't come out.")?;
        let _ = w.set_ignore_cursor_events(false);
        let _ = w.set_position(mp);
        let _ = w.set_size(ms);
        #[cfg(target_os = "macos")]
        crate::cg::float_above_all(&a, &w, 101);
        ANNOTATE.store(1, Ordering::SeqCst);
        let _ = w.emit("ck://canvas", WHEEL_SEQ.fetch_add(1, Ordering::SeqCst) + 1);
        let _ = w.show();
        focus_hard(&w);
    } else if let Some(w) = a.get_webview_window("canvas") {
        let drawing = now != 1;
        let _ = w.set_ignore_cursor_events(!drawing);
        ANNOTATE.store(if drawing { 1 } else { 2 }, Ordering::SeqCst);
        let _ = w.emit("ck://canvas-live", drawing);
        if drawing {
            focus_hard(&w);
        } else {
            give_back();
        }
    }
    pill_raise();
    pill_update();
    Ok(ANNOTATE.load(Ordering::SeqCst))
}

/// The recording stopped: what was drawn over it goes too.
fn annotate_end() {
    if ANNOTATE.swap(0, Ordering::SeqCst) == 0 {
        return;
    }
    LIVE.store(false, Ordering::SeqCst);
    if let Some(w) = app().and_then(|a| a.get_webview_window("canvas")) {
        let _ = w.set_ignore_cursor_events(false);
        let _ = w.emit("ck://canvas-live", false);
        crate::shape::hide(&w);
    }
}

#[tauri::command]
pub fn catgpt_note(text: String) -> Result<Item, String> {
    let t = text.trim();
    if t.is_empty() {
        return Err("The note is empty.".into());
    }
    let t: String = t.chars().take(20_000).collect();
    Ok(add(Item {
        id: new_id(),
        kind: "note".into(),
        name: t.lines().next().unwrap_or("Note").chars().take(60).collect(),
        bytes: t.len() as u64,
        text: t,
        added: now_ms() / 1000,
        ..Default::default()
    }))
}

/// A note's words changed (the peek editor on the island and in the CatGPT app). An empty
/// note goes away.
#[tauri::command]
pub fn catgpt_note_set(id: String, text: String) -> Result<Option<Item>, String> {
    let t: String = text.trim_end().chars().take(20_000).collect();
    let mut list = ITEMS.lock().unwrap();
    let Some(pos) = list.iter().position(|i| i.id == id && i.kind == "note") else { return Err("That note isn't there any more.".into()) };
    if t.trim().is_empty() {
        list.remove(pos);
        save(&list);
        drop(list);
        emit();
        return Ok(None);
    }
    let it = &mut list[pos];
    it.name = t.trim().lines().next().unwrap_or("Note").chars().take(60).collect();
    it.bytes = t.len() as u64;
    it.text = t;
    let out = it.clone();
    save(&list);
    drop(list);
    emit();
    Ok(Some(out))
}

/// Copy the ones picked, to paste anywhere: the files (screenshots, drawings, recordings and
/// files) as files, the notes' words as text. Returns what went, in words.
#[tauri::command]
pub fn catgpt_copy(ids: Vec<String>) -> Result<String, String> {
    let list = items();
    let chosen: Vec<&Item> = ids.iter().filter_map(|id| list.iter().find(|i| &i.id == id)).collect();
    let files: Vec<String> = chosen.iter().filter(|i| i.kind != "note" && Path::new(&i.path).exists()).map(|i| i.path.clone()).collect();
    let text: String = chosen.iter().filter(|i| i.kind == "note").map(|i| i.text.as_str()).collect::<Vec<_>>().join("\n\n");
    if files.is_empty() && text.is_empty() {
        return Err("Pick something to copy first.".into());
    }
    if !crate::win::clipboard_write_mixed(&files, &text) {
        return Err("The clipboard is busy; try again.".into());
    }
    let mut said = Vec::new();
    if !files.is_empty() {
        said.push(if files.len() == 1 { "1 file".to_string() } else { format!("{} files", files.len()) });
    }
    if !text.is_empty() {
        said.push(if chosen.iter().filter(|i| i.kind == "note").count() == 1 { "a note".into() } else { "the notes".into() });
    }
    Ok(format!("Copied {}", said.join(" and ")))
}

/// Files dropped on CatGPT or picked: copied into its folder (so the originals stay put).
#[tauri::command]
pub fn catgpt_add_files(paths: Vec<String>) -> Result<Vec<Item>, String> {
    let mut out = Vec::new();
    for p in paths.into_iter().take(20) {
        let src = PathBuf::from(&p);
        let Ok(meta) = std::fs::metadata(&src) else { continue };
        if !meta.is_file() {
            continue;
        }
        if meta.len() > 200 * 1024 * 1024 {
            return Err(format!("{} is over 200 MB.", src.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()));
        }
        let name = src.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "file".into());
        let sub = folder("files").join(new_id());
        let _ = std::fs::create_dir_all(&sub);
        let dst = sub.join(&name);
        std::fs::copy(&src, &dst).map_err(|e| e.to_string())?;
        let d = dst.to_string_lossy().to_string();
        out.push(add(Item { id: new_id(), kind: "file".into(), name, bytes: meta.len(), path: d, added: now_ms() / 1000, ..Default::default() }));
    }
    Ok(out)
}

#[tauri::command]
pub async fn catgpt_pick_files(app: AppHandle) -> Result<Vec<Item>, String> {
    use tauri_plugin_dialog::DialogExt;
    let picked = app.dialog().file().set_title("Add to the CatGPT basket").blocking_pick_files();
    let paths: Vec<String> = picked.unwrap_or_default().into_iter().filter_map(|f| f.into_path().ok()).map(|p| p.to_string_lossy().to_string()).collect();
    catgpt_add_files(paths)
}

fn remove_files(i: &Item) {
    if i.path.is_empty() {
        return;
    }
    let p = Path::new(&i.path);
    let _ = std::fs::remove_file(p);
    if i.kind == "rec" {
        let _ = std::fs::remove_dir_all(p.with_extension(""));
    }
    if i.kind == "file" {
        if let Some(parent) = p.parent() {
            let _ = std::fs::remove_dir(parent);
        }
    }
}

#[tauri::command]
pub fn catgpt_remove(ids: Vec<String>) {
    {
        let mut list = ITEMS.lock().unwrap();
        for i in list.iter().filter(|i| ids.contains(&i.id)) {
            remove_files(i);
        }
        list.retain(|i| !ids.contains(&i.id));
        save(&list);
    }
    emit();
}

/// Empty the basket and CatGPT's whole folder.
#[tauri::command]
pub fn catgpt_clear() -> Result<(), String> {
    if RECORDING.lock().map(|r| r.is_some()).unwrap_or(false) {
        return Err("Stop the recording first.".into());
    }
    ITEMS.lock().unwrap().clear();
    let d = dir();
    if d.exists() {
        std::fs::remove_dir_all(&d).map_err(|e| e.to_string())?;
    }
    emit();
    Ok(())
}

/// Open a thing from the basket with its own app, or (`reveal`) show it in Cat Finder.
#[tauri::command]
pub fn catgpt_open_item(app: AppHandle, id: String, reveal: bool) -> Result<(), String> {
    let it = items().into_iter().find(|i| i.id == id).ok_or("That's gone from the basket.")?;
    if reveal {
        crate::finder::open(&app, Some(it.path.clone()));
        Ok(())
    } else {
        crate::win::open_path(&it.path)
    }
}

/// Open the folder CatGPT keeps things in. With ids that all live in one folder (say, only
/// recordings), that folder; otherwise the folder that holds them all (screenshots,
/// recordings, drawings and files each have their own inside it).
#[tauri::command]
pub fn catgpt_open_folder(ids: Option<Vec<String>>) -> Result<(), String> {
    let all = items();
    let mut parents: Vec<PathBuf> = ids
        .unwrap_or_default()
        .iter()
        .filter_map(|id| all.iter().find(|i| &i.id == id))
        .filter(|i| !i.path.is_empty())
        .filter_map(|i| Path::new(&i.path).parent().map(|p| p.to_path_buf()))
        .collect();
    parents.sort();
    parents.dedup();
    let target = match parents.as_slice() {
        [one] if one.is_dir() => one.clone(),
        _ => {
            for k in ["shots", "recordings"] {
                let _ = folder(k);
            }
            dir()
        }
    };
    crate::log(&format!("catgpt: opening the folder {}", target.display()));
    crate::win::open_path(&target.to_string_lossy())
}

/// A picture from the basket as a data: URL (for the thumbnails), or one of a recording's stills.
#[tauri::command]
pub fn catgpt_image(id: String, frame: Option<usize>) -> Option<String> {
    let it = items().into_iter().find(|i| i.id == id)?;
    let p = match it.kind.as_str() {
        "rec" => it.frames.get(frame.unwrap_or(0)).cloned()?,
        "shot" | "canvas" => it.path.clone(),
        "file" if is_picture(&it.path) => it.path.clone(),
        _ => return None,
    };
    data_url(Path::new(&p))
}

fn is_picture(p: &str) -> bool {
    let l = p.to_lowercase();
    [".png", ".jpg", ".jpeg", ".gif", ".webp", ".bmp"].iter().any(|e| l.ends_with(e))
}

#[tauri::command]
pub async fn catgpt_send(req: SendReq) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let r = send_blocking(req);
        if let Err(e) = &r {
            crate::log(&format!("catgpt send: {e}"));
        }
        r
    })
    .await
    .map_err(|e| e.to_string())?
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Recent {
    pub title: String,
    /// Where to send: "recent:N" or "chat:<id>".
    pub dest: String,
}

/// The CatGPT app: open a chat (a new one, the one that's open, or a recent one) without
/// sending anything.
#[tauri::command]
pub async fn hub_open_chat(app: String, dest: String, web: bool) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        SEND_WEB.store(web || app == "gemini", Ordering::SeqCst);
        let which = match app.as_str() {
            "chatgpt" => "chatgpt",
            "gemini" => "gemini",
            _ => "claude",
        };
        open_chat(which, if dest.is_empty() { "new" } else { &dest }, "").map(|_| ())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Recent chats to pick from on the go.
#[tauri::command]
pub async fn catgpt_recent(app: String) -> Vec<Recent> {
    tauri::async_runtime::spawn_blocking(move || recent_chats(&app)).await.unwrap_or_default()
}

fn recent_chats(which: &str) -> Vec<Recent> {
    if which == "gemini" {
        return Vec::new();
    }
    if which == "chatgpt" {
        // The ChatGPT app opens its six most recent chats with ⌘⌥1–6 / Ctrl+Alt+1–6.
        return (1..=6).map(|n| Recent { title: format!("Recent chat {n}"), dest: format!("recent:{n}") }).collect();
    }
    crate::cg::claude_recent().into_iter().map(|(title, id)| Recent { title, dest: format!("chat:{id}") }).collect()
}

#[tauri::command]
pub fn catgpt_wheel_open() {
    wheel();
}

/// The release check (--dock-test): every part once, each result in the log.
pub fn ci_test() {
    CI.store(true, Ordering::Relaxed);
    crate::log(&format!("catgpt: {}", self_test()));
    #[cfg(windows)]
    ci_glass();
    match shot_blocking() {
        Ok(i) => {
            crate::log(&format!("catgpt: screenshot {}x{} {} KB", i.w, i.h, i.bytes / 1000));
            catgpt_remove(vec![i.id]);
        }
        Err(e) => crate::log(&format!("catgpt: screenshot failed: {e}")),
    }
    let vis = |l: &str| app().and_then(|a| a.get_webview_window(l)).and_then(|w| w.is_visible().ok()).unwrap_or(false);
    let t = Instant::now();
    wheel();
    let mut shown = false;
    while t.elapsed() < Duration::from_secs(6) && !shown {
        std::thread::sleep(Duration::from_millis(200));
        shown = vis("catgpt");
    }
    crate::log(&format!("catgpt: wheel shown {shown} after {} ms", t.elapsed().as_millis()));
    std::thread::sleep(Duration::from_millis(800));
    ci_picture("wheel");
    CI.store(false, Ordering::Relaxed);
    catgpt_wheel_hide(false);
    CI.store(true, Ordering::Relaxed);
    let c = canvas_open(true);
    std::thread::sleep(Duration::from_secs(3));
    crate::log(&format!("catgpt: canvas shown {} {:?}", vis("canvas"), c.err()));
    catgpt_canvas_close(false);
    match record_start() {
        Ok(()) => {
            std::thread::sleep(Duration::from_secs(4));
            crate::log(&format!("catgpt: recording pill shown {}", vis("rec")));
            ci_picture("rec-on");
            match record_stop() {
                Ok(i) => {
                    crate::log(&format!("catgpt: recording {:.1} s, {} KB, {} stills, {}x{}", i.secs, i.bytes / 1000, i.frames.len(), i.w, i.h));
                    catgpt_remove(vec![i.id]);
                }
                Err(e) => crate::log(&format!("catgpt: recording failed to stop: {e}")),
            }
        }
        Err(e) => crate::log(&format!("catgpt: recording failed to start: {e}")),
    }
    // After Stop the pill must be gone; after closing, no switcher may linger.
    std::thread::sleep(Duration::from_millis(1200));
    crate::log(&format!("catgpt: recording pill after stop shown {}", vis("rec")));
    if let Some(a) = app() {
        crate::switcher::switch_try(a.clone());
        std::thread::sleep(Duration::from_millis(1500));
        crate::switcher::ci_close();
        std::thread::sleep(Duration::from_millis(1200));
        crate::log(&format!("catgpt: switcher after close shown {}", a.get_webview_window("switch").and_then(|w| w.is_visible().ok()).unwrap_or(false)));
    }
    ci_picture("after");
    // 1.12: the cat bow and an animated pointer.
    // The Start menu's apps, read natively (no PowerShell): the test PC has Settings and friends.
    #[cfg(windows)]
    {
        let apps = crate::win::start_apps();
        let known = apps.iter().filter(|(n, _)| ["settings", "notepad", "calculator", "paint", "file explorer", "command prompt"].contains(&n.to_lowercase().as_str())).count();
        crate::log(&format!("catgpt: start apps {} (known {}), first id {}", apps.len(), known, apps.first().map(|(_, id)| id.as_str()).unwrap_or("-")));
    }
    // 2.1: the Cat Island sits at the top centre, clipped to itself; the music card reads Windows' media list.
    crate::log(&format!("catgpt: island shown {} music {}", vis("island"), crate::media::media_now().map(|m| m.title).unwrap_or_else(|| "none".into())));
    ci_picture("island");
    // 2.4: the Cat Dock along the bottom, with File Explorer and the browser on it.
    crate::appdock::set_settings(&catkey_core::config::AppDockSettings { pinned: crate::appdock::starter_pins(), seeded: true, ..Default::default() });
    std::thread::sleep(Duration::from_secs(3));
    let d = crate::appdock::appdock_info();
    crate::log(&format!("catgpt: appdock shown {} apps {} open {}", vis("appdock"), d.apps.len(), d.apps.iter().filter(|a| !a.windows.is_empty()).count()));
    ci_picture("appdock");
    // 2.9: Windows keeps the bar's room itself (no fighting over the work area), the apps'
    // tray icons come to Cat Key's own tray, and the apps pinned to Windows' taskbar come over.
    #[cfg(windows)]
    {
        std::thread::sleep(Duration::from_secs(2));
        let icons = crate::systray::list();
        crate::log(&format!(
            "catgpt: taskbar replaced {} screen {:?} work area {:?} tray {} icons {} [{}] windows pins [{}]",
            crate::taskbar::replacing(),
            crate::taskbar::monitor_rect(),
            crate::taskbar::work_rect(),
            crate::systray::active(),
            icons.len(),
            icons.iter().map(|i| format!("{} ({}{})", i.tip.lines().next().unwrap_or(""), i.exe, if i.icon.is_some() { ", icon" } else { "" })).collect::<Vec<_>>().join("; "),
            crate::appdock::windows_taskbar_pins().iter().map(|p| p.name.clone()).collect::<Vec<_>>().join(", ")
        ));
    }
    // 2.5: the desktop widgets (at the back, so only what the windows leave uncovered shows).
    crate::widgets::set_settings(&catkey_core::config::WidgetSettings::default());
    std::thread::sleep(Duration::from_secs(3));
    crate::log(&format!("catgpt: widgets shown {} todos {}", vis("widgets"), crate::widgets::widgets_todos().len()));
    // 2.6: the live wallpaper (Moon roof), with Cat Key's window out of the way for the picture.
    crate::wallpaper::set_settings(&catkey_core::config::WallpaperSettings { on: true, ..Default::default() });
    let main = app().and_then(|a| a.get_webview_window("main"));
    if let Some(m) = &main {
        let _ = m.minimize();
    }
    std::thread::sleep(Duration::from_secs(8));
    crate::log(&format!("catgpt: wallpaper shown {}", vis("wallpaper")));
    ci_picture("wallpaper");
    // 2.8: Cat Start over the wallpaper, then Cat Finder, the island's control centre and the web.
    // 2.10.1: when the cat's colour changes, Cat Start (even while hidden) and Cat Finder take it.
    let colour = |label: &str| {
        if let Some(w) = app().and_then(|a| a.get_webview_window(label)) {
            let _ = w.eval("window.__TAURI__.core.invoke('page_log', { msg: 'colour ' + getComputedStyle(document.documentElement).getPropertyValue('--ac').trim() })");
        }
    };
    crate::catstart::toggle();
    std::thread::sleep(Duration::from_secs(4));
    crate::log(&format!("catgpt: cat start shown {}", vis("catstart")));
    colour("catstart");
    if let Some(a) = app() {
        crate::catstart::catstart_hide(a.clone());
    }
    std::thread::sleep(Duration::from_secs(1));
    if let Some(m) = &main {
        let _ = m.eval("(() => { try { const u = JSON.parse(localStorage.getItem('catkey.ui.now') || '{}'); u.vars = Object.assign({}, u.vars, { '--ac': '#5EB1FF', '--act': '#BFE0FF', '--acs': 'rgba(94,177,255,.16)', '--glow': 'rgba(94,177,255,.35)' }); localStorage.setItem('catkey.ui.now', JSON.stringify(u)); window.__TAURI__.event.emit('ck://look', null); } catch (e) {} })()");
    }
    std::thread::sleep(Duration::from_secs(2));
    crate::log("catgpt: the cat's colour is now #5EB1FF");
    colour("catstart");
    crate::catstart::toggle();
    std::thread::sleep(Duration::from_secs(3));
    colour("catstart");
    ci_picture("catstart");
    // Cat Start knows every app Windows' own Start lists (Store apps too), with their icons.
    #[cfg(windows)]
    {
        let (all, own, sample, icon) = crate::catstart::ci_apps();
        crate::log(&format!("catgpt: clicks: cat start has {all} apps, {own} of them from Windows' own list (like {sample}, icon {icon})"));
        crate::log(&format!("catgpt: clicks: cat start lists Windows' own apps {}", own > 0 && icon));
    }
    if let Some(a) = app() {
        crate::catstart::catstart_hide(a.clone());
        crate::finder::open(&a, None);
        std::thread::sleep(Duration::from_secs(4));
        crate::log(&format!("catgpt: cat finder shown {}", vis("finder")));
        colour("finder");
        ci_picture("finder");
        let c = crate::control::all();
        crate::log(&format!("catgpt: controls volume {:?} muted {} brightness {:?} wifi {:?} bluetooth {:?}", c.volume, c.muted, c.brightness, c.wifi, c.bluetooth));
        if let Some(f) = a.get_webview_window("finder") {
            let _ = f.close();
        }
        crate::islandweb::open(&a, Some("https://en.m.wikipedia.org/wiki/Cat".into()));
        std::thread::sleep(Duration::from_secs(6));
        crate::log(&format!("catgpt: island web shown {} page {}", vis("islandweb"), vis("islandpage")));
        ci_picture("islandweb");
        crate::islandweb::close(&a);
    }
    if let Some(m) = &main {
        let _ = m.unminimize();
    }
    crate::wallpaper::set_settings(&catkey_core::config::WallpaperSettings { on: false, ..Default::default() });
    crate::switcher::set_settings(&catkey_core::config::SwitcherSettings { on: true, spot: "top-left".into(), delay_ms: 150, bow: true, peek: "paw".into(), alt_tab: true, alt_tab_peek: true, alt_tab_glass: false, alt_tab_swipe: true, summon: "auto".into() });
    std::thread::sleep(Duration::from_secs(3));
    crate::log(&format!("catgpt: bow shown {}", vis("bow")));
    ci_picture("bow");
    crate::switcher::set_settings(&catkey_core::config::SwitcherSettings::default());
    #[cfg(windows)]
    {
        crate::cursors::set_style(9, false);
        std::thread::sleep(Duration::from_secs(2));
        crate::cursors::set_style(0, false);
        std::thread::sleep(Duration::from_millis(500));
    }
    let apps = detect_apps();
    crate::log(&format!("catgpt: apps {}", apps.iter().map(|a| format!("{}={}", a.id, a.installed)).collect::<Vec<_>>().join(" ")));
    #[cfg(windows)]
    ci_clicks();
}

/// The release check only: the Cat Taskbar's Start and Cat Finder buttons pressed the way the
/// page presses them (a command sent from the page, not a call from this thread), and after
/// each one: does the app still answer, do its pages still reach it, do pictures still load?
/// Every question here has a time limit, so an app that stopped answering can't stop the check.
#[cfg(windows)]
fn ci_clicks() {
    use std::sync::mpsc::channel;
    let Some(a) = app() else { return };
    let answers = |what: &str| -> bool {
        let (tx, rx) = channel();
        let a2 = a.clone();
        spawn!(move || {
            let (tx2, rx2) = channel();
            let _ = a2.run_on_main_thread(move || {
                let _ = tx2.send(());
            });
            let _ = tx.send(rx2.recv_timeout(Duration::from_secs(3)).is_ok());
        });
        let ok = rx.recv_timeout(Duration::from_secs(4)).unwrap_or(false);
        crate::log(&format!("catgpt: clicks: after {what}, the app's own thread still ticks {ok}"));
        ok
    };
    let shown = |label: &'static str| -> String {
        let (tx, rx) = channel();
        let a2 = a.clone();
        spawn!(move || {
            let _ = tx.send(a2.get_webview_window(label).map(|w| w.is_visible().unwrap_or(false)));
        });
        match rx.recv_timeout(Duration::from_secs(3)) {
            Ok(Some(v)) => format!("shown {v}"),
            Ok(None) => "no window".into(),
            Err(_) => "no answer in 3 s".into(),
        }
    };
    let page = |label: &str, js: &str| {
        if let Some(w) = a.get_webview_window(label) {
            let _ = w.eval(js);
        }
    };
    // Each page says whether it can still reach the app, and whether a picture still loads.
    let pulse = |tag: &str| {
        for label in ["main", "appdock"] {
            page(label, &format!("(() => {{ const I = window.__TAURI__.core.invoke; I('page_log', {{ msg: 'clicks: {tag}: this page reaches the app' }}); const im = new Image(); im.onload = () => I('page_log', {{ msg: 'clicks: {tag}: a picture loaded' }}); im.onerror = () => I('page_log', {{ msg: 'clicks: {tag}: a picture did NOT load' }}); im.src = 'assets/art/thumbs/crew.webp?' + Date.now(); }})()"));
        }
    };
    pulse("before");
    std::thread::sleep(Duration::from_secs(2));
    // The Start button with no Cat Start window yet (as on the first click after starting).
    if let Some(w) = a.get_webview_window("catstart") {
        let _ = w.destroy();
    }
    std::thread::sleep(Duration::from_secs(2));
    crate::log(&format!("catgpt: clicks: Cat Start before the click: {}", shown("catstart")));
    page("appdock", "window.__TAURI__.core.invoke('catstart_toggle')");
    std::thread::sleep(Duration::from_secs(6));
    let ok1 = answers("the Start button");
    crate::log(&format!("catgpt: clicks: Cat Start after the Start button: {}", shown("catstart")));
    ci_picture("click-start");
    // Cat Start finds Windows' own places and your files, and opens Windows' own Start.
    page("catstart", "(async () => { const I = window.__TAURI__.core.invoke; const s = await I('catstart_system'); const f = await I('catstart_files', { q: 'catkey' }); I('page_log', { msg: 'clicks: Cat Start knows ' + s.length + ' system places, files for catkey: ' + f.length }); })()");
    std::thread::sleep(Duration::from_secs(3));
    #[cfg(windows)]
    {
        page("catstart", "window.__TAURI__.core.invoke('catstart_windows_start')");
        std::thread::sleep(Duration::from_millis(1800));
        crate::log(&format!("catgpt: clicks: Windows' own Start: in front {}", crate::win::front_window()));
        ci_picture("windows-start");
        std::thread::sleep(Duration::from_secs(6));
        crate::log(&format!("catgpt: clicks: Windows' own Start 8 s later: in front {}", crate::win::front_window()));
        crate::win::tap_key(0x1B, false);
        std::thread::sleep(Duration::from_secs(1));
        // A text box on the island takes the keyboard while another app is in front.
        page("island", "(async () => { const I = window.__TAURI__.core.invoke; const i = document.createElement('input'); i.type = 'text'; i.id = 'ci-type'; document.body.append(i); i.focus(); await I('island_keys', { on: true }); })()");
        std::thread::sleep(Duration::from_millis(1200));
        crate::log(&format!("catgpt: clicks: island typing: in front {}", crate::win::front_window()));
        for k in [0x43u16, 0x41, 0x54] {
            crate::win::tap_key(k, false);
        }
        std::thread::sleep(Duration::from_millis(600));
        page("island", "(() => { const i = document.getElementById('ci-type'); window.__TAURI__.core.invoke('page_log', { msg: 'catgpt: clicks: island typing got [' + (i ? i.value : '?') + ']' }); i?.remove(); window.__TAURI__.core.invoke('island_keys', { on: false }); })()");
        std::thread::sleep(Duration::from_millis(800));
        // The volume keys go to the island: it changes the volume itself (and shows it).
        let before = crate::control::volume(None, None);
        crate::log(&format!("catgpt: clicks: island volume: here {}, volume before {:?}", crate::island::volume_here(), before));
        crate::island::volume_key(0xAF);
        std::thread::sleep(Duration::from_millis(700));
        ci_picture("island-volume");
        crate::log(&format!("catgpt: clicks: island volume: after a volume-up key {:?}", crate::control::volume(None, None)));
        crate::island::volume_key(0xAE);
        std::thread::sleep(Duration::from_millis(500));
        // Notifications: Windows' list reads.
        {
            let n = tauri::async_runtime::block_on(crate::notify::notices_list());
            crate::log(&format!("catgpt: clicks: notifications: {} read, problem {:?}", n.items.len(), n.problem));
        }
        // Drift: a window becomes a bubble, and comes back out of it: where it was, next to
        // the bubble, from the Drift button, and on its own when it's opened another way.
        if let Ok(mut np) = std::process::Command::new("notepad.exe").spawn() {
            use crate::drift::{ci_back, ci_bubble, ci_bubbles, ci_button, ci_button_click, ci_front, ci_window};
            let wait = |ms: u64| std::thread::sleep(Duration::from_millis(ms));
            wait(2500);
            let first = ci_front();
            crate::log(&format!("catgpt: clicks: drift: in front {} ({:?})", crate::win::front_window(), first));
            if let Some((key, r0)) = first {
                let near = |a: (f64, f64, f64, f64), b: (i32, i32, i32, i32)| (a.0 as i32 - b.0).abs() <= 2 && (a.1 as i32 - b.1).abs() <= 2 && (a.2 as i32 - b.2).abs() <= 2 && (a.3 as i32 - b.3).abs() <= 2;
                let rect = |k: i64| crate::drift::ci_rect(k).map(|r| (r.0 as i32, r.1 as i32, r.2 as i32, r.3 as i32));
                wait(800);
                let (btn, on) = ci_button();
                crate::log(&format!("catgpt: clicks: drift: the button shows {btn}, on this window {}", on == key));
                // 1. The shortcut: into a bubble, the window minimised (the taskbar keeps it).
                crate::drift::drift_front();
                wait(1500);
                let b = ci_bubbles();
                let id = b.first().map(|b| b.0).unwrap_or(0);
                let bub = ci_bubble(&format!("drift-{id}"));
                crate::log(&format!("catgpt: clicks: drift: bubbles {}, its window {bub}; the window {}", b.len(), ci_window(key)));
                crate::log(&format!("catgpt: clicks: drift: bubble shows {}", b.len() == 1 && bub.starts_with("showing true, shaped, on top true")));
                ci_picture("drift-bubble");
                // 2. A click on it: back where it was, at its size, in front.
                ci_back(id, false);
                wait(1500);
                let r1 = rect(key);
                crate::log(&format!("catgpt: clicks: drift: back: bubbles {}, the window {}", ci_bubbles().len(), ci_window(key)));
                crate::log(&format!("catgpt: clicks: drift: back where it was {}", r1.is_some_and(|r| near(r0, r)) && ci_bubbles().is_empty()));
                ci_picture("drift-back");
                // 3. The Drift button, then back next to the bubble.
                wait(900);
                let (btn, on) = ci_button();
                ci_button_click();
                wait(1500);
                let b = ci_bubbles();
                crate::log(&format!("catgpt: clicks: drift: the button (showing {btn}, on it {}): bubbles {}", on == key, b.len()));
                if let Some(&(id, _, bx, by, side)) = b.first() {
                    ci_back(id, true);
                    wait(1500);
                    let r2 = rect(key);
                    let beside = r2.is_some_and(|r| {
                        let (x, y, w, h) = (r.0 as f64, r.1 as f64, r.2 as f64, r.3 as f64);
                        let apart = x + w <= bx + 2.0 || x >= bx + side - 2.0 || y + h <= by + 2.0 || y >= by + side - 2.0;
                        let close = (bx - (x + w)).abs() < 60.0 || (x - (bx + side)).abs() < 60.0 || (by - (y + h)).abs() < 60.0 || (y - (by + side)).abs() < 60.0;
                        apart && close
                    });
                    crate::log(&format!("catgpt: clicks: drift: beside: bubble at {bx:.0},{by:.0} ({side:.0}), the window {}", ci_window(key)));
                    crate::log(&format!("catgpt: clicks: drift: next to the bubble {beside}"));
                    ci_picture("drift-beside");
                }
                // 4. Opened another way (the switcher, the taskbar): its bubble goes by itself.
                wait(600);
                crate::drift::drift_front();
                wait(2200);
                let had = ci_bubbles().len();
                crate::win::switch_to(&(key as usize).to_string(), false);
                wait(1500);
                crate::log(&format!("catgpt: clicks: drift: opened another way, bubbles {had} then {}; the window {}", ci_bubbles().len(), ci_window(key)));
                crate::log(&format!("catgpt: clicks: drift: its bubble went by itself {}", had == 1 && ci_bubbles().is_empty()));
                // 5. Cat Key's own Alt+Tab: with another window in front, Alt+Tab shows the row, and
                // letting go of Alt goes back to Notepad.
                if let Ok(mut other) = std::process::Command::new("charmap.exe").spawn() {
                    wait(2500);
                    // The other window in front, Notepad right behind it.
                    let list = crate::win::switch_windows();
                    let others: Vec<String> = list.iter().filter(|i| i.id != (key as usize).to_string()).map(|i| i.id.clone()).collect();
                    crate::win::switch_to(&(key as usize).to_string(), false);
                    wait(500);
                    if let Some(o) = others.first() {
                        crate::win::switch_to(o, false);
                        wait(700);
                    }
                    let before = ci_front().map(|f| f.0).unwrap_or(0);
                    crate::log(&format!("catgpt: clicks: alt+tab: windows open: {}", crate::win::switch_windows().iter().map(|i| format!("{}{}", i.app, if i.front { "*" } else { "" })).collect::<Vec<_>>().join(", ")));
                    let real = |vk: u16, up: bool| unsafe {
                        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP};
                        let k = INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, wScan: 0, dwFlags: if up { KEYEVENTF_KEYUP } else { 0 }, time: 0, dwExtraInfo: 0 } } };
                        SendInput(1, &k, std::mem::size_of::<INPUT>() as i32);
                    };
                    crate::hook::set_test_keys(true);
                    real(0xA4, false);
                    wait(80);
                    real(0x09, false);
                    real(0x09, true);
                    wait(900);
                    let (row, up, peek) = crate::alttab::ci_state();
                    ci_picture("alt-tab");
                    real(0xA4, true);
                    wait(1200);
                    crate::hook::set_test_keys(false);
                    let after = ci_front().map(|f| f.0).unwrap_or(0);
                    let (row_after, up_after, _) = crate::alttab::ci_state();
                    crate::log(&format!("catgpt: clicks: alt+tab: another window in front {}, the row showing {row} (a row up {up}, a peek of the window {peek}); after Alt: showing {row_after}, up {up_after}, in front {}", before != key && before != 0, crate::win::front_window()));
                    crate::log(&format!("catgpt: clicks: alt+tab: the row shows {}", row && up));
                    crate::log(&format!("catgpt: clicks: alt+tab: with a peek {peek}"));
                    crate::log(&format!("catgpt: clicks: alt+tab: the last row {}", crate::alttab::ci_last()));
                    crate::log(&format!("catgpt: clicks: alt+tab: switched back {}", after == key && !row_after && !up_after));
                    // A touchpad swipe (the shortcut it presses): the row comes up, and switches by
                    // itself once the fingers are still.
                    for (vk, up) in [(0xA2, false), (0xA4, false), (0xA0, false), (0x7B, false), (0x7B, true), (0xA0, true), (0xA4, true), (0xA2, true)] {
                        real(vk, up);
                    }
                    wait(350);
                    let (row, up, _) = crate::alttab::ci_state();
                    wait(1500);
                    let now = ci_front().map(|f| f.0).unwrap_or(0);
                    let (row_after, _, _) = crate::alttab::ci_state();
                    crate::log(&format!("catgpt: clicks: alt+tab: a swipe: the row showing {row} (up {up}), then showing {row_after}, in front {}; the last row {}", crate::win::front_window(), crate::alttab::ci_last()));
                    crate::log(&format!("catgpt: clicks: alt+tab: a swipe switches {}", row && !row_after && now == before && now != key));
                    // Three fingers on the trackpad (what the trackpad reader sends): slide one
                    // window along, lift, and that one comes to the front.
                    let from = ci_front().map(|f| f.0).unwrap_or(0);
                    crate::alttab::pad(Some(1));
                    wait(400);
                    let (row, up, _) = crate::alttab::ci_state();
                    crate::alttab::pad(None);
                    wait(1200);
                    let to = ci_front().map(|f| f.0).unwrap_or(0);
                    let (row_after, _, _) = crate::alttab::ci_state();
                    crate::log(&format!("catgpt: clicks: alt+tab: trackpad: the row showing {row} (up {up}), after lifting showing {row_after}, in front {}; the last row {}", crate::win::front_window(), crate::alttab::ci_last()));
                    crate::log(&format!("catgpt: clicks: alt+tab: the trackpad switches {}", row && !row_after && to != from && to != 0));
                    let _ = other.kill();
                    wait(400);
                }
            }
            crate::drift::bring_all_back();
            wait(800);
            let _ = np.kill();
            // A Store notepad isn't the process started: close its window too.
            if let Some((key, _)) = ci_front() {
                if crate::win::front_window().to_lowercase().contains("notepad") {
                    crate::win::switch_close(&(key as usize).to_string());
                }
            }
        }
        // A Windows key the hook never saw: Windows' own Start opens, and Cat Start replaces it.
        if let Some(w) = a.get_webview_window("catstart") {
            let _ = w.hide();
        }
        std::thread::sleep(Duration::from_millis(600));
        crate::win::tap_key(0x5B, true);
        std::thread::sleep(Duration::from_millis(2200));
        crate::log(&format!("catgpt: clicks: uninvited Windows Start: Cat Start {}, in front {}", shown("catstart"), crate::win::front_window()));
        ci_picture("uninvited-start");
        page("catstart", "window.__TAURI__.core.invoke('catstart_hide')");
        std::thread::sleep(Duration::from_millis(600));
    }
    pulse("after Start");
    std::thread::sleep(Duration::from_secs(2));
    page("appdock", "window.__TAURI__.core.invoke('catstart_hide')");
    // The Cat Finder button.
    page("appdock", "window.__TAURI__.core.invoke('appdock_finder')");
    std::thread::sleep(Duration::from_secs(6));
    let ok2 = answers("the Cat Finder button");
    crate::log(&format!("catgpt: clicks: Cat Finder after its button: {}", shown("finder")));
    ci_picture("click-finder");
    pulse("after Finder");
    std::thread::sleep(Duration::from_secs(2));
    // 2.14.1: the CatGPT app, opened the way its button on the CatGPT page opens it (2.14.0
    // made its window on the app's own thread, and everything stopped).
    page("main", "window.__TAURI__.core.invoke('hub_open', { view: 'terminal' })");
    std::thread::sleep(Duration::from_secs(6));
    let ok3 = answers("the CatGPT app button");
    crate::log(&format!("catgpt: clicks: CatGPT app after its button: {}", shown("catgpt-hub")));
    ci_picture("click-catgpt-app");
    pulse("after CatGPT");
    std::thread::sleep(Duration::from_secs(2));
    if let Some(w) = a.get_webview_window("catgpt-hub") {
        let _ = w.hide();
    }
    // 2.11: Cat Finder sent to a file (as a recording's "Show in Cat Finder" does): its
    // folder, with the file picked.
    let logf = crate::app::config_dir().join("catkey.log").to_string_lossy().replace('\\', "\\\\");
    page("main", &format!("window.__TAURI__.core.invoke('finder_open', {{ path: '{logf}' }})"));
    std::thread::sleep(Duration::from_secs(4));
    page("finder", "window.__TAURI__.core.invoke('page_log', { msg: 'clicks: Cat Finder picked the file: ' + document.querySelectorAll('.it.sel').length + ', sorted ' + (document.getElementById('c-sort-l')?.textContent || '?') })");
    // The app's first page is your profile, with a way to every other page.
    page("main", "window.__TAURI__.core.invoke('page_log', { msg: 'clicks: ' + (document.querySelector('.go-grid') ? 'the profile page shows' : 'the profile page is MISSING') })");
    // Recording settings go through from a page (the app applies them off its own thread).
    page("main", "window.__TAURI__.core.invoke('catgpt_rec_set', { spot: 'split' })");
    std::thread::sleep(Duration::from_secs(2));
    answers("the recording settings");
    // The island says something.
    crate::island::notice("paw", "Release check: the island speaks");
    std::thread::sleep(Duration::from_secs(1));
    ci_picture("island-note");
    if let Some(f) = a.get_webview_window("finder") {
        let _ = f.close();
    }
    if ok1 && ok2 && ok3 {
        if let Some(f) = a.get_webview_window("finder") {
            let _ = f.close();
        }
        // One of our paintings as the wallpaper.
        crate::wallpaper::set_settings(&catkey_core::config::WallpaperSettings { on: true, source: "art:moon".into(), ..Default::default() });
        if let Some(m) = a.get_webview_window("main") {
            let _ = m.minimize();
        }
        std::thread::sleep(Duration::from_secs(7));
        crate::log(&format!("catgpt: clicks: painting wallpaper: {}", shown("wallpaper")));
        ci_picture("wallpaper-art");
        crate::wallpaper::set_settings(&catkey_core::config::WallpaperSettings { on: false, ..Default::default() });
        if let Some(m) = a.get_webview_window("main") {
            let _ = m.unminimize();
        }
    }
    crate::log("catgpt: clicks: done");
}

/// The release check only: the same round dot in four see-through windows made four ways,
/// side by side in one picture, to see which way shows a box around it on this PC.
#[cfg(windows)]
fn ci_glass() {
    let Some(a) = app() else { return };
    let ways: [(&str, &str, bool, bool, bool); 4] = [
        ("glass-a", "A old", false, false, false),
        ("glass-b", "B old cut", false, true, false),
        ("glass-c", "C new", true, false, false),
        ("glass-d", "D new click-through", true, false, true),
    ];
    let mut made = Vec::new();
    for (i, (label, text, new_way, cut, through)) in ways.into_iter().enumerate() {
        let url = format!("ci-glass.html?t={}&shape={}", text.replace(' ', "%20"), if cut { 1 } else { 0 });
        let b = WebviewWindowBuilder::new(&a, label, WebviewUrl::App(url.into()))
        .additional_browser_args(crate::WEB_ARGS)
            .title("Cat Key check")
            .inner_size(240.0, 240.0)
            .position(20.0 + 250.0 * i as f64, 470.0)
            .decorations(false)
            .shadow(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .resizable(false)
            .focused(false);
        let b = if new_way { b.see_through() } else { b.transparent(true) };
        match b.build() {
            Ok(w) => {
                if through {
                    let _ = w.set_ignore_cursor_events(true);
                }
                made.push(w);
            }
            Err(e) => crate::log(&format!("catgpt: glass {label} failed: {e}")),
        }
    }
    std::thread::sleep(Duration::from_millis(2500));
    ci_picture("glass");
    for w in made {
        let _ = w.destroy();
    }
}

/// The release check only: a picture of the whole screen (the wheel, the Dock…), kept for
/// the run's artifacts so the look can be checked on a real Windows PC.
pub fn ci_picture(name: &str) {
    #[cfg(any(windows, target_os = "linux"))]
    {
        let dir = crate::app::config_dir().join("ci");
        let _ = std::fs::create_dir_all(&dir);
        match crate::cg::screenshot(&dir.join(format!("{name}.jpg")), 1600, 88) {
            Ok((w, h)) => crate::log(&format!("catgpt: picture {name} {w}x{h}")),
            Err(e) => crate::log(&format!("catgpt: picture {name} failed: {e}")),
        }
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    let _ = name;
}

/// What a test run checks: the folder works and a note goes in and out of the basket.
pub fn self_test() -> String {
    match catgpt_note("CatGPT self-test".into()) {
        Ok(it) => {
            let ok = items().iter().any(|i| i.id == it.id);
            catgpt_remove(vec![it.id]);
            format!("basket {}", if ok { "ok" } else { "missing" })
        }
        Err(e) => format!("basket failed: {e}"),
    }
}

// ------------------------------------------------------------------ small helpers

fn data_url(p: &Path) -> Option<String> {
    let bytes = std::fs::read(p).ok()?;
    let mime = match p.extension().and_then(|e| e.to_str()).map(|e| e.to_lowercase()).as_deref() {
        Some("png") => "image/png",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("bmp") => "image/bmp",
        _ => "image/jpeg",
    };
    Some(format!("data:{mime};base64,{}", b64_encode(&bytes)))
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn b64_encode(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        out.push(B64[(n >> 18) as usize & 63] as char);
        out.push(B64[(n >> 12) as usize & 63] as char);
        out.push(if c.len() > 1 { B64[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if c.len() > 2 { B64[n as usize & 63] as char } else { '=' });
    }
    out
}

fn b64_decode(s: &str) -> Option<Vec<u8>> {
    let mut val = [255u8; 256];
    for (i, c) in B64.iter().enumerate() {
        val[*c as usize] = i as u8;
    }
    let mut out = Vec::with_capacity(s.len() / 4 * 3);
    let (mut buf, mut bits) = (0u32, 0u32);
    for c in s.bytes() {
        if c == b'=' || c.is_ascii_whitespace() {
            continue;
        }
        let v = val[c as usize];
        if v == 255 {
            return None;
        }
        buf = buf << 6 | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
            buf &= (1 << bits) - 1;
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_round_trip() {
        for s in [&b""[..], b"a", b"ab", b"abc", b"abcd", b"\x00\xff\x10\x80hello world"] {
            assert_eq!(b64_decode(&b64_encode(s)).unwrap(), s);
        }
        assert_eq!(b64_encode(b"Cat"), "Q2F0");
    }

    #[test]
    fn link_text_is_encoded() {
        assert_eq!(enc("a b&c/ü"), "a%20b%26c%2F%C3%BC");
    }

    #[test]
    fn frames_are_spread() {
        let f: Vec<String> = (0..20).map(|i| i.to_string()).collect();
        let p = pick_frames(&f, 8);
        assert_eq!(p.len(), 8);
        assert_eq!(p.first().unwrap(), "0");
        assert_eq!(p.last().unwrap(), "19");
    }
}

// ------------------------------------------------------------------ the editor

/// Open the editor on a basket item (a screenshot, drawing, picture or recording).
#[tauri::command(async)]
pub fn editor_open(app: AppHandle, id: String) -> Result<(), String> {
    let it = items().into_iter().find(|i| i.id == id).ok_or("That one isn't in the basket any more.")?;
    let url = format!("editor.html?id={}", it.id);
    if let Some(w) = app.get_webview_window("editor") {
        let _ = w.eval(&format!("location.replace({:?})", url));
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
        return Ok(());
    }
    tauri::WebviewWindowBuilder::new(&app, "editor", tauri::WebviewUrl::App(url.into()))
        .additional_browser_args(crate::WEB_ARGS)
        .title("Cat Key · Edit")
        .inner_size(1120.0, 780.0)
        .min_inner_size(760.0, 520.0)
        .center()
        .build()
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct EditorItem {
    pub id: String,
    /// "image" or "video".
    pub kind: &'static str,
    pub name: String,
    pub w: u32,
    pub h: u32,
    pub secs: f64,
}

#[tauri::command]
pub fn editor_item(id: String) -> Option<EditorItem> {
    let it = items().into_iter().find(|i| i.id == id)?;
    let video = it.kind == "rec" || [".mp4", ".webm", ".mov"].iter().any(|e| it.path.to_lowercase().ends_with(e));
    if !video && !(matches!(it.kind.as_str(), "shot" | "canvas") || is_picture(&it.path)) {
        return None;
    }
    Some(EditorItem { id: it.id, kind: if video { "video" } else { "image" }, name: it.name, w: it.w, h: it.h, secs: it.secs })
}

/// The item's file, as bytes (the page makes a blob of it to play or draw on).
#[tauri::command]
pub fn editor_bytes(id: String) -> Result<tauri::ipc::Response, String> {
    let it = items().into_iter().find(|i| i.id == id).ok_or("Not in the basket.")?;
    let bytes = std::fs::read(&it.path).map_err(|e| e.to_string())?;
    Ok(tauri::ipc::Response::new(bytes))
}

/// Keep the edited copy in the basket, next to the original. The body is the file; the
/// `x-name` header is the original's name and `x-ext` the new file's type.
#[tauri::command]
pub fn editor_save(request: tauri::ipc::Request) -> Result<Item, String> {
    let tauri::ipc::InvokeBody::Raw(bytes) = request.body() else { return Err("Nothing to save.".into()) };
    let head = |k: &str| request.headers().get(k).and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    let ext = match head("x-ext").as_str() {
        "webm" => "webm",
        "mp4" => "mp4",
        "png" => "png",
        _ => "jpg",
    };
    let w = head("x-w").parse().unwrap_or(0);
    let h = head("x-h").parse().unwrap_or(0);
    let secs = head("x-secs").parse().unwrap_or(0.0);
    let video = ext == "webm" || ext == "mp4";
    let path = folder(if video { "recordings" } else { "canvases" }).join(format!("Edited {}.{ext}", stamp()));
    std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
    let item = add(Item {
        id: new_id(),
        kind: if video { "file".into() } else { "canvas".into() },
        name: path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
        bytes: bytes.len() as u64,
        path: path.to_string_lossy().to_string(),
        added: now_ms() / 1000,
        w,
        h,
        secs,
        ..Default::default()
    });
    notify("The edited copy is in the basket.");
    Ok(item)
}
