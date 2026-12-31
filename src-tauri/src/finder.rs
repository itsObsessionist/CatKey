//! Cat Finder: Cat Key's own file browser, in black with cat icons. Your places and drives
//! on the left, the folder in the middle (a grid with picture thumbnails, or a list), a path
//! bar you can click through, and a status bar. Open, copy, cut, paste (with Explorer and
//! Finder too: it's the same clipboard), rename, new folder, and delete to the Recycle Bin
//! (the Trash on a Mac). On Windows, copying and moving go through Windows' own file
//! operations, so you get its progress window and its "replace or skip" questions.

use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub name: String,
    pub path: String,
    pub dir: bool,
    pub size: u64,
    /// Seconds since 1970.
    pub modified: u64,
    /// When it was made (seconds since 1970; 0 when the disk doesn't keep it).
    pub created: u64,
    pub ext: String,
    pub hidden: bool,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Listing {
    pub path: String,
    pub parent: Option<String>,
    pub entries: Vec<Entry>,
    /// Free and total bytes on the drive it's on.
    pub free: u64,
    pub total: u64,
    /// Asked to go to a file: its folder is listed, and this is the file to pick in it.
    pub select: Option<String>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Place {
    pub id: String,
    pub label: String,
    pub path: String,
    pub free: u64,
    pub total: u64,
}

fn home() -> PathBuf {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/"))
}

/// Free and total bytes of the drive a path is on.
fn space(path: &Path) -> (u64, u64) {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
        let w = crate::win::wide(&path.to_string_lossy());
        let (mut free, mut total, mut all_free) = (0u64, 0u64, 0u64);
        if GetDiskFreeSpaceExW(w.as_ptr(), &mut free, &mut total, &mut all_free) != 0 {
            return (free, total);
        }
        (0, 0)
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        (0, 0)
    }
}

fn is_hidden(name: &str, md: &std::fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        let a = md.file_attributes();
        let _ = name;
        a & 0x2 != 0 || a & 0x4 != 0
    }
    #[cfg(not(windows))]
    {
        let _ = md;
        name.starts_with('.')
    }
}

/// A path as you'd paste it: quotes off, "~" is your home folder, "file://" links work too.
fn tidy_path(path: &str) -> PathBuf {
    let t = path.trim().trim_matches(|c| c == '"' || c == '\'');
    let t = t.strip_prefix("file://").map(|r| r.replace("%20", " ")).unwrap_or_else(|| t.to_string());
    if t.is_empty() {
        return home();
    }
    if t == "~" {
        return home();
    }
    if let Some(rest) = t.strip_prefix("~/").or_else(|| t.strip_prefix("~\\")) {
        return home().join(rest);
    }
    PathBuf::from(t)
}

fn list(path: &str) -> Result<Listing, String> {
    let mut p = tidy_path(path);
    // A file: its folder, with the file picked.
    let mut select = None;
    if p.is_file() {
        if let Some(parent) = p.parent() {
            select = Some(p.to_string_lossy().to_string());
            p = parent.to_path_buf();
        }
    }
    let rd = std::fs::read_dir(&p).map_err(|e| match e.kind() {
        std::io::ErrorKind::PermissionDenied => "Cat Key isn't allowed to look in there.".to_string(),
        std::io::ErrorKind::NotFound => "That folder isn't there any more.".to_string(),
        _ => format!("Couldn't open it: {e}"),
    })?;
    let mut entries = Vec::new();
    for e in rd.flatten().take(20_000) {
        let name = e.file_name().to_string_lossy().to_string();
        let Ok(md) = e.metadata() else { continue };
        let dir = md.is_dir();
        let ext = if dir { String::new() } else { Path::new(&name).extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default() };
        let secs = |t: std::io::Result<std::time::SystemTime>| t.ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
        let modified = secs(md.modified());
        let created = secs(md.created());
        entries.push(Entry { hidden: is_hidden(&name, &md), name, path: e.path().to_string_lossy().to_string(), dir, size: if dir { 0 } else { md.len() }, modified, created, ext });
    }
    let (free, total) = space(&p);
    Ok(Listing { path: p.to_string_lossy().to_string(), parent: p.parent().map(|x| x.to_string_lossy().to_string()), entries, free, total, select })
}

fn places() -> Vec<Place> {
    let h = home();
    let mut out = vec![Place { id: "home".into(), label: "Home".into(), path: h.to_string_lossy().to_string(), free: 0, total: 0 }];
    for (id, label, sub) in [("desktop", "Desktop", "Desktop"), ("documents", "Documents", "Documents"), ("downloads", "Downloads", "Downloads"), ("pictures", "Pictures", "Pictures"), ("music", "Music", "Music"), ("videos", "Videos", if cfg!(windows) { "Videos" } else { "Movies" })] {
        let p = h.join(sub);
        if p.is_dir() {
            out.push(Place { id: id.into(), label: label.into(), path: p.to_string_lossy().to_string(), free: 0, total: 0 });
        }
    }
    #[cfg(windows)]
    unsafe {
        let mask = windows_sys::Win32::Storage::FileSystem::GetLogicalDrives();
        for i in 0..26u32 {
            if mask & (1 << i) == 0 {
                continue;
            }
            let root = format!("{}:\\", (b'A' + i as u8) as char);
            let w = crate::win::wide(&root);
            let kind = windows_sys::Win32::Storage::FileSystem::GetDriveTypeW(w.as_ptr());
            // removable 2, fixed 3, remote 4, cd 5, ram 6
            if !(2..=4).contains(&kind) {
                continue;
            }
            let (free, total) = space(Path::new(&root));
            if total == 0 {
                continue;
            }
            let mut name = [0u16; 128];
            let label = if windows_sys::Win32::Storage::FileSystem::GetVolumeInformationW(w.as_ptr(), name.as_mut_ptr(), 128, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), 0) != 0 {
                let n = String::from_utf16_lossy(&name[..name.iter().position(|c| *c == 0).unwrap_or(0)]);
                if n.is_empty() { format!("Local disk ({})", &root[..2]) } else { format!("{n} ({})", &root[..2]) }
            } else {
                root[..2].to_string()
            };
            out.push(Place { id: if kind == 2 { "usb".into() } else if kind == 4 { "net".into() } else { "drive".into() }, label, path: root, free, total });
        }
    }
    #[cfg(not(windows))]
    {
        out.push(Place { id: "drive".into(), label: "Macintosh HD".into(), path: "/".into(), free: 0, total: 0 });
        if let Ok(rd) = std::fs::read_dir("/Volumes") {
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if name != "Macintosh HD" {
                    out.push(Place { id: "usb".into(), label: name, path: e.path().to_string_lossy().to_string(), free: 0, total: 0 });
                }
            }
        }
    }
    out
}

// ------------------------------------------------------------------ file operations

/// Copy or move files into a folder (Windows: its own copy, with progress and questions).
fn transfer(app: &AppHandle, from: &[String], to: &str, mv: bool) -> Result<(), String> {
    if from.is_empty() {
        return Ok(());
    }
    #[cfg(windows)]
    {
        let hwnd = app.get_webview_window("finder").and_then(|w| w.hwnd().ok()).map(|h| h.0 as windows_sys::Win32::Foundation::HWND).unwrap_or(std::ptr::null_mut());
        // Into the folder they're already in: copies get "- Copy" names, like Explorer.
        let same = from.iter().all(|f| Path::new(f).parent().map(|p| p == Path::new(to)).unwrap_or(false));
        if mv && same {
            return Ok(());
        }
        shell_op(hwnd, if mv { 1 } else { 2 }, from, Some(to), if same { 0x0008 } else { 0 })
    }
    #[cfg(not(windows))]
    {
        let _ = app;
        for f in from {
            let src = Path::new(f);
            let name = src.file_name().ok_or("bad name")?;
            let mut dst = Path::new(to).join(name);
            if dst == src {
                if mv {
                    continue;
                }
                dst = unique(&dst);
            } else if dst.exists() {
                dst = unique(&dst);
            }
            if mv {
                if std::fs::rename(src, &dst).is_err() {
                    copy_all(src, &dst).map_err(|e| e.to_string())?;
                    if src.is_dir() { std::fs::remove_dir_all(src) } else { std::fs::remove_file(src) }.map_err(|e| e.to_string())?;
                }
            } else {
                copy_all(src, &dst).map_err(|e| e.to_string())?;
            }
        }
        Ok(())
    }
}

#[cfg(not(windows))]
fn unique(p: &Path) -> PathBuf {
    let stem = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let ext = p.extension().map(|s| format!(".{}", s.to_string_lossy())).unwrap_or_default();
    for i in 1..1000 {
        let n = p.with_file_name(format!("{stem} copy{}{ext}", if i == 1 { String::new() } else { format!(" {i}") }));
        if !n.exists() {
            return n;
        }
    }
    p.to_path_buf()
}

#[cfg(not(windows))]
fn copy_all(src: &Path, dst: &Path) -> std::io::Result<()> {
    if src.is_dir() {
        std::fs::create_dir_all(dst)?;
        for e in std::fs::read_dir(src)?.flatten() {
            copy_all(&e.path(), &dst.join(e.file_name()))?;
        }
        Ok(())
    } else {
        std::fs::copy(src, dst).map(|_| ())
    }
}

/// SHFileOperation: 1 move, 2 copy, 3 delete (with undo: to the Recycle Bin).
#[cfg(windows)]
fn shell_op(hwnd: windows_sys::Win32::Foundation::HWND, func: u32, from: &[String], to: Option<&str>, extra: u16) -> Result<(), String> {
    use windows_sys::Win32::UI::Shell::{SHFileOperationW, SHFILEOPSTRUCTW};
    let mut list: Vec<u16> = Vec::new();
    for f in from {
        list.extend(f.encode_utf16());
        list.push(0);
    }
    list.push(0);
    let to_w: Option<Vec<u16>> = to.map(|t| t.encode_utf16().chain([0, 0]).collect());
    const FOF_ALLOWUNDO: u16 = 0x0040;
    const FOF_NOCONFIRMMKDIR: u16 = 0x0200;
    const FOF_NOCONFIRMATION: u16 = 0x0010;
    let flags = FOF_ALLOWUNDO | FOF_NOCONFIRMMKDIR | extra | if func == 3 { FOF_NOCONFIRMATION } else { 0 };
    let mut op: SHFILEOPSTRUCTW = unsafe { std::mem::zeroed() };
    op.hwnd = hwnd;
    op.wFunc = func;
    op.pFrom = list.as_ptr();
    op.pTo = to_w.as_ref().map(|t| t.as_ptr()).unwrap_or(std::ptr::null());
    op.fFlags = flags;
    let r = unsafe { SHFileOperationW(&mut op) };
    if r != 0 && r != 0x4C7 {
        return Err(format!("Windows couldn't finish that (error {r:#x})."));
    }
    Ok(())
}

/// Files to the Recycle Bin (the Cat Dock's litter box), where they can still be put back.
#[cfg(windows)]
pub fn to_recycle_bin(paths: &[String]) -> Result<(), String> {
    shell_op(std::ptr::null_mut(), 3, paths, None, 0)
}

fn trash(app: &AppHandle, paths: &[String]) -> Result<(), String> {
    #[cfg(windows)]
    {
        let hwnd = app.get_webview_window("finder").and_then(|w| w.hwnd().ok()).map(|h| h.0 as windows_sys::Win32::Foundation::HWND).unwrap_or(std::ptr::null_mut());
        shell_op(hwnd, 3, paths, None, 0)
    }
    #[cfg(not(windows))]
    {
        let _ = app;
        let bin = home().join(".Trash");
        for p in paths {
            let src = Path::new(p);
            let mut dst = bin.join(src.file_name().ok_or("bad name")?);
            if dst.exists() {
                dst = unique(&dst);
            }
            std::fs::rename(src, &dst).map_err(|e| format!("Couldn't move it to the Trash: {e}"))?;
        }
        Ok(())
    }
}

// ------------------------------------------------------------------ the window

/// Open Cat Finder (at `path`, or where it was). Always from a thread of its own: its button
/// asks for this from a page, and on Windows a window made while the app is answering a page
/// never finishes being made, and nothing else reaches the app after that.
pub fn open(app: &AppHandle, path: Option<String>) {
    let app = app.clone();
    spawn!(move || {
        use std::sync::atomic::{AtomicU64, Ordering};
        // When the open going on started (ms); a second click meanwhile waits for it. One that
        // never finished (Windows can leave a window half made) stops counting after a while,
        // so the button never goes dead.
        static OPENING: AtomicU64 = AtomicU64::new(0);
        let now = crate::catstart::now_ms();
        let was = OPENING.load(Ordering::SeqCst);
        if was != 0 && now.saturating_sub(was) < 6000 {
            return;
        }
        OPENING.store(now.max(1), Ordering::SeqCst);
        open_now(&app, path);
        OPENING.store(0, Ordering::SeqCst);
    });
}

fn open_now(app: &AppHandle, path: Option<String>) {
    let t0 = std::time::Instant::now();
    if let Some(w) = app.get_webview_window("finder") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        if let Some(p) = path.clone() {
            let _ = app.emit_to("finder", "ck://finder-go", p);
        }
        // A window that was on its way out (closed a moment ago, or put away while unused)
        // doesn't come back: make a new one.
        std::thread::sleep(std::time::Duration::from_millis(400));
        if w.is_visible().unwrap_or(false) {
            crate::log("cat finder: shown again");
            return;
        }
        crate::log("cat finder: the old window didn't come back; making a new one");
        let _ = w.destroy();
        for _ in 0..20 {
            if app.get_webview_window("finder").is_none() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    }
    let url = match &path {
        Some(p) => format!("finder.html?at={}", urlencode(p)),
        None => "finder.html".into(),
    };
    crate::log("cat finder: making its window");
    let b = WebviewWindowBuilder::new(app, "finder", WebviewUrl::App(url.into()))
        .additional_browser_args(crate::WEB_ARGS)
        .title("Cat Finder")
        .inner_size(1120.0, 720.0)
        .min_inner_size(640.0, 420.0)
        .decorations(false)
        .shadow(true)
        .resizable(true)
        .center()
        .visible(true)
        .focused(true);
    // Drops come through the system (Cat Finder's own drags too): where they land decides.
    match b.build() {
        Ok(w) => {
            crate::log(&format!("cat finder: window made ({} ms), shown {}", t0.elapsed().as_millis(), w.is_visible().unwrap_or(false)));
            if !w.is_visible().unwrap_or(false) {
                let _ = w.show();
                let _ = w.set_focus();
            }
        }
        Err(e) => crate::log(&format!("cat finder window: {e}")),
    }
}

fn urlencode(s: &str) -> String {
    s.bytes().map(|b| match b {
        b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
        _ => format!("%{b:02X}"),
    }).collect()
}

// ------------------------------------------------------------------ commands

#[tauri::command]
pub fn finder_open(app: AppHandle, path: Option<String>) {
    open(&app, path);
}

#[tauri::command]
pub async fn finder_list(path: String) -> Result<Listing, String> {
    tauri::async_runtime::spawn_blocking(move || list(&path)).await.map_err(|e| e.to_string())?
}

/// Go to a file by its name: up to 60 things under `under` (your home folder when empty)
/// whose names hold `query`. A Mac asks Spotlight; Windows (or no Spotlight) looks itself,
/// briefly, skipping hidden folders.
pub(crate) fn search(query: &str, under: &str) -> Vec<Entry> {
    let q = query.trim().to_lowercase();
    if q.chars().count() < 2 {
        return Vec::new();
    }
    let root = if under.trim().is_empty() { home() } else { tidy_path(under) };
    let entry = |p: &Path| -> Option<Entry> {
        let md = std::fs::metadata(p).ok()?;
        let name = p.file_name()?.to_string_lossy().to_string();
        let dir = md.is_dir();
        let ext = if dir { String::new() } else { p.extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default() };
        let secs = |t: std::io::Result<std::time::SystemTime>| t.ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
        Some(Entry { hidden: is_hidden(&name, &md), name, path: p.to_string_lossy().to_string(), dir, size: if dir { 0 } else { md.len() }, modified: secs(md.modified()), created: secs(md.created()), ext })
    };
    #[cfg(target_os = "macos")]
    {
        let out = std::process::Command::new("/usr/bin/mdfind").arg("-onlyin").arg(&root).arg("-name").arg(query.trim()).output();
        if let Ok(o) = out {
            if o.status.success() {
                let mut hits: Vec<Entry> = String::from_utf8_lossy(&o.stdout)
                    .lines()
                    .filter(|l| !l.contains("/Library/") && !l.split('/').any(|part| part.starts_with('.')))
                    .take(60)
                    .filter_map(|l| entry(Path::new(l)))
                    .collect();
                // The names that start with it first, then the newest.
                hits.sort_by_key(|e| (!e.name.to_lowercase().starts_with(&q), std::cmp::Reverse(e.modified)));
                return hits;
            }
        }
    }
    let skip = ["appdata", "node_modules", "library", "$recycle.bin", "windows", "program files", "program files (x86)", "programdata", "target"];
    let started = std::time::Instant::now();
    let mut queue = std::collections::VecDeque::from([root]);
    let mut hits = Vec::new();
    let mut seen = 0usize;
    while let Some(dir) = queue.pop_front() {
        if hits.len() >= 60 || seen > 6000 || started.elapsed() > std::time::Duration::from_millis(1600) {
            break;
        }
        seen += 1;
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            let low = name.to_lowercase();
            if name.starts_with('.') {
                continue;
            }
            let is_dir = e.file_type().map(|t| t.is_dir()).unwrap_or(false);
            if low.contains(&q) {
                if let Some(x) = entry(&e.path()) {
                    if !x.hidden {
                        hits.push(x);
                    }
                }
            }
            if is_dir && !skip.contains(&low.as_str()) {
                queue.push_back(e.path());
            }
        }
    }
    hits.sort_by_key(|e| (!e.name.to_lowercase().starts_with(&q), std::cmp::Reverse(e.modified)));
    hits.truncate(60);
    hits
}

#[tauri::command]
pub async fn finder_search(query: String, under: Option<String>) -> Vec<Entry> {
    tauri::async_runtime::spawn_blocking(move || search(&query, under.as_deref().unwrap_or(""))).await.unwrap_or_default()
}

static DRAG_ICON: &[u8] = include_bytes!("../icons/64x64.png");

/// Drag the picked files out as real files: into a folder, the Finder or File Explorer, a
/// chat window, an editor… (a copy; dropped back into Cat Finder, it moves them itself).
#[tauri::command]
pub async fn finder_drag_out(app: AppHandle, window: tauri::WebviewWindow, paths: Vec<String>) -> Result<bool, String> {
    #[cfg(any(windows, target_os = "macos"))]
    {
        let files: Vec<PathBuf> = paths.iter().map(PathBuf::from).filter(|p| p.exists()).collect();
        if files.is_empty() {
            return Err("Those files aren't there any more.".into());
        }
        let (tx, rx) = std::sync::mpsc::channel::<bool>();
        let w = window.clone();
        app.run_on_main_thread(move || {
            let done = tx.clone();
            let r = drag::start_drag(
                &w,
                drag::DragItem::Files(files),
                drag::Image::Raw(DRAG_ICON.to_vec()),
                move |result, _| {
                    let _ = done.send(matches!(result, drag::DragResult::Dropped));
                },
                drag::Options { skip_animatation_on_cancel_or_failure: false, mode: drag::DragMode::Copy },
            );
            if r.is_err() {
                let _ = tx.send(false);
            }
        })
        .map_err(|e| e.to_string())?;
        Ok(tauri::async_runtime::spawn_blocking(move || rx.recv_timeout(std::time::Duration::from_secs(600)).unwrap_or(false)).await.unwrap_or(false))
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = (app, window, paths);
        Err("Not here.".into())
    }
}

#[tauri::command]
pub async fn finder_places() -> Vec<Place> {
    tauri::async_runtime::spawn_blocking(places).await.unwrap_or_default()
}

/// Open a file with its usual app (a folder: Cat Finder goes there itself).
#[tauri::command]
pub fn finder_launch(path: String) -> Result<(), String> {
    #[cfg(any(windows, target_os = "linux"))]
    {
        crate::win::launch(&path, "")
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open").arg(&path).spawn().map(|_| ()).map_err(|e| e.to_string())
    }
}

/// This folder in Windows' File Explorer (or the Mac's Finder): opened, or with `select`,
/// the folder it's in with it picked.
#[tauri::command]
pub fn finder_native(path: String, select: bool) -> Result<(), String> {
    if select {
        crate::win::reveal_path(&path)
    } else {
        crate::win::open_path(&path)
    }
}

/// Show it in Windows' File Explorer (or the Mac's Finder).
#[tauri::command]
pub fn finder_reveal(path: String) -> Result<(), String> {
    #[cfg(any(windows, target_os = "linux"))]
    {
        crate::win::reveal_path(&path)
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open").arg("-R").arg(&path).spawn().map(|_| ()).map_err(|e| e.to_string())
    }
}

/// Copy or cut: onto the clipboard, the way Explorer does it, so you can paste anywhere.
#[tauri::command]
pub fn finder_copy(paths: Vec<String>, cut: bool) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        // Linux: the files' addresses go on the clipboard (file managers paste them); a cut is kept here.
        *MAC_CUT.lock().unwrap() = if cut { paths.clone() } else { Vec::new() };
        return crate::win::clipboard_write_files(&paths, cut).then_some(()).ok_or_else(|| "The clipboard is busy; try again.".to_string());
    }
    #[cfg(windows)]
    {
        if crate::win::clipboard_write_files(&paths, cut) { Ok(()) } else { Err("The clipboard is busy; try again.".into()) }
    }
    #[cfg(target_os = "macos")]
    {
        // A Mac has no "cut" for files on the clipboard: Cat Finder remembers it itself.
        *MAC_CUT.lock().unwrap() = if cut { paths.clone() } else { Vec::new() };
        crate::win::clipboard_write_files(&paths, cut).then_some(()).ok_or_else(|| "The clipboard is busy; try again.".to_string())
    }
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
static MAC_CUT: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// Paste what's on the clipboard (copied or cut, here or in Explorer) into `to`.
#[tauri::command]
pub async fn finder_paste(app: AppHandle, to: String) -> Result<usize, String> {
    tauri::async_runtime::spawn_blocking(move || {
        #[cfg(windows)]
        let (files, cut) = crate::win::clipboard_files().ok_or("There are no files on the clipboard.")?;
        #[cfg(target_os = "linux")]
        let (files, cut) = {
            let text = crate::win::clipboard_text().unwrap_or_default();
            let files: Vec<String> = text.lines().filter_map(|l| l.trim().strip_prefix("file://").map(str::to_string)).collect();
            if files.is_empty() {
                return Err("There are no files on the clipboard.".into());
            }
            let mut was_cut = MAC_CUT.lock().unwrap();
            let cut = !was_cut.is_empty() && *was_cut == files;
            if cut {
                was_cut.clear();
            }
            (files, cut)
        };
        #[cfg(target_os = "macos")]
        let (files, cut) = {
            let files = crate::win::clipboard_read().map(|c| c.files).filter(|f| !f.is_empty()).ok_or("There are no files on the clipboard.")?;
            let mut was_cut = MAC_CUT.lock().unwrap();
            let cut = !was_cut.is_empty() && *was_cut == files;
            if cut {
                was_cut.clear();
            }
            (files, cut)
        };
        transfer(&app, &files, &to, cut)?;
        #[cfg(windows)]
        if cut {
            crate::win::clipboard_write_text("");
        }
        Ok(files.len())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Move files here (dragged from one folder of Cat Finder to another).
#[tauri::command]
pub async fn finder_move(app: AppHandle, paths: Vec<String>, to: String, copy: bool) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || transfer(&app, &paths, &to, !copy)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn finder_delete(app: AppHandle, paths: Vec<String>) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || trash(&app, &paths)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn finder_rename(path: String, name: String) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() || name.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|']) {
        return Err("A name can't have / \\ : * ? \" < > or | in it.".into());
    }
    let src = Path::new(&path);
    let dst = src.with_file_name(name);
    if dst.exists() && dst.to_string_lossy().to_lowercase() != path.to_lowercase() {
        return Err("Something here already has that name.".into());
    }
    std::fs::rename(src, &dst).map_err(|e| format!("Couldn't rename it: {e}"))?;
    Ok(dst.to_string_lossy().to_string())
}

#[tauri::command]
pub fn finder_new_folder(at: String) -> Result<String, String> {
    let base = Path::new(&at);
    for i in 1..1000 {
        let p = base.join(if i == 1 { "New folder".to_string() } else { format!("New folder ({i})") });
        if !p.exists() {
            std::fs::create_dir(&p).map_err(|e| format!("Couldn't make a folder here: {e}"))?;
            return Ok(p.to_string_lossy().to_string());
        }
    }
    Err("Couldn't make a folder here.".into())
}

/// Everything the Review pane says about one thing, beyond what the list already knows.
#[derive(Serialize, Default, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Details {
    /// What the system calls this kind of file ("PNG File", "MP4 Video", "File folder").
    pub kind: String,
    /// Seconds since 1970 (0: the disk doesn't keep it).
    pub created: u64,
    pub modified: u64,
    pub accessed: u64,
    pub size: u64,
    /// A folder: how many things are in it (counted up to 10,000; `more` past that).
    pub items: Option<u64>,
    pub more: bool,
    /// A picture or a video: its size in pixels.
    pub width: Option<u32>,
    pub height: Option<u32>,
    /// A video or a sound: how long, in seconds.
    pub secs: Option<f64>,
    pub read_only: bool,
    pub hidden: bool,
}

pub(crate) fn details(path: &str) -> Result<Details, String> {
    let md = std::fs::metadata(path).map_err(|e| format!("Couldn't read it: {e}"))?;
    let secs = |t: std::io::Result<std::time::SystemTime>| t.ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
    let name = Path::new(path).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let mut d = Details {
        created: secs(md.created()),
        modified: secs(md.modified()),
        accessed: secs(md.accessed()),
        size: if md.is_dir() { 0 } else { md.len() },
        read_only: md.permissions().readonly(),
        hidden: is_hidden(&name, &md),
        ..Default::default()
    };
    if md.is_dir() {
        let mut n = 0u64;
        if let Ok(rd) = std::fs::read_dir(path) {
            for _ in rd {
                n += 1;
                if n >= 10_000 {
                    d.more = true;
                    break;
                }
            }
        }
        d.items = Some(n);
    }
    #[cfg(windows)]
    {
        d.kind = crate::win::type_name(path);
        if !md.is_dir() {
            (d.width, d.height, d.secs) = crate::win::media_props(path);
        }
    }
    #[cfg(target_os = "macos")]
    {
        d.kind = crate::mac_meta::kind(path).unwrap_or_default();
        if !md.is_dir() {
            (d.width, d.height, d.secs) = crate::mac_meta::media(path);
        }
    }
    Ok(d)
}

/// For the Mac checks: what Cat Finder asks about each file in `dir` (its details and its
/// Quick Look picture), one by one, with each answer in the log. A crash stops here, at the
/// file it was on.
#[cfg(target_os = "macos")]
pub fn check(dir: &str) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut paths: Vec<String> = rd.filter_map(|e| e.ok()).map(|e| e.path().to_string_lossy().to_string()).collect();
    paths.sort();
    for p in paths {
        // Printed as it goes: a crash stops right after the step it was in.
        eprintln!("finder check: {p}: metadata");
        let _ = std::fs::metadata(&p);
        eprintln!("finder check: {p}: kind (own thread)");
        let p1 = p.clone();
        let k = spawn!(move || crate::mac_meta::kind(&p1)).join();
        eprintln!("finder check: {p}: kind {k:?}; media (own thread)");
        let p1 = p.clone();
        let m = spawn!(move || crate::mac_meta::media(&p1)).join();
        eprintln!("finder check: {p}: media {m:?}; quick look (own thread)");
        let p2 = p.clone();
        let t = spawn!(move || crate::mac_meta::quick_look(&p2, 256).map(|u| u.len())).join();
        eprintln!("finder check: {p}: quick look {t:?}; icon");
        let i = crate::win::icon_data_url_sized(&p, 256.0).map(|u| u.len());
        eprintln!("finder check: {p}: icon {i:?}; details");
        let d = details(&p).map(|d| format!("{} {:?}x{:?} {:?}s", d.kind, d.width, d.height, d.secs));
        eprintln!("finder check: {p}: done {d:?}");
    }
}

/// The Review pane: what one picked thing is (off the main thread: a network drive can be slow).
#[tauri::command]
pub async fn finder_details(path: String) -> Result<Details, String> {
    tauri::async_runtime::spawn_blocking(move || details(&path)).await.map_err(|e| e.to_string())?
}

/// A picture's (or video's, or document's) thumbnail, as a PNG data URL.
#[tauri::command]
pub async fn finder_thumb(path: String, size: Option<u32>) -> Option<String> {
    tauri::async_runtime::spawn_blocking(move || {
        #[cfg(windows)]
        {
            crate::win::thumbnail(&path, size.unwrap_or(128))
        }
        #[cfg(target_os = "macos")]
        {
            crate::mac_meta::thumbnail(&path, size.unwrap_or(128))
        }
        #[cfg(not(any(windows, target_os = "macos")))]
        {
            let _ = (path, size);
            None
        }
    })
    .await
    .ok()
    .flatten()
}

/// The window's own buttons (its title bar is drawn by the page).
#[tauri::command]
pub fn finder_window(app: AppHandle, what: String) {
    let Some(w) = app.get_webview_window("finder") else { return };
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
            let _ = w.close();
        }
    }
}
