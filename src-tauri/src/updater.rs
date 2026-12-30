//! Updates: Cat Key looks for a newer release on GitHub (when it opens, every few hours,
//! and when asked), downloads it and hands it to its own installer, which shows what it
//! is doing and opens Cat Key again. No hidden scripts and no command windows.
//!
//! Windows and Mac update on their own: a fix for one doesn't make the other download
//! anything. Each has a little note on the "updates" release on GitHub (windows.json,
//! mac.json) saying its newest version and the release that has it; a release that ships
//! only one of them moves only that one's note. No API key and no account. (Before 2.13
//! there was one shared version: the "latest release" page, still the fallback.)
//! Downloads use the system's own `curl` (built into Windows 10+ and macOS).

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

const REPO: &str = "itsObsessionist/CatKey";
static BUSY: AtomicBool = AtomicBool::new(false);
/// Set when Cat Key's window is opened again: look soon, if it's been a while.
static NUDGE: AtomicBool = AtomicBool::new(false);

/// Cat Key's window was opened again (from the tray, the Start menu or a second launch):
/// the background loop looks for a new version if it hasn't in the last half hour.
pub fn nudge() {
    NUDGE.store(true, Ordering::SeqCst);
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub current: String,
    pub latest: String,
    pub newer: bool,
}

fn curl() -> Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let mut c = Command::new("curl.exe");
        c.creation_flags(0x0800_0000); // no console window
        c
    }
    #[cfg(not(windows))]
    {
        Command::new("/usr/bin/curl")
    }
}

/// "1.10.3" → (1, 10, 3). Anything after a '-' is ignored.
fn parse(v: &str) -> (u32, u32, u32) {
    let v = v.trim().trim_start_matches('v');
    let v = v.split('-').next().unwrap_or(v);
    let mut it = v.split('.').map(|p| p.parse::<u32>().unwrap_or(0));
    (it.next().unwrap_or(0), it.next().unwrap_or(0), it.next().unwrap_or(0))
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    parse(latest) > parse(current)
}

/// The tag of the newest release, from the redirect of github.com/…/releases/latest.
fn latest_tag() -> Result<String, String> {
    let url = format!("https://github.com/{REPO}/releases/latest");
    let out = curl()
        .args(["-sS", "-I", "-m", "20", "-o", if cfg!(windows) { "NUL" } else { "/dev/null" }, "-w", "%{redirect_url}", &url])
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("couldn't run curl: {e}"))?;
    let loc = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let tag = loc.rsplit('/').next().unwrap_or("").to_string();
    if !loc.contains("/releases/tag/") || tag.is_empty() {
        return Err(if out.status.success() { "GitHub didn't say which version is newest.".into() } else { "Couldn't reach GitHub.".into() });
    }
    Ok(tag)
}

/// This computer's update note: "windows", "mac" or "linux". Each system updates on its own.
const CHANNEL: &str = if cfg!(target_os = "macos") { "mac" } else if cfg!(target_os = "linux") { "linux" } else { "windows" };

/// The release the newest version for this computer is in (its tag), once looked up.
static TAG: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

#[derive(serde::Deserialize)]
struct Note {
    version: String,
    tag: String,
}

/// The newest version for this computer, from its note on the "updates" release. The first
/// look of each day reads the day's copy of the note ("windows-daily.json"), so its download
/// count says how many copies of Cat Key were running each day. Nothing else is sent: no ID,
/// no name, nothing about you (GitHub only counts the download).
fn channel_note(dir: Option<PathBuf>) -> Result<Note, String> {
    let today = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() / 86_400).unwrap_or(0);
    let seen = dir.as_ref().map(|d| d.join("seen-day"));
    let first_today = seen.as_ref().map(|f| std::fs::read_to_string(f).ok().and_then(|t| t.trim().parse::<u64>().ok()) != Some(today)).unwrap_or(false);
    if first_today {
        if let Ok(n) = channel_note_from(&format!("{CHANNEL}-daily")) {
            if let Some(f) = &seen {
                let _ = std::fs::write(f, today.to_string());
            }
            return Ok(n);
        }
    }
    channel_note_from(CHANNEL)
}

fn channel_note_from(name: &str) -> Result<Note, String> {
    // Never a stored copy: a cache along the way (or the download servers') could still hold
    // the note from before a release, and then a check finds nothing new until it's gone.
    let fetch = || {
        let fresh = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
        let url = format!("https://github.com/{REPO}/releases/download/updates/{name}.json?fresh={fresh}");
        curl()
            .args(["-sS", "-L", "--fail", "-m", "20", "-H", "Cache-Control: no-cache", "-H", "Pragma: no-cache", &url])
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("couldn't run curl: {e}"))
    };
    // Once more after a moment when the network stumbled.
    let mut out = fetch()?;
    if !out.status.success() {
        std::thread::sleep(std::time::Duration::from_millis(900));
        out = fetch()?;
    }
    if !out.status.success() {
        crate::log(&format!("update: the {name} note didn't come ({})", String::from_utf8_lossy(&out.stderr).trim()));
        return Err("No update note yet.".into());
    }
    let n: Note = serde_json::from_slice(&out.stdout).map_err(|_| "The update note didn't make sense.".to_string())?;
    if n.version.trim().is_empty() || n.tag.trim().is_empty() || n.tag.contains('/') {
        return Err("The update note was empty.".into());
    }
    Ok(n)
}

pub fn check(app: &AppHandle) -> Result<UpdateInfo, String> {
    let current = app.package_info().version.to_string();
    let dir = app.try_state::<crate::app::AppState>().map(|s| s.dir.clone());
    let latest = match channel_note(dir) {
        Ok(n) => {
            *TAG.lock().unwrap_or_else(|e| e.into_inner()) = Some(n.tag.clone());
            n.version.trim_start_matches('v').to_string()
        }
        Err(_) => {
            let tag = latest_tag()?;
            *TAG.lock().unwrap_or_else(|e| e.into_inner()) = Some(tag.clone());
            tag.trim_start_matches('v').to_string()
        }
    };
    let newer = is_newer(&latest, &current);
    Ok(UpdateInfo { current, latest, newer })
}

/// An update's own copy of a file ("CatKey-update-x64.exe"), so the release's download counts
/// tell updates (people using Cat Key) apart from fresh downloads. A release from before
/// those copies existed has only the usual file: that one, then.
#[cfg_attr(not(windows), allow(dead_code))]
fn download_update(own: &str, usual: &str, to: &Path) -> Result<(), String> {
    match download_n(own, to, 2) {
        Ok(()) => Ok(()),
        Err(_) => download(usual, to),
    }
}

fn download(name: &str, to: &Path) -> Result<(), String> {
    download_n(name, to, 4)
}

fn download_n(name: &str, to: &Path, tries: u32) -> Result<(), String> {
    let tag = TAG.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let url = match tag {
        Some(t) => format!("https://github.com/{REPO}/releases/download/{t}/{name}"),
        None => format!("https://github.com/{REPO}/releases/latest/download/{name}"),
    };
    // A few tries: right after a release, or on a shaky connection, the first can fail.
    let mut last = String::new();
    for attempt in 1..=tries {
        let out = curl()
            .args(["-sS", "-L", "--fail", "--retry", "2", "--retry-delay", "2", "-m", "600", "-o"])
            .arg(to)
            .arg(&url)
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("couldn't run curl: {e}"))?;
        let size = std::fs::metadata(to).map(|m| m.len()).unwrap_or(0);
        if out.status.success() && size >= 500_000 {
            return Ok(());
        }
        last = String::from_utf8_lossy(&out.stderr).trim().to_string();
        crate::log(&format!("update: {name}, try {attempt}: didn't finish ({} bytes; {last})", size));
        std::thread::sleep(std::time::Duration::from_secs(3 * attempt as u64));
    }
    Err(if last.is_empty() { "The download didn't finish.".into() } else { format!("The download didn't finish ({last}).") })
}

/// How the update is getting on, for the window: "download", "unpack", "restart".
fn progress(app: &AppHandle, phase: &str) {
    let _ = app.emit("ck://update-progress", phase);
}

fn work_dir() -> PathBuf {
    let d = std::env::temp_dir().join("CatKeyUpdate");
    let _ = std::fs::create_dir_all(&d);
    d
}

/// Download the newest version and hand over to it: Cat Key closes, the new one is put
/// in place, and it opens again by itself.
pub fn install(app: &AppHandle) -> Result<(), String> {
    // Already on its way (a second click, or the one that starts by itself): that's fine,
    // the window keeps showing how it's getting on.
    if BUSY.swap(true, Ordering::SeqCst) {
        crate::log("update: already on its way");
        return Ok(());
    }
    // The download comes from the release this computer's note names.
    if TAG.lock().unwrap_or_else(|e| e.into_inner()).is_none() {
        let _ = check(app);
    }
    let r = install_inner(app);
    if let Err(e) = &r {
        crate::log(&format!("update: {e}"));
        progress(app, "failed");
        BUSY.store(false, Ordering::SeqCst);
    }
    r
}

#[cfg(windows)]
fn install_inner(app: &AppHandle) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let dir = exe.parent().ok_or("no folder")?.to_path_buf();
    let installed = dir.join("uninstall.exe").exists();
    let work = work_dir();
    if installed {
        // Cat Key's own installer does the whole job, in the open: it shows its progress
        // window (/P), closes this copy, replaces it and opens Cat Key again (/R).
        // A name of its own each time: a file an earlier try left (still held by something)
        // is never in the way.
        let setup = work.join(format!("CatKey-Setup-x64-{}.exe", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0)));
        progress(app, "download");
        download_update("CatKey-update-x64.exe", "CatKey-Setup-x64.exe", &setup)?;
        progress(app, "restart");
        crate::log("update: starting the installer");
        start_when_free(&setup, &["/P", "/R", "/UPDATE"]).map_err(|e| format!("couldn't start the installer: {e}"))?;
    } else {
        // The portable copy: a running .exe can be renamed, so swap the file and start the
        // new one, which waits for this copy to close and then clears the old file away.
        let fresh = work.join("CatKey-portable-x64.exe");
        progress(app, "download");
        download_update("CatKey-update-portable-x64.exe", "CatKey-portable-x64.exe", &fresh)?;
        progress(app, "restart");
        let old = old_copy(&exe);
        let _ = std::fs::remove_file(&old);
        std::fs::rename(&exe, &old).map_err(|e| format!("couldn't make room for the new version: {e}"))?;
        let mut copied = std::fs::copy(&fresh, &exe).map(|_| ());
        for _ in 0..60 {
            match &copied {
                Err(e) if matches!(e.raw_os_error(), Some(32) | Some(5)) => {
                    std::thread::sleep(Duration::from_millis(500));
                    copied = std::fs::copy(&fresh, &exe).map(|_| ());
                }
                _ => break,
            }
        }
        if let Err(e) = copied {
            let _ = std::fs::rename(&old, &exe);
            return Err(format!("couldn't put the new version in place: {e}"));
        }
        crate::log("update: handing over to the new version");
        let pid = std::process::id().to_string();
        start_when_free(&exe, &["--wait-pid", &pid]).map_err(|e| format!("couldn't start the new version: {e}"))?;
    }
    let app = app.clone();
    spawn!(move || {
        std::thread::sleep(Duration::from_millis(400));
        app.exit(0);
    });
    Ok(())
}

/// Start a program that was just downloaded. Right after it's written, Windows' virus check
/// (Defender) reads it and holds it for a moment, and starting it then fails with "used by
/// another process" (every time, so the update never went on): wait and try again, for up to
/// half a minute.
#[cfg(windows)]
fn start_when_free(exe: &Path, args: &[&str]) -> std::io::Result<()> {
    let mut waited = 0u64;
    loop {
        match Command::new(exe).args(args).stdin(Stdio::null()).spawn() {
            Ok(_) => {
                if waited > 0 {
                    crate::log(&format!("update: the installer started after {:.1} s (Windows was checking it)", waited as f64 / 1000.0));
                }
                return Ok(());
            }
            // 32: in use; 5: access denied (also while it's being checked).
            Err(e) if matches!(e.raw_os_error(), Some(32) | Some(5)) && waited < 30_000 => {
                std::thread::sleep(Duration::from_millis(500));
                waited += 500;
            }
            Err(e) => return Err(e),
        }
    }
}

/// Where the portable copy's previous version waits to be cleared away.
#[cfg(windows)]
fn old_copy(exe: &Path) -> PathBuf {
    exe.with_extension("old.exe")
}

/// On start: clear away what an update left behind (the previous portable copy, the
/// downloaded files). Nothing here ever runs again.
pub fn tidy() {
    #[cfg(windows)]
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::fs::remove_file(old_copy(&exe));
    }
    let _ = std::fs::remove_dir_all(std::env::temp_dir().join("CatKeyUpdate"));
}

#[cfg(target_os = "macos")]
fn install_inner(app: &AppHandle) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    // …/Cat Key.app/Contents/MacOS/CatKey → …/Cat Key.app
    let bundle = exe.ancestors().nth(3).ok_or("not inside an app")?.to_path_buf();
    if bundle.extension().and_then(|e| e.to_str()) != Some("app") {
        return Err("Cat Key isn't running from an app bundle.".into());
    }
    let work = work_dir();
    let zip = work.join("CatKey-mac.zip");
    progress(app, "download");
    download("CatKey-mac.zip", &zip)?;
    progress(app, "unpack");
    let unpacked = work.join("new");
    let _ = std::fs::remove_dir_all(&unpacked);
    let st = Command::new("/usr/bin/ditto").args(["-x", "-k"]).arg(&zip).arg(&unpacked).status().map_err(|e| e.to_string())?;
    if !st.success() {
        return Err("Couldn't unpack the new version.".into());
    }
    let new_app = std::fs::read_dir(&unpacked)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .find(|p| p.extension().and_then(|e| e.to_str()) == Some("app"))
        .ok_or("The download had no app in it.")?;
    let pid = std::process::id();
    let q = |p: &Path| format!("'{}'", p.display().to_string().replace('\'', "'\\''"));
    // It says how it went in a little file, so the Cat Key that opens next can tell you.
    let result = result_file();
    let _ = std::fs::remove_file(&result);
    let script = format!(
        "while kill -0 {pid} 2>/dev/null; do sleep 0.3; done\n\
         rm -rf {old}.previous\n\
         if mv {old} {old}.previous && mv {new} {old}; then rm -rf {old}.previous; echo ok > {res}; else [ -e {old} ] || mv {old}.previous {old}; echo failed > {res}; fi\n\
         open {old}\n",
        old = q(&bundle),
        new = q(&new_app),
        res = q(&result)
    );
    progress(app, "restart");
    crate::log("update: handing over to the new version");
    Command::new("/bin/sh")
        .arg("-c")
        .arg(script)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    let app = app.clone();
    spawn!(move || {
        std::thread::sleep(Duration::from_millis(400));
        app.exit(0);
    });
    Ok(())
}

/// Where a Mac update writes how it went (outside the folder that's tidied away).
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn result_file() -> PathBuf {
    std::env::temp_dir().join("CatKeyUpdate-result")
}

/// The last update on a Mac couldn't put the new version in place: say so once.
fn report_last_update(app: &AppHandle) {
    let f = result_file();
    let Ok(r) = std::fs::read_to_string(&f) else { return };
    let _ = std::fs::remove_file(&f);
    if r.trim() == "failed" {
        crate::log("update: the last update couldn't replace the app");
        crate::island::notice("warn", "The update couldn't replace Cat Key. Allow App Management for Cat Key in System Settings, then update again.");
        let _ = app.emit("ck://update-progress", "blocked");
    } else {
        crate::log("update: the last update went in");
    }
}

/// Linux: the new AppImage in place of this one, then started (an AppImage is one file). Installed from
/// the .deb, the new .deb goes to Downloads and opens in the system's own installer.
#[cfg(target_os = "linux")]
fn install_inner(app: &AppHandle) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    progress(app, "downloading");
    if let Some(image) = std::env::var_os("APPIMAGE").map(PathBuf::from).filter(|p| p.is_file()) {
        let next = image.with_extension("new");
        download_update("CatKey-update-linux-x86_64.AppImage", "CatKey-linux-x86_64.AppImage", &next)?;
        let _ = std::fs::set_permissions(&next, std::fs::Permissions::from_mode(0o755));
        progress(app, "installing");
        std::fs::rename(&next, &image).map_err(|e| format!("couldn't put the new version in place: {e}"))?;
        crate::log(&format!("update: the new AppImage is in place ({})", image.display()));
        Command::new(&image).args(["--wait-pid", &std::process::id().to_string()]).stdin(Stdio::null()).spawn().map_err(|e| e.to_string())?;
        app.exit(0);
        return Ok(());
    }
    // Installed from the .deb: the new .deb through the system's own installer, which asks for the
    // password first (as installing anything does), then this version makes way for the new one.
    let dir = std::env::temp_dir().join("CatKeyUpdate");
    let _ = std::fs::create_dir_all(&dir);
    let deb = dir.join("CatKey-linux-amd64.deb");
    download_update("CatKey-update-linux-amd64.deb", "CatKey-linux-amd64.deb", &deb)?;
    progress(app, "installing");
    let installed = Command::new("pkexec")
        .args(["apt-get", "install", "-y", "--allow-downgrades"])
        .arg(&deb)
        .stdin(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !installed {
        // No password given (or no apt): the .deb opens in the system's software installer instead.
        let keep = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default().join("Downloads").join("CatKey-linux-amd64.deb");
        let _ = std::fs::create_dir_all(keep.parent().unwrap_or(&dir));
        let _ = std::fs::copy(&deb, &keep);
        crate::log("update: the new .deb is in Downloads; it opens in your software installer");
        crate::win::open_path(&keep.to_string_lossy())?;
        BUSY.store(false, Ordering::SeqCst);
        return Ok(());
    }
    crate::log("update: the new version is installed; starting it");
    // The program file was replaced: /proc names it "… (deleted)" now.
    let exe = std::fs::read_link("/proc/self/exe").map(|p| PathBuf::from(p.to_string_lossy().trim_end_matches(" (deleted)").to_string())).unwrap_or_default();
    if exe.is_file() {
        let _ = Command::new(&exe).args(["--wait-pid", &std::process::id().to_string()]).stdin(Stdio::null()).spawn();
    }
    app.exit(0);
    Ok(())
}

/// Linux: seconds since the last key press or pointer move (X11's own count; 0 where it isn't known,
/// so an update waits for a click).
#[cfg(target_os = "linux")]
fn idle_secs() -> u64 {
    use x11rb::connection::Connection;
    use x11rb::protocol::screensaver::ConnectionExt;
    let Ok((c, n)) = x11rb::connect(None) else { return 0 };
    let Some(root) = c.setup().roots.get(n).map(|r| r.root) else { return 0 };
    c.screensaver_query_info(root).ok().and_then(|r| r.reply().ok()).map(|r| r.ms_since_user_input as u64 / 1000).unwrap_or(0)
}

/// Seconds since the last key press or mouse move anywhere.
#[cfg(windows)]
fn idle_secs() -> u64 {
    use windows_sys::Win32::System::SystemInformation::GetTickCount;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
    let mut li = LASTINPUTINFO { cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    if unsafe { GetLastInputInfo(&mut li) } == 0 {
        return 0;
    }
    (unsafe { GetTickCount() }.wrapping_sub(li.dwTime) / 1000) as u64
}

#[cfg(target_os = "macos")]
fn idle_secs() -> u64 {
    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGEventSourceSecondsSinceLastEventType(state: i32, event_type: u32) -> f64;
    }
    // Combined session state, any input event.
    unsafe { CGEventSourceSecondsSinceLastEventType(0, u32::MAX) as u64 }
}

/// Once a day: look for a new version. With "Update by itself" on, it installs while
/// nobody is using the computer (no key or mouse for 3 minutes); otherwise the window
/// just says a new version is ready.
pub fn start_background(app: AppHandle) {
    spawn!(move || {
        std::thread::sleep(Duration::from_secs(8));
        report_last_update(&app);
        std::thread::sleep(Duration::from_secs(37));
        tidy();
        loop {
            let auto = app
                .try_state::<crate::app::AppState>()
                .and_then(|s| s.config.lock().ok().map(|c| c.settings.auto_update))
                .unwrap_or(true);
            match check(&app) {
                Ok(info) if info.newer => {
                    crate::log(&format!("update: {} is out (this is {})", info.latest, info.current));
                    let _ = app.emit("ck://update", &info);
                    crate::island::notice("paw", &format!("Cat Key {} is out{}", info.latest, if auto { ": it installs while you're away" } else { "" }));
                    if auto {
                        // Wait (up to a day) for a quiet moment.
                        for _ in 0..(24 * 60) {
                            if idle_secs() >= 180 {
                                match install(&app) {
                                    Ok(()) => return,
                                    Err(e) => {
                                        crate::log(&format!("update: {e}"));
                                        break;
                                    }
                                }
                            }
                            std::thread::sleep(Duration::from_secs(60));
                        }
                    }
                }
                Ok(_) => {}
                Err(e) => crate::log(&format!("update check: {e}")),
            }
            // Look again in three hours, so a new version arrives the same day. The clock on
            // the wall decides (not the time this thread slept), so a computer that wakes up
            // from sleep looks right away, and so does opening Cat Key's window again.
            let last = std::time::SystemTime::now();
            NUDGE.store(false, Ordering::SeqCst);
            loop {
                std::thread::sleep(Duration::from_secs(60));
                let since = last.elapsed().unwrap_or_default();
                if since >= Duration::from_secs(3 * 60 * 60) || (NUDGE.swap(false, Ordering::SeqCst) && since >= Duration::from_secs(30 * 60)) {
                    break;
                }
            }
        }
    });
}

#[tauri::command]
pub async fn update_check(app: AppHandle) -> Result<UpdateInfo, String> {
    tauri::async_runtime::spawn_blocking(move || check(&app)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn update_install(app: AppHandle) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || install(&app)).await.map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn update_notes_read() {
        let n: Note = serde_json::from_str(r#"{"version":"2.13.1","tag":"v2.13.1","notes":"Mac fixes"}"#).unwrap();
        assert_eq!((n.version.as_str(), n.tag.as_str()), ("2.13.1", "v2.13.1"));
    }

    #[test]
    fn versions_compare() {
        assert!(is_newer("1.11.0", "1.10.3"));
        assert!(is_newer("v2.0.0", "1.99.99"));
        assert!(!is_newer("1.10.3", "1.10.3"));
        assert!(!is_newer("1.9.9", "1.10.0"));
    }
}
