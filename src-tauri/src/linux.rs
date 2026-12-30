//! Linux: the system helpers, the `win` module on Linux (as macos.rs is on a Mac), so the rest of the
//! app reads the same on every system (P-151).
//!
//! What a Linux desktop lets an app do depends on its session. On X11 (Linux Mint's Cinnamon, Xfce,
//! MATE, KDE or GNOME on Xorg) Cat Key sees the windows, switches between them and puts its own where
//! it wants. On Wayland (Ubuntu's and Fedora's GNOME by default) the compositor keeps windows to
//! itself: Cat Spot opens apps, searches and runs its tools, but lists no other app's windows. Apps
//! open the way the desktop opens them (their .desktop files, `gio`, `xdg-open`), the clipboard is
//! the desktop's own, and the keyboard is read below the display server (linux_hook.rs), so it works
//! on both.
#![allow(dead_code)]
use crate::switcher::{Screen, SwitchItem};
use catkey_core::switcher::Rect;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    /// The program's name in lower case ("firefox"): what rules match on Linux.
    pub exe: String,
    pub name: String,
    pub path: String,
    pub title: String,
}

/// What's on the clipboard for the island's history.
pub struct ClipData {
    pub text: String,
    pub files: Vec<String>,
}

// ---------------------------------------------------------------- the session

/// A Wayland session (the compositor keeps other apps' windows to itself).
pub fn wayland() -> bool {
    std::env::var("XDG_SESSION_TYPE").map(|s| s.eq_ignore_ascii_case("wayland")).unwrap_or(false) || std::env::var_os("WAYLAND_DISPLAY").is_some()
}

fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/"))
}

fn spawn(cmd: &str, args: &[&str]) -> Result<(), String> {
    Command::new(cmd)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("{cmd}: {e}"))
}

fn output(cmd: &str, args: &[&str]) -> Option<String> {
    let o = Command::new(cmd).args(args).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    o.status.success().then(|| String::from_utf8_lossy(&o.stdout).trim().to_string())
}

// ---------------------------------------------------------------- X11

mod x {
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{AtomEnum, ClientMessageEvent, ConnectionExt, EventMask, Window};
    use x11rb::rust_connection::RustConnection;

    pub struct X {
        pub c: RustConnection,
        pub root: Window,
    }

    pub fn open() -> Option<X> {
        std::env::var_os("DISPLAY")?;
        let (c, n) = x11rb::connect(None).ok()?;
        let root = c.setup().roots.get(n)?.root;
        Some(X { c, root })
    }

    impl X {
        pub fn atom(&self, name: &str) -> u32 {
            self.c.intern_atom(false, name.as_bytes()).ok().and_then(|r| r.reply().ok()).map(|r| r.atom).unwrap_or(0)
        }
        pub fn cards(&self, w: Window, prop: &str, kind: AtomEnum) -> Vec<u32> {
            let a = self.atom(prop);
            self.c
                .get_property(false, w, a, kind, 0, 4096)
                .ok()
                .and_then(|r| r.reply().ok())
                .and_then(|r| r.value32().map(|v| v.collect()))
                .unwrap_or_default()
        }
        pub fn text(&self, w: Window, prop: &str) -> String {
            let a = self.atom(prop);
            let utf8 = self.atom("UTF8_STRING");
            let get = |kind: u32| {
                self.c
                    .get_property(false, w, a, kind, 0, 4096)
                    .ok()
                    .and_then(|r| r.reply().ok())
                    .map(|r| String::from_utf8_lossy(&r.value).to_string())
                    .unwrap_or_default()
            };
            let t = get(utf8);
            if t.is_empty() {
                get(u32::from(AtomEnum::STRING))
            } else {
                t
            }
        }
        pub fn active(&self) -> Option<Window> {
            self.cards(self.root, "_NET_ACTIVE_WINDOW", AtomEnum::WINDOW).first().copied().filter(|w| *w != 0)
        }
        pub fn pid(&self, w: Window) -> u32 {
            self.cards(w, "_NET_WM_PID", AtomEnum::CARDINAL).first().copied().unwrap_or(0)
        }
        /// The app's class name ("firefox", "Code").
        pub fn class(&self, w: Window) -> String {
            let raw = self.text(w, "WM_CLASS");
            raw.split('\0').filter(|s| !s.is_empty()).last().unwrap_or("").to_string()
        }
        pub fn message(&self, w: Window, kind: &str, data: [u32; 5]) {
            let ev = ClientMessageEvent::new(32, w, self.atom(kind), data);
            let mask = EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY;
            let _ = self.c.send_event(false, self.root, mask, ev);
            let _ = self.c.flush();
        }
    }
}

fn exe_of(pid: u32) -> (String, String) {
    if pid == 0 {
        return (String::new(), String::new());
    }
    let path = std::fs::read_link(format!("/proc/{pid}/exe")).map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
    let comm = std::fs::read_to_string(format!("/proc/{pid}/comm")).map(|s| s.trim().to_lowercase()).unwrap_or_default();
    let name = if path.is_empty() { comm } else { file_name_lower(&path) };
    (name, path)
}

// ---------------------------------------------------------------- apps

/// The app in front: its program's name and its process id (X11; nothing on Wayland).
pub fn front_app() -> Option<(String, i32)> {
    let x = x::open()?;
    let w = x.active()?;
    let pid = x.pid(w);
    let (exe, _) = exe_of(pid);
    Some((exe, pid as i32))
}

/// The apps with a window open (X11).
pub fn running_apps() -> Vec<AppInfo> {
    let mut out: Vec<AppInfo> = Vec::new();
    for it in switch_windows() {
        if !out.iter().any(|a| a.path == it.path) {
            out.push(AppInfo { exe: it.exe.clone(), name: it.app.clone(), path: it.path.clone(), title: it.title.clone() });
        }
    }
    out
}

/// One app of the menu: a .desktop file.
#[derive(Clone, Debug)]
pub struct Entry {
    pub id: String,
    pub path: String,
    pub name: String,
    pub exec: String,
    pub icon: String,
}

fn data_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".local/share"))];
    let sys = std::env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
    dirs.extend(sys.split(':').filter(|s| !s.is_empty()).map(PathBuf::from));
    for extra in ["/var/lib/flatpak/exports/share", "/var/lib/snapd/desktop"] {
        dirs.push(PathBuf::from(extra));
    }
    dirs.push(home().join(".local/share/flatpak/exports/share"));
    dirs.dedup();
    dirs
}

fn parse_entry(path: &Path) -> Option<Entry> {
    let text = std::fs::read_to_string(path).ok()?;
    let lang = std::env::var("LANG").unwrap_or_default();
    let short = lang.split(['_', '.']).next().unwrap_or("").to_string();
    let (mut name, mut local, mut exec, mut icon) = (String::new(), String::new(), String::new(), String::new());
    let mut main = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            main = line == "[Desktop Entry]";
            continue;
        }
        if !main {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else { continue };
        let (k, v) = (k.trim(), v.trim());
        match k {
            "Type" if v != "Application" => return None,
            "NoDisplay" | "Hidden" if v.eq_ignore_ascii_case("true") => return None,
            "Name" => name = v.to_string(),
            "Exec" => exec = v.to_string(),
            "Icon" => icon = v.to_string(),
            _ if !short.is_empty() && (k == format!("Name[{short}]") || k == format!("Name[{}]", lang.split('.').next().unwrap_or(""))) => local = v.to_string(),
            _ => {}
        }
    }
    if name.is_empty() || exec.is_empty() {
        return None;
    }
    let id = path.file_name()?.to_string_lossy().trim_end_matches(".desktop").to_string();
    Some(Entry { id, path: path.to_string_lossy().to_string(), name: if local.is_empty() { name } else { local }, exec, icon })
}

static ENTRIES: Mutex<Option<(Instant, Vec<Entry>)>> = Mutex::new(None);

/// Every app the menus list (newest copy of each id wins: the person's own first).
pub fn entries() -> Vec<Entry> {
    if let Some((at, list)) = ENTRIES.lock().ok().and_then(|g| g.clone()) {
        if at.elapsed() < Duration::from_secs(60) {
            return list;
        }
    }
    let mut out: Vec<Entry> = Vec::new();
    for dir in data_dirs() {
        let apps = dir.join("applications");
        let mut stack = vec![apps];
        while let Some(d) = stack.pop() {
            for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().is_some_and(|x| x == "desktop") {
                    if let Some(en) = parse_entry(&p) {
                        if !out.iter().any(|o| o.id == en.id) {
                            out.push(en);
                        }
                    }
                }
            }
        }
    }
    out.sort_by_key(|e| e.name.to_lowercase());
    if let Ok(mut g) = ENTRIES.lock() {
        *g = Some((Instant::now(), out.clone()));
    }
    out
}

fn exec_program(exec: &str) -> String {
    let first = exec.split_whitespace().find(|w| !w.contains('=') || w.starts_with('/')).unwrap_or("");
    first.trim_matches('"').to_string()
}

/// The menu's apps, for the Shortcut Manager and Cat Start.
pub fn installed_apps() -> Vec<AppInfo> {
    entries()
        .into_iter()
        .map(|e| AppInfo { exe: file_name_lower(&exec_program(&e.exec)), name: e.name.clone(), path: e.path.clone(), title: String::new() })
        .collect()
}

pub fn file_name_lower(path: &str) -> String {
    Path::new(path).file_name().map(|f| f.to_string_lossy().to_lowercase()).unwrap_or_default()
}

/// An app's name: the .desktop file's Name, or the menu entry that runs this program.
pub fn file_description(path: &str) -> Option<String> {
    if path.ends_with(".desktop") {
        return parse_entry(Path::new(path)).map(|e| e.name);
    }
    let exe = file_name_lower(path);
    entries().into_iter().find(|e| file_name_lower(&exec_program(&e.exec)) == exe).map(|e| e.name)
}

pub(crate) fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if c.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if c.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    out
}

/// An icon by its name in the icon themes (or a path), as a data URL.
fn icon_named(icon: &str, px: u32) -> Option<String> {
    if icon.is_empty() {
        return None;
    }
    let file = |p: &Path| -> Option<String> {
        let bytes = std::fs::read(p).ok()?;
        let mime = if p.extension().is_some_and(|x| x == "svg") { "image/svg+xml" } else { "image/png" };
        Some(format!("data:{mime};base64,{}", base64(&bytes)))
    };
    if icon.starts_with('/') {
        return file(Path::new(icon));
    }
    let sizes = [px.max(16), 64, 48, 128, 256, 32, 96, 512];
    let mut themes = vec!["hicolor".to_string()];
    if let Some(t) = output("gsettings", &["get", "org.gnome.desktop.interface", "icon-theme"]) {
        themes.insert(0, t.trim_matches('\'').to_string());
    }
    for dir in data_dirs() {
        for theme in &themes {
            for s in sizes {
                for sub in ["apps", "applications"] {
                    let p = dir.join(format!("icons/{theme}/{s}x{s}/{sub}/{icon}.png"));
                    if p.is_file() {
                        return file(&p);
                    }
                }
            }
            let p = dir.join(format!("icons/{theme}/scalable/apps/{icon}.svg"));
            if p.is_file() {
                return file(&p);
            }
        }
        for ext in ["png", "svg", "xpm"] {
            let p = dir.join(format!("pixmaps/{icon}.{ext}"));
            if p.is_file() && ext != "xpm" {
                return file(&p);
            }
        }
    }
    None
}

pub fn icon_data_url(path: &str) -> Option<String> {
    icon_data_url_sized(path, 48.0)
}

pub fn icon_data_url_sized(path: &str, px: f64) -> Option<String> {
    let px = px.round().max(16.0) as u32;
    if path.ends_with(".desktop") {
        return parse_entry(Path::new(path)).and_then(|e| icon_named(&e.icon, px));
    }
    let exe = file_name_lower(path);
    let e = entries().into_iter().find(|e| file_name_lower(&exec_program(&e.exec)) == exe || e.id.eq_ignore_ascii_case(&exe))?;
    icon_named(&e.icon, px)
}

pub fn icon_for_kind_sized(_kind: &str, _px: f64) -> Option<String> {
    None
}

// ---------------------------------------------------------------- windows (X11)

/// Where the pointer is, in the screen's pixels (X11).
pub fn pointer() -> Option<(f64, f64)> {
    use x11rb::protocol::xproto::ConnectionExt;
    let x = x::open()?;
    let r = x.c.query_pointer(x.root).ok()?.reply().ok()?;
    Some((r.root_x as f64, r.root_y as f64))
}

/// The screen under a point, and the part of it the panels leave free.
pub fn screen_at(px: f64, py: f64) -> Option<Screen> {
    use x11rb::protocol::randr::ConnectionExt as _;
    let x = x::open()?;
    let mons = x.c.randr_get_monitors(x.root, true).ok()?.reply().ok()?;
    let m = mons
        .monitors
        .iter()
        .find(|m| px >= m.x as f64 && py >= m.y as f64 && px < (m.x as f64 + m.width as f64) && py < (m.y as f64 + m.height as f64))
        .or_else(|| mons.monitors.iter().find(|m| m.primary))
        .or(mons.monitors.first())?;
    let full = Rect::new(m.x as f64, m.y as f64, m.width as f64, m.height as f64);
    let wa = x.cards(x.root, "_NET_WORKAREA", x11rb::protocol::xproto::AtomEnum::CARDINAL);
    let work = if wa.len() >= 4 {
        let (ax, ay, aw, ah) = (wa[0] as f64, wa[1] as f64, wa[2] as f64, wa[3] as f64);
        let l = full.x.max(ax);
        let t = full.y.max(ay);
        let r = (full.x + full.w).min(ax + aw);
        let b = (full.y + full.h).min(ay + ah);
        if r > l && b > t { Rect::new(l, t, r - l, b - t) } else { full }
    } else {
        full
    };
    Some(Screen { full, work, scale: 1.0 })
}

/// The windows to switch to, the one in front first (X11). Wayland shows none.
pub fn switch_windows() -> Vec<SwitchItem> {
    use x11rb::protocol::xproto::AtomEnum;
    let Some(x) = x::open() else { return Vec::new() };
    let me = std::process::id();
    let active = x.active().unwrap_or(0);
    let normal = x.atom("_NET_WM_WINDOW_TYPE_NORMAL");
    let dialog = x.atom("_NET_WM_WINDOW_TYPE_DIALOG");
    let skip = x.atom("_NET_WM_STATE_SKIP_TASKBAR");
    let hidden = x.atom("_NET_WM_STATE_HIDDEN");
    let mut list = x.cards(x.root, "_NET_CLIENT_LIST_STACKING", AtomEnum::WINDOW);
    if list.is_empty() {
        list = x.cards(x.root, "_NET_CLIENT_LIST", AtomEnum::WINDOW);
    }
    let mut out = Vec::new();
    for w in list.into_iter().rev() {
        let kinds = x.cards(w, "_NET_WM_WINDOW_TYPE", AtomEnum::ATOM);
        if !kinds.is_empty() && !kinds.contains(&normal) && !kinds.contains(&dialog) {
            continue;
        }
        let state = x.cards(w, "_NET_WM_STATE", AtomEnum::ATOM);
        if state.contains(&skip) {
            continue;
        }
        let pid = x.pid(w);
        if pid == me {
            continue;
        }
        let title = {
            let t = x.text(w, "_NET_WM_NAME");
            if t.is_empty() { x.text(w, "WM_NAME") } else { t }
        };
        if title.trim().is_empty() {
            continue;
        }
        let (exe, path) = exe_of(pid);
        let class = x.class(w);
        let app = entries()
            .into_iter()
            .find(|e| e.id.eq_ignore_ascii_case(&class) || file_name_lower(&exec_program(&e.exec)) == exe)
            .map(|e| e.name)
            .unwrap_or_else(|| if class.is_empty() { exe.clone() } else { class.clone() });
        out.push(SwitchItem {
            id: w.to_string(),
            title: title.trim().to_string(),
            app,
            exe,
            path,
            front: w == active,
            min: state.contains(&hidden),
            can_close: true,
            pinned: false,
            closed: false,
            own: String::new(),
            own_id: String::new(),
        });
    }
    out
}

pub fn switch_to(id: &str, _reopen: bool) -> bool {
    if id.starts_with("catkey:") {
        return crate::switcher::own_switch(id, false);
    }
    let (Some(x), Ok(w)) = (x::open(), id.parse::<u32>()) else {
        crate::log(&format!("switch: no window {id} to go to"));
        return false;
    };
    // Source 2: a pager or a taskbar asks, as the person did.
    x.message(w, "_NET_ACTIVE_WINDOW", [2, 0, 0, 0, 0]);
    crate::log(&format!("switch: asked for window {w} (in front before: {:?})", x.active()));
    true
}

pub fn switch_close(id: &str) -> bool {
    if id.starts_with("catkey:") {
        return crate::switcher::own_switch(id, true);
    }
    let (Some(x), Ok(w)) = (x::open(), id.parse::<u32>()) else { return false };
    x.message(w, "_NET_CLOSE_WINDOW", [0, 2, 0, 0, 0]);
    true
}

/// Show the desktop (or bring the windows back when it's showing), as the desktop's own button does.
pub fn show_desktop() {
    use x11rb::protocol::xproto::AtomEnum;
    let Some(x) = x::open() else { return };
    let showing = x.cards(x.root, "_NET_SHOWING_DESKTOP", AtomEnum::CARDINAL).first().copied().unwrap_or(0);
    x.message(x.root, "_NET_SHOWING_DESKTOP", [u32::from(showing == 0), 0, 0, 0, 0]);
}

/// The computer's own file manager, at your home folder.
pub fn open_files() -> Result<(), String> {
    spawn("xdg-open", &[&home().to_string_lossy()])
}

/// A window's own icon (_NET_WM_ICON), as a PNG data URL.
pub fn window_icon(id: &str) -> Option<String> {
    use x11rb::protocol::xproto::AtomEnum;
    let x = x::open()?;
    let w: u32 = id.parse().ok()?;
    let v = x.cards(w, "_NET_WM_ICON", AtomEnum::CARDINAL);
    // Several sizes in a row: width, height, then ARGB pixels. The one nearest 48.
    let mut i = 0;
    let mut best: Option<(usize, usize, usize)> = None;
    while i + 2 <= v.len() {
        let (w, h) = (v[i] as usize, v[i + 1] as usize);
        if w == 0 || h == 0 || i + 2 + w * h > v.len() {
            break;
        }
        if best.is_none_or(|(bw, _, _)| (w as i64 - 48).abs() < (bw as i64 - 48).abs()) {
            best = Some((w, h, i + 2));
        }
        i += 2 + w * h;
    }
    let (w, h, at) = best?;
    let mut rgba = Vec::with_capacity(w * h * 4);
    for p in &v[at..at + w * h] {
        rgba.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, *p as u8, (p >> 24) as u8]);
    }
    let mut png_bytes = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut png_bytes, w as u32, h as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut wr = enc.write_header().ok()?;
        wr.write_image_data(&rgba).ok()?;
    }
    Some(format!("data:image/png;base64,{}", base64(&png_bytes)))
}

// ---------------------------------------------------------------- opening things

fn split_args(args: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    for c in args.chars() {
        match c {
            '"' => quoted = !quoted,
            c if c.is_whitespace() && !quoted => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            c => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// Open a program, an app of the menu (.desktop), a file, a folder or a link.
pub fn launch(target: &str, args: &str) -> Result<(), String> {
    if let Some(own) = target.strip_prefix("catkey:") {
        return crate::switcher::own_open(own);
    }
    let target = target.trim().trim_matches('"');
    if target.is_empty() {
        return Err("nothing to open".into());
    }
    let target = match target.strip_prefix("~/") {
        Some(rest) => home().join(rest).to_string_lossy().to_string(),
        None => target.to_string(),
    };
    let extra = split_args(args);
    if target.contains("://") || target.starts_with("mailto:") {
        return open_url(&target);
    }
    if target.ends_with(".desktop") {
        let mut a: Vec<&str> = vec!["launch", &target];
        a.extend(extra.iter().map(String::as_str));
        if spawn("gio", &a).is_ok() {
            return Ok(());
        }
        let id = Path::new(&target).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        return spawn("gtk-launch", &[&id]);
    }
    let p = Path::new(&target);
    let runnable = p.is_file() && {
        use std::os::unix::fs::PermissionsExt;
        std::fs::metadata(p).map(|m| m.permissions().mode() & 0o111 != 0).unwrap_or(false)
    };
    if p.exists() && !runnable {
        return open_path(&target);
    }
    let a: Vec<&str> = extra.iter().map(String::as_str).collect();
    spawn(&target, &a)
}

pub fn open_url(url: &str) -> Result<(), String> {
    spawn("xdg-open", &[url])
}

pub fn has_protocol(scheme: &str) -> bool {
    output("xdg-mime", &["query", "default", &format!("x-scheme-handler/{scheme}")]).is_some_and(|s| !s.is_empty())
}

pub fn default_browser() -> Option<String> {
    let id = output("xdg-settings", &["get", "default-web-browser"])?;
    let id = id.trim_end_matches(".desktop").to_string();
    entries().into_iter().find(|e| e.id == id).map(|e| e.path)
}

pub fn protocol_command(_scheme: &str, _url: &str) -> Option<(String, String)> {
    None
}

pub fn run_as_user(exe: &str, args: &str) -> Result<(), String> {
    launch(exe, args)
}

/// The menu entry of the first of these names that's installed.
pub fn start_app_id(names: &[&str]) -> Option<String> {
    let all = entries();
    names.iter().find_map(|n| all.iter().find(|e| e.name.eq_ignore_ascii_case(n) || e.id.eq_ignore_ascii_case(n)).map(|e| e.path.clone()))
}

pub fn launch_app_id(id: &str) -> Result<(), String> {
    if id.ends_with(".desktop") || id.starts_with('/') {
        return launch(id, "");
    }
    spawn("gtk-launch", &[id])
}

// ---------------------------------------------------------------- starting with the computer

fn autostart_file() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".config")).join("autostart/cat-key.desktop")
}

/// How Cat Key starts itself: the AppImage when it runs as one, else its program.
fn own_program() -> String {
    std::env::var("APPIMAGE").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| std::env::current_exe().map(|p| p.to_string_lossy().to_string()).unwrap_or_default())
}

pub fn autostart_command() -> String {
    format!("\"{}\" --autostart", own_program())
}

/// The desktop's own way to start apps when you sign in: a .desktop file in ~/.config/autostart.
pub fn get_run_entry() -> Option<String> {
    let text = std::fs::read_to_string(autostart_file()).ok()?;
    text.lines().find_map(|l| l.strip_prefix("Exec=")).map(|s| s.trim().to_string())
}

pub fn set_run_entry(command: Option<&str>) -> bool {
    let f = autostart_file();
    match command {
        Some(cmd) => {
            let _ = std::fs::create_dir_all(f.parent().unwrap_or(Path::new("/")));
            let text = format!("[Desktop Entry]\nType=Application\nName=Cat Key\nComment=Keyboard shortcuts, Cat Spot and the island\nExec={cmd}\nIcon=cat-key\nTerminal=false\nX-GNOME-Autostart-enabled=true\n");
            std::fs::write(&f, text).is_ok()
        }
        None => !f.exists() || std::fs::remove_file(&f).is_ok(),
    }
}

pub fn startup_approved() -> Option<bool> {
    Some(true)
}

// ---------------------------------------------------------------- the clipboard

static CLIP: Mutex<Option<arboard::Clipboard>> = Mutex::new(None);

fn with_clip<T>(f: impl FnOnce(&mut arboard::Clipboard) -> Option<T>) -> Option<T> {
    let mut g = CLIP.lock().ok()?;
    if g.is_none() {
        *g = arboard::Clipboard::new().ok();
    }
    f(g.as_mut()?)
}

/// A number that changes when the clipboard does (its text's fingerprint).
pub fn clipboard_seq() -> u32 {
    let t = clipboard_text().unwrap_or_default();
    let mut h: u32 = 0x811c9dc5;
    for b in t.bytes() {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    h
}

pub fn clipboard_read() -> Option<ClipData> {
    let text = clipboard_text()?;
    (!text.is_empty()).then_some(ClipData { text, files: Vec::new() })
}

pub fn clipboard_text() -> Option<String> {
    with_clip(|c| c.get_text().ok())
}

pub fn clipboard_write_text(text: &str) -> bool {
    with_clip(|c| c.set_text(text.to_string()).ok()).is_some()
}

/// Files go on the clipboard as their addresses (file:///…), which file managers paste.
pub fn clipboard_write_files(paths: &[String], _cut: bool) -> bool {
    let list: Vec<String> = paths.iter().map(|p| format!("file://{p}")).collect();
    clipboard_write_text(&list.join("\n"))
}

pub fn clipboard_write_mixed(paths: &[String], text: &str) -> bool {
    if text.is_empty() {
        clipboard_write_files(paths, false)
    } else {
        clipboard_write_text(text)
    }
}

// ---------------------------------------------------------------- files

pub fn mouse_down() -> bool {
    false
}

/// Into the Trash (the desktop's own, through gio).
pub fn to_bin(paths: &[String]) -> Result<usize, String> {
    let mut n = 0;
    for p in paths {
        if Command::new("gio").args(["trash", p]).status().map(|s| s.success()).unwrap_or(false) {
            n += 1;
        }
    }
    if n == 0 && !paths.is_empty() {
        return Err("The Trash didn't take them.".into());
    }
    Ok(n)
}

pub fn open_with(app: &str, files: &[String]) -> Result<(), String> {
    if app.ends_with(".desktop") {
        let mut a: Vec<&str> = vec!["launch", app];
        a.extend(files.iter().map(String::as_str));
        return spawn("gio", &a);
    }
    let a: Vec<&str> = files.iter().map(String::as_str).collect();
    spawn(app, &a)
}

pub fn open_path(path: &str) -> Result<(), String> {
    spawn("xdg-open", &[path])
}

/// The file in its folder, chosen (the file manager's own D-Bus call; else the folder).
pub fn reveal_path(path: &str) -> Result<(), String> {
    let uri = format!("file://{path}");
    let shown = Command::new("dbus-send")
        .args([
            "--session",
            "--dest=org.freedesktop.FileManager1",
            "--type=method_call",
            "/org/freedesktop/FileManager1",
            "org.freedesktop.FileManager1.ShowItems",
            &format!("array:string:{uri}"),
            "string:",
        ])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if shown {
        return Ok(());
    }
    let dir = Path::new(path).parent().map(|p| p.to_string_lossy().to_string()).unwrap_or_else(|| path.to_string());
    open_path(&dir)
}

// ---------------------------------------------------------------- this program

pub fn opt_out_of_power_throttling_for_process() {}

static INSTANCE_LOCK: std::sync::OnceLock<Option<std::fs::File>> = std::sync::OnceLock::new();

/// Another Cat Key already runs (a lock file only one copy can hold).
pub fn another_instance_running() -> bool {
    use std::os::fd::AsRawFd;
    let held = INSTANCE_LOCK.get_or_init(|| {
        let path = crate::app::config_dir().join(".running.lock");
        let _ = std::fs::create_dir_all(crate::app::config_dir());
        let f = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(path).ok()?;
        let r = unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
        (r == 0).then_some(f)
    });
    held.is_none()
}

pub fn allow_any_foreground() {}

pub fn wait_for_pid(pid: u32, timeout_ms: u32) {
    let start = Instant::now();
    while start.elapsed() < Duration::from_millis(timeout_ms as u64) {
        if unsafe { libc::kill(pid as i32, 0) } != 0 {
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn local_tm() -> libc::tm {
    unsafe {
        let t = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&t, &mut tm);
        tm
    }
}

pub fn local_date() -> String {
    let tm = local_tm();
    format!("{:04}-{:02}-{:02}", tm.tm_year + 1900, tm.tm_mon + 1, tm.tm_mday)
}

/// "2026-11-26 03:52:07": for the log.
pub fn local_clock() -> String {
    let tm = local_tm();
    format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", tm.tm_year + 1900, tm.tm_mon + 1, tm.tm_mday, tm.tm_hour, tm.tm_min, tm.tm_sec)
}

/// "2026-11-26 0352": for backup folder names.
pub fn local_stamp() -> String {
    let tm = local_tm();
    format!("{:04}-{:02}-{:02} {:02}{:02}", tm.tm_year + 1900, tm.tm_mon + 1, tm.tm_mday, tm.tm_hour, tm.tm_min)
}

// ---------------------------------------------------------------- Windows-only things

pub fn is_elevated() -> bool {
    unsafe { libc::geteuid() == 0 }
}
pub fn admin_task_exists() -> bool {
    false
}
pub fn admin_task_is_ours() -> bool {
    false
}
pub fn create_admin_task() -> Result<(), String> {
    Err("Linux has no administrator mode for apps.".into())
}
pub fn delete_admin_task() -> Result<(), String> {
    Ok(())
}
pub fn relaunch_elevated(_args: &str) -> Result<(), String> {
    Err("Linux has no administrator mode for apps.".into())
}
pub fn relaunch_unelevated_after_exit() {}

fn processes() -> impl Iterator<Item = (u32, String)> {
    std::fs::read_dir("/proc").into_iter().flatten().flatten().filter_map(|e| {
        let pid: u32 = e.file_name().to_string_lossy().parse().ok()?;
        let comm = std::fs::read_to_string(format!("/proc/{pid}/comm")).ok()?;
        Some((pid, comm.trim().to_lowercase()))
    })
}

pub fn process_running(name: &str) -> bool {
    let want = name.trim_end_matches(".exe").to_lowercase();
    processes().any(|(_, c)| c == want)
}

pub fn find_process_path(name: &str) -> Option<String> {
    let want = name.trim_end_matches(".exe").to_lowercase();
    processes().find(|(_, c)| *c == want).map(|(pid, _)| exe_of(pid).1)
}

pub fn powertoys_grab_and_move_on() -> bool {
    false
}

/// Cat Key may read the keyboard and type (linux_hook.rs says how it's allowed).
pub fn keyboard_allowed() -> bool {
    crate::hook::keyboard_allowed()
}

pub fn reset_permissions(_services: &[&str]) {}

pub fn running_from_temp_place() -> bool {
    false
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_menu_entry_reads_its_name_and_program() {
        let dir = std::env::temp_dir().join(format!("catkey-desktop-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("org.example.Cat.desktop");
        std::fs::write(&p, "[Desktop Entry]\nType=Application\nName=Cat\nExec=/usr/bin/cat-app %U\nIcon=cat\n[Desktop Action New]\nName=New\nExec=x\n").unwrap();
        let e = super::parse_entry(&p).unwrap();
        assert_eq!((e.id.as_str(), e.name.as_str(), e.icon.as_str()), ("org.example.Cat", "Cat", "cat"));
        assert_eq!(super::exec_program(&e.exec), "/usr/bin/cat-app");
        std::fs::write(&p, "[Desktop Entry]\nType=Application\nName=Hidden\nExec=x\nNoDisplay=true\n").unwrap();
        assert!(super::parse_entry(&p).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn base64_is_standard() {
        assert_eq!(super::base64(b"Cat Key"), "Q2F0IEtleQ==");
        assert_eq!(super::base64(b"ab"), "YWI=");
    }
}
