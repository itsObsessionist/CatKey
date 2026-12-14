//! Your notifications, on the island: the ones your apps sent (as Windows' own list keeps
//! them, or macOS's), newest first; a new one pops up on the island as it comes.
//!
//! Read only, from the system's own record of them on this computer: Windows keeps it in
//! a small database in your user folder (read with Windows' own SQLite, winsqlite3.dll);
//! macOS keeps one too, which it lets an app read only with Full Disk Access. Nothing is
//! sent anywhere, and nothing in the system's list is changed: clearing them here clears
//! them from the island.

use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Notice {
    /// The system's own number for it.
    pub id: String,
    /// The app's name ("Discord").
    pub app: String,
    /// What opens the app (and gives its icon): a Start-menu ID on Windows, a bundle on a Mac.
    pub open: String,
    pub title: String,
    pub body: String,
    /// When it came (ms since 1970).
    pub at: i64,
}

#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Notices {
    pub items: Vec<Notice>,
    /// Why there are none to show, in a line, when the system won't say.
    pub problem: Option<String>,
    /// The problem has a fix in the system's settings (macOS: Full Disk Access).
    pub fix: Option<String>,
}

static APP: Mutex<Option<AppHandle>> = Mutex::new(None);
static LAST: Mutex<Option<Notices>> = Mutex::new(None);
static WATCHING: AtomicBool = AtomicBool::new(false);

/// Text out of a notification's XML (Windows): every <text> in order, entities undone.
#[cfg_attr(not(windows), allow(dead_code))]
fn texts_of(xml: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(a) = rest.find("<text") {
        let after = &rest[a + 5..];
        let Some(gt) = after.find('>') else { break };
        if after[..gt].ends_with('/') {
            rest = &after[gt + 1..];
            continue;
        }
        let body = &after[gt + 1..];
        let Some(end) = body.find("</text>") else { break };
        let t = body[..end]
            .replace("<![CDATA[", "")
            .replace("]]>", "")
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&apos;", "'")
            .replace("&#39;", "'")
            .replace("&amp;", "&");
        let t = t.trim().to_string();
        if !t.is_empty() {
            out.push(t);
        }
        rest = &body[end + 7..];
    }
    out
}

// ------------------------------------------------------------------ Windows

#[cfg(windows)]
mod imp {
    use super::*;
    use std::ffi::{c_char, c_int, c_void, CStr};
    use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

    type Open = unsafe extern "system" fn(*const c_char, *mut *mut c_void, c_int, *const c_char) -> c_int;
    type Prepare = unsafe extern "system" fn(*mut c_void, *const c_char, c_int, *mut *mut c_void, *mut *const c_char) -> c_int;
    type Step = unsafe extern "system" fn(*mut c_void) -> c_int;
    type ColInt = unsafe extern "system" fn(*mut c_void, c_int) -> i64;
    type ColText = unsafe extern "system" fn(*mut c_void, c_int) -> *const u8;
    type ColBytes = unsafe extern "system" fn(*mut c_void, c_int) -> c_int;
    type Finalize = unsafe extern "system" fn(*mut c_void) -> c_int;
    type Close = unsafe extern "system" fn(*mut c_void) -> c_int;
    type Busy = unsafe extern "system" fn(*mut c_void, c_int) -> c_int;

    struct Lite {
        open: Open,
        prepare: Prepare,
        step: Step,
        int64: ColInt,
        text: ColText,
        blob: ColText,
        bytes: ColBytes,
        finalize: Finalize,
        close: Close,
        busy: Busy,
    }

    /// Windows' own SQLite (in Windows since 10), found once.
    fn lite() -> Option<&'static Lite> {
        static L: std::sync::OnceLock<Option<Lite>> = std::sync::OnceLock::new();
        L.get_or_init(|| unsafe {
            let name: Vec<u16> = "winsqlite3.dll".encode_utf16().chain(Some(0)).collect();
            let m = LoadLibraryW(name.as_ptr());
            if m.is_null() {
                return None;
            }
            macro_rules! f {
                ($n:literal) => {
                    std::mem::transmute(GetProcAddress(m, concat!($n, "\0").as_ptr())?)
                };
            }
            Some(Lite {
                open: f!("sqlite3_open_v2"),
                prepare: f!("sqlite3_prepare_v2"),
                step: f!("sqlite3_step"),
                int64: f!("sqlite3_column_int64"),
                text: f!("sqlite3_column_text"),
                blob: f!("sqlite3_column_blob"),
                bytes: f!("sqlite3_column_bytes"),
                finalize: f!("sqlite3_finalize"),
                close: f!("sqlite3_close"),
                busy: f!("sqlite3_busy_timeout"),
            })
        })
        .as_ref()
    }

    /// Start-menu IDs and their names (cached a while: reading the Apps folder takes a moment).
    fn names() -> std::collections::HashMap<String, String> {
        static N: Mutex<Option<(std::time::Instant, std::collections::HashMap<String, String>)>> = Mutex::new(None);
        let mut g = N.lock().unwrap();
        if let Some((at, m)) = g.as_ref() {
            if at.elapsed() < Duration::from_secs(600) {
                return m.clone();
            }
        }
        let m: std::collections::HashMap<String, String> = crate::win::start_apps().into_iter().map(|(n, id)| (id.to_lowercase(), n)).collect();
        *g = Some((std::time::Instant::now(), m.clone()));
        m
    }

    fn name_for(id: &str, names: &std::collections::HashMap<String, String>) -> String {
        if let Some(n) = names.get(&id.to_lowercase()) {
            return n.clone();
        }
        // "Vendor.App_hash!App", "C:\…\app.exe" or "{GUID}\…\app.exe": the readable part.
        let tail = id.rsplit(['\\', '/']).next().unwrap_or(id);
        let tail = tail.split('!').next().unwrap_or(tail);
        let tail = tail.split('_').next().unwrap_or(tail);
        let tail = tail.trim_end_matches(".exe").trim_end_matches(".EXE");
        let tail = tail.rsplit('.').next().unwrap_or(tail);
        let mut c = tail.chars();
        c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
    }

    pub fn read() -> Notices {
        let Some(l) = lite() else { return Notices { problem: Some("This Windows can't show its notifications to apps.".into()), ..Default::default() } };
        let base = std::env::var("LOCALAPPDATA").unwrap_or_default();
        let path = format!("{base}\\Microsoft\\Windows\\Notifications\\wpndatabase.db\0");
        unsafe {
            let mut db: *mut c_void = std::ptr::null_mut();
            // Read only: Windows keeps writing it.
            if (l.open)(path.as_ptr() as *const c_char, &mut db, 1, std::ptr::null()) != 0 || db.is_null() {
                if !db.is_null() {
                    (l.close)(db);
                }
                return Notices { problem: Some("Windows' list of notifications couldn't be read just now.".into()), ..Default::default() };
            }
            (l.busy)(db, 400);
            let sql = "SELECT n.Id, h.PrimaryId, n.ArrivalTime, n.Payload FROM Notification n JOIN NotificationHandler h ON n.HandlerId = h.RecordId WHERE n.Type = 'toast' ORDER BY n.ArrivalTime DESC LIMIT 60\0";
            let mut st: *mut c_void = std::ptr::null_mut();
            let mut items = Vec::new();
            if (l.prepare)(db, sql.as_ptr() as *const c_char, -1, &mut st, std::ptr::null_mut()) == 0 && !st.is_null() {
                let names = names();
                // SQLITE_ROW
                while (l.step)(st) == 100 {
                    let id = (l.int64)(st, 0);
                    let p = (l.text)(st, 1);
                    let aumid = if p.is_null() { String::new() } else { CStr::from_ptr(p as *const c_char).to_string_lossy().to_string() };
                    let ft = (l.int64)(st, 2);
                    let b = (l.blob)(st, 3);
                    let n = (l.bytes)(st, 3).max(0) as usize;
                    let xml = if b.is_null() { String::new() } else { String::from_utf8_lossy(std::slice::from_raw_parts(b, n)).to_string() };
                    let mut t = texts_of(&xml).into_iter();
                    let title = t.next().unwrap_or_default();
                    let body = t.collect::<Vec<_>>().join(" · ");
                    if title.is_empty() && body.is_empty() {
                        continue;
                    }
                    // FILETIME: 100 ns steps since 1601.
                    let at = ft / 10_000 - 11_644_473_600_000;
                    items.push(Notice { id: id.to_string(), app: name_for(&aumid, &names), open: aumid, title, body, at });
                }
                (l.finalize)(st);
            }
            (l.close)(db);
            Notices { items, problem: None, fix: None }
        }
    }

    pub fn open_app(open: &str) -> Result<(), String> {
        if open.contains(":\\") && open.to_lowercase().ends_with(".exe") {
            crate::win::launch(open, "")
        } else {
            crate::win::launch_app_id(open)
        }
    }
}

// ------------------------------------------------------------------ the Mac

#[cfg(target_os = "macos")]
mod imp {
    use super::*;
    use std::ffi::{c_char, c_int, c_void, CStr};

    #[link(name = "sqlite3")]
    unsafe extern "C" {
        fn sqlite3_open_v2(path: *const c_char, db: *mut *mut c_void, flags: c_int, vfs: *const c_char) -> c_int;
        fn sqlite3_prepare_v2(db: *mut c_void, sql: *const c_char, n: c_int, st: *mut *mut c_void, tail: *mut *const c_char) -> c_int;
        fn sqlite3_step(st: *mut c_void) -> c_int;
        fn sqlite3_column_int64(st: *mut c_void, i: c_int) -> i64;
        fn sqlite3_column_double(st: *mut c_void, i: c_int) -> f64;
        fn sqlite3_column_text(st: *mut c_void, i: c_int) -> *const u8;
        fn sqlite3_column_blob(st: *mut c_void, i: c_int) -> *const u8;
        fn sqlite3_column_bytes(st: *mut c_void, i: c_int) -> c_int;
        fn sqlite3_finalize(st: *mut c_void) -> c_int;
        fn sqlite3_close(db: *mut c_void) -> c_int;
        fn sqlite3_busy_timeout(db: *mut c_void, ms: c_int) -> c_int;
    }

    /// Where macOS keeps them (it moved once).
    fn db_path() -> Option<String> {
        let home = std::env::var("HOME").ok()?;
        let new = format!("{home}/Library/Group Containers/group.com.apple.usernoted/db2/db");
        if std::fs::metadata(&new).is_ok() {
            return Some(new);
        }
        let dir = String::from_utf8(std::process::Command::new("/usr/bin/getconf").arg("DARWIN_USER_DIR").output().ok()?.stdout).ok()?;
        let old = format!("{}/com.apple.notificationcenter/db2/db", dir.trim().trim_end_matches('/'));
        std::fs::metadata(&old).is_ok().then_some(old).or(Some(new))
    }

    // A binary property list (what macOS keeps each notification as): just enough of it to
    // find the title, subtitle and text.
    #[derive(Debug, Clone)]
    enum P {
        S(String),
        D(Vec<(String, P)>),
        A(Vec<P>),
        O,
    }
    fn bplist(b: &[u8]) -> Option<P> {
        if b.len() < 40 || &b[..6] != b"bplist" {
            return None;
        }
        let t = &b[b.len() - 32..];
        let osz = t[6] as usize;
        let rsz = t[7] as usize;
        let n = u64::from_be_bytes(t[8..16].try_into().ok()?) as usize;
        let top = u64::from_be_bytes(t[16..24].try_into().ok()?) as usize;
        let tab = u64::from_be_bytes(t[24..32].try_into().ok()?) as usize;
        let int = |at: usize, sz: usize| -> Option<usize> { Some(b.get(at..at + sz)?.iter().fold(0usize, |a, &x| (a << 8) | x as usize)) };
        let off = |i: usize| int(tab + i * osz, osz);
        fn obj(b: &[u8], i: usize, depth: u32, off: &dyn Fn(usize) -> Option<usize>, int: &dyn Fn(usize, usize) -> Option<usize>, rsz: usize, n: usize) -> Option<P> {
            if depth > 12 || i >= n {
                return None;
            }
            let at = off(i)?;
            let m = *b.get(at)?;
            let (kind, low) = (m >> 4, (m & 0xF) as usize);
            let (len, start) = if low == 0xF && matches!(kind, 0x5 | 0x6 | 0xA | 0xD) {
                let lm = *b.get(at + 1)?;
                let sz = 1usize << (lm & 0xF);
                (int(at + 2, sz)?, at + 2 + sz)
            } else {
                (low, at + 1)
            };
            Some(match kind {
                0x5 => P::S(String::from_utf8_lossy(b.get(start..start + len)?).to_string()),
                0x6 => {
                    let u: Vec<u16> = b.get(start..start + len * 2)?.chunks(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
                    P::S(String::from_utf16_lossy(&u))
                }
                0xA => P::A((0..len).filter_map(|k| int(start + k * rsz, rsz)).filter_map(|r| obj(b, r, depth + 1, off, int, rsz, n)).collect()),
                0xD => {
                    let mut d = Vec::new();
                    for k in 0..len {
                        let kr = int(start + k * rsz, rsz)?;
                        let vr = int(start + (len + k) * rsz, rsz)?;
                        if let Some(P::S(key)) = obj(b, kr, depth + 1, off, int, rsz, n) {
                            d.push((key, obj(b, vr, depth + 1, off, int, rsz, n).unwrap_or(P::O)));
                        }
                    }
                    P::D(d)
                }
                _ => P::O,
            })
        }
        obj(b, top, 0, &off, &int, rsz, n)
    }
    fn get<'a>(p: &'a P, k: &str) -> Option<&'a P> {
        if let P::D(d) = p { d.iter().find(|(x, _)| x == k).map(|(_, v)| v) } else { None }
    }
    fn s(p: Option<&P>) -> String {
        match p {
            Some(P::S(s)) => s.clone(),
            _ => String::new(),
        }
    }

    pub fn read() -> Notices {
        let Some(path) = db_path() else { return Notices { problem: Some("macOS keeps no list of notifications here.".into()), ..Default::default() } };
        if std::fs::File::open(&path).is_err() {
            return Notices {
                problem: Some("macOS shows your notifications to Cat Key once it has Full Disk Access.".into()),
                fix: Some("x-apple.systempreferences:com.apple.preference.security?Privacy_AllFiles".into()),
                ..Default::default()
            };
        }
        let c = format!("{path}\0");
        unsafe {
            let mut db: *mut c_void = std::ptr::null_mut();
            if sqlite3_open_v2(c.as_ptr() as *const c_char, &mut db, 1, std::ptr::null()) != 0 || db.is_null() {
                if !db.is_null() {
                    sqlite3_close(db);
                }
                return Notices { problem: Some("macOS's list of notifications couldn't be read just now.".into()), ..Default::default() };
            }
            sqlite3_busy_timeout(db, 400);
            let sql = "SELECT r.rec_id, a.identifier, r.delivered_date, r.data FROM record r JOIN app a ON r.app_id = a.app_id ORDER BY r.delivered_date DESC LIMIT 60\0";
            let mut st: *mut c_void = std::ptr::null_mut();
            let mut items = Vec::new();
            if sqlite3_prepare_v2(db, sql.as_ptr() as *const c_char, -1, &mut st, std::ptr::null_mut()) == 0 && !st.is_null() {
                while sqlite3_step(st) == 100 {
                    let id = sqlite3_column_int64(st, 0);
                    let p = sqlite3_column_text(st, 1);
                    let bundle = if p.is_null() { String::new() } else { CStr::from_ptr(p as *const c_char).to_string_lossy().to_string() };
                    // Seconds since 2001.
                    let at = ((sqlite3_column_double(st, 2) + 978_307_200.0) * 1000.0) as i64;
                    let b = sqlite3_column_blob(st, 3);
                    let n = sqlite3_column_bytes(st, 3).max(0) as usize;
                    let Some(pl) = (if b.is_null() { None } else { bplist(std::slice::from_raw_parts(b, n)) }) else { continue };
                    let req = get(&pl, "req");
                    let title = s(req.and_then(|r| get(r, "titl")));
                    let sub = s(req.and_then(|r| get(r, "subt")));
                    let body = s(req.and_then(|r| get(r, "body")));
                    if title.is_empty() && body.is_empty() {
                        continue;
                    }
                    let body = if sub.is_empty() { body } else if body.is_empty() { sub } else { format!("{sub} · {body}") };
                    let app = app_name(&bundle);
                    items.push(Notice { id: id.to_string(), app, open: bundle, title, body, at });
                }
                sqlite3_finalize(st);
            }
            sqlite3_close(db);
            Notices { items, problem: None, fix: None }
        }
    }

    /// An app's name from its bundle ID: from where it's installed (looked up once each).
    fn app_name(bundle: &str) -> String {
        static N: Mutex<Option<std::collections::HashMap<String, String>>> = Mutex::new(None);
        if let Some(n) = N.lock().unwrap().as_ref().and_then(|m| m.get(bundle).cloned()) {
            return n;
        }
        let found = std::process::Command::new("/usr/bin/mdfind")
            .arg(format!("kMDItemCFBundleIdentifier == '{}'", bundle.replace('\'', "")))
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .and_then(|t| t.lines().find(|l| l.ends_with(".app")).map(|l| l.to_string()))
            .and_then(|p| std::path::Path::new(&p).file_stem().map(|s| s.to_string_lossy().to_string()));
        let name = found.unwrap_or_else(|| {
            let t = bundle.rsplit('.').next().unwrap_or(bundle);
            let mut c = t.chars();
            c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
        });
        N.lock().unwrap().get_or_insert_with(Default::default).insert(bundle.to_string(), name.clone());
        name
    }

    pub fn open_app(open: &str) -> Result<(), String> {
        let o = std::process::Command::new("/usr/bin/open").args(["-b", open]).output().map_err(|e| e.to_string())?;
        if o.status.success() { Ok(()) } else { Err("macOS couldn't open it.".into()) }
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
mod imp {
    use super::*;
    pub fn read() -> Notices {
        Notices::default()
    }
    pub fn open_app(_open: &str) -> Result<(), String> {
        Err("Not here.".into())
    }
}

/// Keep an eye on them while the island is on: a new one goes to the island as it comes.
pub fn start(app: &AppHandle) {
    *APP.lock().unwrap() = Some(app.clone());
    if WATCHING.swap(true, Ordering::SeqCst) {
        return;
    }
    spawn!(|| {
        let mut newest: i64 = i64::MIN;
        loop {
            let on = crate::island::settings().on && crate::island::settings().notices;
            if on {
                let now = imp::read();
                let top = now.items.iter().map(|n| n.at).max().unwrap_or(newest);
                if newest == i64::MIN {
                    newest = top;
                } else if top > newest {
                    // At most a few at once (a burst after waking up says less, better).
                    let fresh: Vec<Notice> = now.items.iter().filter(|n| n.at > newest).take(3).cloned().collect();
                    newest = top;
                    if let Some(app) = APP.lock().unwrap().clone() {
                        let _ = app.emit_to("island", "ck://island-notice", &fresh);
                    }
                }
                *LAST.lock().unwrap() = Some(now);
            }
            std::thread::sleep(Duration::from_millis(if on { 2500 } else { 6000 }));
        }
    });
}

#[tauri::command]
pub async fn notices_list() -> Notices {
    tauri::async_runtime::spawn_blocking(|| {
        let n = imp::read();
        *LAST.lock().unwrap() = Some(n.clone());
        n
    })
    .await
    .unwrap_or_default()
}

/// Open the app a notification came from.
#[tauri::command]
pub fn notices_open(open: String) -> Result<(), String> {
    imp::open_app(&open)
}

/// The system's own list (Windows: the notification centre; a Mac: its settings).
#[tauri::command]
pub fn notices_system(fix: Option<String>) {
    #[cfg(windows)]
    {
        let _ = fix;
        crate::taskbar::chord(&[0x5B, 0x4E]);
    }
    #[cfg(not(windows))]
    {
        let _ = crate::win::open_url(fix.as_deref().unwrap_or("x-apple.systempreferences:com.apple.Notifications-Settings.extension"));
    }
}
