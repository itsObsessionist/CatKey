//! The CatGPT app's terminals: real shells (zsh on a Mac, PowerShell on Windows) in a
//! pseudo-terminal, the same way Terminal, iTerm and Windows Terminal run them. Each one
//! keeps running while the window is shut, and keeps its last screens of output, so it's all
//! still there when the window comes back. Claude Code and Codex are a shell that starts them.

use portable_pty::{native_pty_system, Child, CommandBuilder, MasterPty, PtySize};
use serde::Serialize;
use std::collections::{HashMap, VecDeque};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::ipc::{Channel, InvokeResponseBody};
use tauri::{AppHandle, Emitter, Manager};

/// How much of what a terminal printed is kept for when the window comes back.
const KEEP: usize = 512 * 1024;

struct Out {
    kept: VecDeque<u8>,
    to: Option<Channel<InvokeResponseBody>>,
    alive: bool,
    code: Option<u32>,
    last: Instant,
}

struct Term {
    name: String,
    kind: String,
    cwd: String,
    shell: String,
    started: u64,
    /// What you type, to its own thread: written in order, and never holding anything up.
    tx: std::sync::mpsc::Sender<Vec<u8>>,
    master: Box<dyn MasterPty + Send>,
    child: Box<dyn Child + Send + Sync>,
    out: Arc<Mutex<Out>>,
}

static TERMS: Mutex<Option<HashMap<u32, Term>>> = Mutex::new(None);
static NEXT: AtomicU32 = AtomicU32::new(1);

fn with<R>(f: impl FnOnce(&mut HashMap<u32, Term>) -> R) -> R {
    let mut g = TERMS.lock().unwrap_or_else(|e| e.into_inner());
    f(g.get_or_insert_with(HashMap::new))
}

#[derive(Serialize, Clone)]
pub struct TermInfo {
    pub id: u32,
    pub name: String,
    /// "shell", "claude" or "codex".
    pub kind: String,
    pub cwd: String,
    pub shell: String,
    pub started: u64,
    pub alive: bool,
    pub code: Option<u32>,
    /// Printed something in the last second and a half (working).
    pub busy: bool,
    pub pid: Option<u32>,
}

fn info(id: u32, t: &Term) -> TermInfo {
    let o = t.out.lock().unwrap_or_else(|e| e.into_inner());
    TermInfo {
        id,
        name: t.name.clone(),
        kind: t.kind.clone(),
        cwd: t.cwd.clone(),
        shell: t.shell.clone(),
        started: t.started,
        alive: o.alive,
        code: o.code,
        busy: o.alive && o.last.elapsed() < Duration::from_millis(1500),
        pid: t.child.process_id(),
    }
}

fn home() -> PathBuf {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/"))
}

#[derive(Serialize, Clone)]
pub struct ShellOpt {
    pub id: String,
    pub name: String,
    pub path: String,
}

/// The shells on this computer, the usual one first.
fn shells() -> Vec<ShellOpt> {
    let mut out = Vec::new();
    let mut add = |id: &str, name: &str, path: PathBuf| {
        if path.exists() && !out.iter().any(|s: &ShellOpt| s.id == id) {
            out.push(ShellOpt { id: id.into(), name: name.into(), path: path.to_string_lossy().to_string() });
        }
    };
    #[cfg(windows)]
    {
        let in_path = |exe: &str| std::env::var_os("PATH").and_then(|p| std::env::split_paths(&p).map(|d| d.join(exe)).find(|f| f.exists()));
        let pf = std::env::var_os("ProgramFiles").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Program Files"));
        if let Some(p) = in_path("pwsh.exe").or_else(|| Some(pf.join(r"PowerShell\7\pwsh.exe"))) {
            add("pwsh", "PowerShell 7", p);
        }
        let sys = std::env::var_os("SystemRoot").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
        add("powershell", "Windows PowerShell", sys.join(r"System32\WindowsPowerShell\v1.0\powershell.exe"));
        add("cmd", "Command Prompt", std::env::var_os("ComSpec").map(PathBuf::from).unwrap_or_else(|| sys.join(r"System32\cmd.exe")));
        if let Some(p) = in_path("bash.exe").filter(|p| !p.to_string_lossy().to_lowercase().contains(r"\windows\system32")) {
            add("bash", "Git Bash", p);
        }
    }
    #[cfg(not(windows))]
    {
        if let Some(s) = std::env::var_os("SHELL").map(PathBuf::from) {
            let name = s.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "shell".into());
            add(&name.clone(), &name, s);
        }
        for (id, p) in [("zsh", "/bin/zsh"), ("bash", "/bin/bash"), ("fish", "/opt/homebrew/bin/fish"), ("fish", "/usr/local/bin/fish")] {
            add(id, id, PathBuf::from(p));
        }
    }
    out
}

fn command_for(shell: &ShellOpt) -> CommandBuilder {
    let mut c = CommandBuilder::new(&shell.path);
    #[cfg(windows)]
    {
        if shell.id == "pwsh" || shell.id == "powershell" {
            c.arg("-NoLogo");
        }
        if shell.id == "bash" {
            c.arg("--login");
        }
    }
    #[cfg(not(windows))]
    {
        // A login shell: it reads your profile, so PATH has Homebrew, npm and the rest (an
        // app opened from the Dock doesn't get them otherwise).
        c.arg("-l");
        c.env("TERM", "xterm-256color");
        if std::env::var_os("LANG").is_none() {
            c.env("LANG", "en_US.UTF-8");
        }
    }
    c.env("COLORTERM", "truecolor");
    c.env("TERM_PROGRAM", "CatKey");
    c
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn open(app: &AppHandle, kind: &str, shell_id: Option<&str>, cwd: Option<&str>, cols: u16, rows: u16, name: Option<String>, to: Channel<InvokeResponseBody>) -> Result<TermInfo, String> {
    let all = shells();
    let shell = shell_id.and_then(|id| all.iter().find(|s| s.id == id)).or_else(|| all.first()).cloned().ok_or("No shell found on this computer.")?;
    let dir = cwd.map(|c| c.trim()).filter(|c| !c.is_empty()).map(PathBuf::from).filter(|p| p.is_dir()).unwrap_or_else(home);
    let pty = native_pty_system()
        .openpty(PtySize { rows: rows.max(4), cols: cols.max(20), pixel_width: 0, pixel_height: 0 })
        .map_err(|e| format!("Couldn't open a terminal: {e}"))?;
    let mut cmd = command_for(&shell);
    cmd.cwd(&dir);
    let child = pty.slave.spawn_command(cmd).map_err(|e| format!("Couldn't start {}: {e}", shell.name))?;
    drop(pty.slave);
    let mut reader = pty.master.try_clone_reader().map_err(|e| e.to_string())?;
    let mut writer = pty.master.take_writer().map_err(|e| e.to_string())?;
    let (tx, rx) = std::sync::mpsc::channel::<Vec<u8>>();
    spawn!(move || {
        for bytes in rx {
            if writer.write_all(&bytes).and_then(|_| writer.flush()).is_err() {
                break;
            }
        }
    });
    let id = NEXT.fetch_add(1, Ordering::SeqCst);
    let out = Arc::new(Mutex::new(Out { kept: VecDeque::new(), to: Some(to), alive: true, code: None, last: Instant::now() }));

    // What it prints, to the window (and kept), as it comes.
    let o = out.clone();
    let a = app.clone();
    spawn!(move || {
        let mut buf = vec![0u8; 32 * 1024];
        loop {
            match reader.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    let mut g = o.lock().unwrap_or_else(|e| e.into_inner());
                    g.last = Instant::now();
                    // What's kept is played again when the window comes back: without the
                    // questions to the terminal in it (where's the cursor, what are you), or
                    // the new screen would answer them again, into the shell.
                    g.kept.extend(without_queries(&buf[..n]));
                    let over = g.kept.len().saturating_sub(KEEP);
                    if over > 0 {
                        g.kept.drain(..over);
                    }
                    if let Some(ch) = &g.to {
                        if ch.send(InvokeResponseBody::Raw(buf[..n].to_vec())).is_err() {
                            g.to = None;
                        }
                    }
                }
            }
        }
        // It ended: how, and tell the window.
        let code = (0..20).find_map(|_| {
            let c = with(|m| m.get_mut(&id).and_then(|t| t.child.try_wait().ok().flatten()).map(|s| s.exit_code()));
            if c.is_none() {
                std::thread::sleep(Duration::from_millis(50));
            }
            c
        });
        {
            let mut g = o.lock().unwrap_or_else(|e| e.into_inner());
            g.alive = false;
            g.code = code;
        }
        let _ = a.emit_to("catgpt-hub", "ck://term-exit", serde_json::json!({ "id": id, "code": code }));
    });

    // Claude Code and Codex: the shell starts them (with your PATH), you see it happen.
    let starter = match kind {
        "claude" => Some("claude"),
        "codex" => Some("codex"),
        _ => None,
    };
    if let Some(c) = starter {
        let tx = tx.clone();
        spawn!(move || {
            std::thread::sleep(Duration::from_millis(if cfg!(windows) { 900 } else { 450 }));
            let _ = tx.send(format!("{c}\r").into_bytes());
        });
    }
    let label = name.filter(|n| !n.trim().is_empty()).unwrap_or_else(|| match kind {
        "claude" => "Claude Code".into(),
        "codex" => "Codex".into(),
        _ => shell.name.clone(),
    });
    let t = Term { name: label, kind: kind.to_string(), cwd: dir.to_string_lossy().to_string(), shell: shell.id.clone(), started: now_secs(), tx, master: pty.master, child, out };
    let i = info(id, &t);
    with(|m| m.insert(id, t));
    crate::log(&format!("terminal {id}: {} in {}", i.name, i.cwd));
    Ok(i)
}

// ------------------------------------------------------------------ commands

#[tauri::command]
pub fn term_shells() -> Vec<ShellOpt> {
    shells()
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn term_open(app: AppHandle, kind: Option<String>, shell: Option<String>, cwd: Option<String>, cols: u16, rows: u16, name: Option<String>, on_data: Channel<InvokeResponseBody>) -> Result<TermInfo, String> {
    tauri::async_runtime::spawn_blocking(move || open(&app, kind.as_deref().unwrap_or("shell"), shell.as_deref(), cwd.as_deref(), cols, rows, name, on_data))
        .await
        .map_err(|e| e.to_string())?
}

/// The window came back: what this terminal printed so far, then whatever it prints next.
#[tauri::command]
pub fn term_attach(id: u32, on_data: Channel<InvokeResponseBody>) -> Option<TermInfo> {
    with(|m| {
        let t = m.get(&id)?;
        {
            let mut o = t.out.lock().unwrap_or_else(|e| e.into_inner());
            let (a, b) = o.kept.as_slices();
            let mut all = Vec::with_capacity(a.len() + b.len());
            all.extend_from_slice(a);
            all.extend_from_slice(b);
            if !all.is_empty() {
                let _ = on_data.send(InvokeResponseBody::Raw(all));
            }
            o.to = Some(on_data);
        }
        Some(info(id, t))
    })
}

#[tauri::command]
pub fn term_write(id: u32, data: String) -> Result<(), String> {
    let tx = with(|m| m.get(&id).map(|t| t.tx.clone())).ok_or("That terminal is gone.")?;
    tx.send(data.into_bytes()).map_err(|_| "That terminal has ended.".to_string())
}

#[tauri::command(async)]
pub fn term_resize(id: u32, cols: u16, rows: u16) {
    with(|m| {
        if let Some(t) = m.get(&id) {
            let _ = t.master.resize(PtySize { rows: rows.max(4), cols: cols.max(20), pixel_width: 0, pixel_height: 0 });
        }
    });
}

#[tauri::command(async)]
pub fn term_close(id: u32) {
    if let Some(mut t) = with(|m| m.remove(&id)) {
        let _ = t.child.kill();
        crate::log(&format!("terminal {id}: closed"));
    }
}

#[tauri::command]
pub fn term_rename(id: u32, name: String) {
    with(|m| {
        if let Some(t) = m.get_mut(&id) {
            let n = name.trim();
            if !n.is_empty() {
                t.name = n.chars().take(60).collect();
            }
        }
    });
}

#[tauri::command]
pub fn term_list() -> Vec<TermInfo> {
    let mut v: Vec<TermInfo> = with(|m| m.iter().map(|(id, t)| info(*id, t)).collect());
    v.sort_by_key(|i| i.id);
    v
}

/// Pick a folder for a new terminal.
#[tauri::command]
pub async fn term_pick_folder(app: AppHandle) -> Option<String> {
    use tauri_plugin_dialog::DialogExt;
    let (tx, rx) = std::sync::mpsc::channel();
    app.dialog().file().pick_folder(move |f| {
        let _ = tx.send(f.and_then(|p| p.into_path().ok()).map(|p| p.to_string_lossy().to_string()));
    });
    tauri::async_runtime::spawn_blocking(move || rx.recv().ok().flatten()).await.ok().flatten()
}

/// Every terminal ends with Cat Key.
pub fn close_all() {
    let all: Vec<u32> = with(|m| m.keys().copied().collect());
    for id in all {
        term_close(id);
    }
}

// ------------------------------------------------------------------ the window

/// The CatGPT app: open it (on a view: "chats", "captures", "terminal"), or bring it forward.
pub fn open_hub(app: &AppHandle, view: Option<&str>) {
    // Never on the thread that called: a click arrives on the app's main thread, and making a
    // window there waits for that same thread on Windows, so everything stops (it did, in
    // 2.14.0). Like Cat Finder, it opens from a thread of its own.
    let app = app.clone();
    let view = view.map(String::from);
    spawn!(move || {
        static OPENING: AtomicBool = AtomicBool::new(false);
        if OPENING.swap(true, Ordering::SeqCst) {
            return; // a second click while the first is still opening it
        }
        open_hub_now(&app, view.as_deref());
        OPENING.store(false, Ordering::SeqCst);
    });
}

fn open_hub_now(app: &AppHandle, view: Option<&str>) {
    if let Some(w) = app.get_webview_window("catgpt-hub") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        if let Some(v) = view {
            let _ = w.emit_to("catgpt-hub", "ck://hub-view", v);
        }
        return;
    }
    let url = match view {
        Some(v) => format!("hub.html?view={v}"),
        None => "hub.html".into(),
    };
    let b = tauri::WebviewWindowBuilder::new(app, "catgpt-hub", tauri::WebviewUrl::App(url.into()))
        .additional_browser_args(crate::WEB_ARGS)
        .title("CatGPT")
        .inner_size(1180.0, 760.0)
        .min_inner_size(720.0, 460.0)
        .decorations(false)
        .shadow(true)
        .resizable(true)
        .center()
        .visible(true)
        .focused(true);
    let t0 = std::time::Instant::now();
    crate::log("catgpt app window: making it");
    match b.build() {
        Ok(w) => crate::log(&format!("catgpt app window: made ({} ms), shown {}", t0.elapsed().as_millis(), w.is_visible().unwrap_or(false))),
        Err(e) => crate::log(&format!("catgpt app window: {e}")),
    }
}

#[tauri::command]
pub fn hub_open(app: AppHandle, view: Option<String>) {
    open_hub(&app, view.as_deref());
}

/// A folder a new terminal should start in, for a window that's still opening.
static WANT_CWD: Mutex<Option<String>> = Mutex::new(None);

/// "Open a terminal here" (Cat Finder): the CatGPT app comes up with a new terminal in that
/// folder (a file's own folder for a file).
pub fn term_at(app: &AppHandle, path: &str) {
    let p = PathBuf::from(path);
    let dir = if p.is_dir() { p } else { p.parent().map(PathBuf::from).unwrap_or(p) };
    let dir = dir.to_string_lossy().to_string();
    if app.get_webview_window("catgpt-hub").is_some() {
        open_hub(app, Some("terminal"));
        let _ = app.emit_to("catgpt-hub", "ck://hub-term", dir);
    } else {
        if let Ok(mut w) = WANT_CWD.lock() {
            *w = Some(dir);
        }
        open_hub(app, Some("terminal"));
    }
}

#[tauri::command]
pub fn hub_term_here(app: AppHandle, path: String) {
    term_at(&app, &path);
}

/// The folder asked for before the window was up (once).
#[tauri::command]
pub fn hub_take_cwd() -> Option<String> {
    WANT_CWD.lock().ok()?.take()
}

/// The AI apps running now and their windows (each is usually a chat), for the Chats view.
#[derive(Serialize)]
pub struct AiWindow {
    pub app: String,
    pub id: String,
    pub title: String,
}

#[tauri::command(async)]
pub fn hub_ai_windows() -> Vec<AiWindow> {
    const AIS: [(&str, &str); 7] = [("claude", "Claude"), ("chatgpt", "ChatGPT"), ("gemini", "Gemini"), ("perplexity", "Perplexity"), ("copilot", "Copilot"), ("grok", "Grok"), ("deepseek", "DeepSeek")];
    crate::win::switch_windows()
        .into_iter()
        .filter(|w| !w.closed)
        .filter_map(|w| {
            let hay = format!("{} {} {}", w.app, w.exe, w.path).to_lowercase();
            let (_, name) = AIS.iter().find(|(k, _)| hay.contains(k))?;
            Some(AiWindow { app: name.to_string(), id: w.id, title: w.title })
        })
        .collect()
}

/// Bring one of those AI windows to the front.
#[tauri::command]
pub async fn hub_focus(id: String) -> bool {
    tauri::async_runtime::spawn_blocking(move || crate::win::switch_to(&id, true)).await.unwrap_or(false)
}

/// The window's own buttons. Closing only hides it: the terminals go on, and it opens again
/// as you left it.
#[tauri::command]
pub fn hub_window(app: AppHandle, what: String) {
    let Some(w) = app.get_webview_window("catgpt-hub") else { return };
    match what.as_str() {
        "min" => {
            let _ = w.minimize();
        }
        "max" => {
            if w.is_maximized().unwrap_or(false) {
                let _ = w.unmaximize();
            } else {
                let _ = w.maximize();
            }
        }
        _ => {
            let _ = w.hide();
        }
    }
}

fn count(hay: &[u8], needle: &[u8]) -> usize {
    hay.windows(needle.len()).filter(|w| *w == needle).count()
}

/// The bytes without the questions a program asks the terminal: cursor position and status
/// (ESC[6n, ESC[5n), what kind of terminal (ESC[c, ESC[>c, ESC[0c, ESC[>0c), and the colour
/// questions (OSC 10/11/12 with "?").
fn without_queries(b: &[u8]) -> Vec<u8> {
    const CSI: [&[u8]; 6] = [b"\x1b[6n", b"\x1b[5n", b"\x1b[c", b"\x1b[0c", b"\x1b[>c", b"\x1b[>0c"];
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    'outer: while i < b.len() {
        if b[i] == 0x1b {
            for q in CSI {
                if b[i..].starts_with(q) {
                    i += q.len();
                    continue 'outer;
                }
            }
            for k in [&b"\x1b]10;?"[..], b"\x1b]11;?", b"\x1b]12;?"] {
                if b[i..].starts_with(k) {
                    let rest = &b[i + k.len()..];
                    if rest.first() == Some(&0x07) {
                        i += k.len() + 1;
                        continue 'outer;
                    }
                    if rest.starts_with(b"\x1b\\") {
                        i += k.len() + 2;
                        continue 'outer;
                    }
                }
            }
        }
        out.push(b[i]);
        i += 1;
    }
    out
}

/// The release check: a real shell in a pseudo-terminal answers an echo. Logged, and true
/// when it worked.
pub fn self_check() -> bool {
    let all = shells();
    let Some(shell) = all.first().cloned() else {
        crate::log("terminal check: no shell found");
        return false;
    };
    let run = || -> Result<String, String> {
        let pty = native_pty_system().openpty(PtySize { rows: 24, cols: 100, pixel_width: 0, pixel_height: 0 }).map_err(|e| e.to_string())?;
        let mut child = pty.slave.spawn_command(command_for(&shell)).map_err(|e| e.to_string())?;
        drop(pty.slave);
        let mut reader = pty.master.try_clone_reader().map_err(|e| e.to_string())?;
        let mut writer = pty.master.take_writer().map_err(|e| e.to_string())?;
        let (tx, rx) = std::sync::mpsc::channel::<Vec<u8>>();
        spawn!(move || {
            let mut buf = [0u8; 8192];
            while let Ok(n) = reader.read(&mut buf) {
                if n == 0 || tx.send(buf[..n].to_vec()).is_err() {
                    break;
                }
            }
        });
        // A terminal answers "where's the cursor?" (Windows' console asks it first, and waits
        // for the answer); in the app the terminal on the screen does, here we do.
        let mut seen = Vec::new();
        let mut answered = 0;
        let mut asked = false;
        let mut asked_again = false;
        let start = Instant::now();
        // A shell starting for the first time on a cold machine can take a while (PowerShell
        // looks at its modules first): the question goes once its prompt is up, and once more
        // later in case the first was typed before it listened.
        let until = start + Duration::from_secs(32);
        while Instant::now() < until {
            if let Ok(b) = rx.recv_timeout(Duration::from_millis(200)) {
                seen.extend(b);
                let wants = count(&seen, b"\x1b[6n");
                while answered < wants {
                    writer.write_all(b"\x1b[1;1R").map_err(|e| e.to_string())?;
                    writer.flush().map_err(|e| e.to_string())?;
                    answered += 1;
                }
                if asked && String::from_utf8_lossy(&seen).contains("cat-42-key") {
                    let _ = child.kill();
                    return Ok(format!("{} answered ({} bytes)", shell.name, seen.len()));
                }
            }
            let text = String::from_utf8_lossy(&seen);
            let prompt = text.contains("PS ") || text.trim_end().ends_with('$') || text.trim_end().ends_with('>') || text.trim_end().ends_with('%');
            let ask_now = (!asked && ((prompt && start.elapsed() > Duration::from_millis(1500)) || start.elapsed() > Duration::from_secs(8)))
                || (asked && !asked_again && start.elapsed() > Duration::from_secs(18));
            if ask_now {
                // The answer isn't in what's typed, so only the shell running it can print it.
                let ask: &[u8] = if cfg!(windows) { b"echo ('cat-' + (40+2) + '-key')\r" } else { b"echo cat-$((40+2))-key\r" };
                writer.write_all(ask).map_err(|e| e.to_string())?;
                writer.flush().map_err(|e| e.to_string())?;
                if asked {
                    asked_again = true;
                }
                asked = true;
            }
        }
        let _ = child.kill();
        Err(format!("{} said: {}", shell.name, String::from_utf8_lossy(&seen).chars().rev().take(300).collect::<String>().chars().rev().collect::<String>()))
    };
    match run() {
        Ok(m) => {
            crate::log(&format!("terminal check: {m}"));
            true
        }
        Err(e) => {
            crate::log(&format!("terminal check failed: {e}"));
            false
        }
    }
}
