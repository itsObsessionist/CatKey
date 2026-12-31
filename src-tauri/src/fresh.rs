//! The release check of a new install ("--fresh-check"), run on a clean machine by the build: Cat Key
//! starting for the first time, with the settings a new install gets and nothing set up, must have
//! every part up and working (P-150): Cat Spot opening as its key opens it, the island, the Cat
//! Taskbar or Dock, the widgets, the live wallpaper that follows the cat, the typing sounds off. On
//! Windows it also reads a line of text off the screen as Copy text does (P-149), a wide one included.
//! Each result is a line in the log, which the build looks for, and pictures go with the run.
use tauri::{AppHandle, Manager};

pub fn check(app: &AppHandle) {
    std::thread::sleep(std::time::Duration::from_secs(10));
    let state = app.state::<crate::app::AppState>();
    let cfg = match state.config.lock() {
        Ok(c) => c.clone(),
        Err(_) => return,
    };
    let s = &cfg.settings;
    let say = |what: &str| crate::log(&format!("fresh: {what}"));
    say(&format!("first run {}", state.first_run));
    say(&format!("typing sounds off {}", !s.key_sounds.on));
    say(&format!("wallpaper follows the cat {}", s.wallpaper.on && s.wallpaper.source == "art:cat"));
    say(&format!("cat spot has its key {}", s.switcher.summon == "auto"));
    let shown = |label: &str| app.get_webview_window(label).and_then(|w| w.is_visible().ok()).unwrap_or(false);
    // Linux has the island now; the Cat Taskbar, the widgets and the wallpaper come later.
    let parts: &[(&str, &str)] = if cfg!(target_os = "linux") {
        &[("island", "island")]
    } else {
        &[("island", "island"), ("appdock", "cat taskbar"), ("widgets", "widgets"), ("wallpaper", "wallpaper")]
    };
    // Each part gets until 45 s after the start to come up: a slow machine's first start (its
    // first look at the apps, the wallpaper's first picture) can take a while.
    let until = std::time::Instant::now() + std::time::Duration::from_secs(35);
    while std::time::Instant::now() < until && !parts.iter().all(|(label, _)| shown(label)) {
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
    for (label, name) in parts {
        say(&format!("{name} shown {}", shown(label)));
    }
    // Cat Spot, the way its key brings it up.
    crate::switcher::show_near();
    let mut up = false;
    for _ in 0..20 {
        std::thread::sleep(std::time::Duration::from_millis(250));
        up = shown("switch");
        if up {
            break;
        }
    }
    say(&format!("cat spot shown {up}"));
    std::thread::sleep(std::time::Duration::from_millis(900));
    crate::catgpt::ci_picture("fresh-cat-spot");
    crate::switcher::ci_close();
    #[cfg(any(windows, target_os = "linux"))]
    read_check(app);
    std::thread::sleep(std::time::Duration::from_millis(800));
    crate::catgpt::ci_picture("fresh-desktop");
    say("done");
}

/// Copy text on a page of known words: one wide line (which 2.25.12 refused as too big), and the
/// whole card.
#[cfg(any(windows, target_os = "linux"))]
fn read_check(app: &AppHandle) {
    use tauri::{WebviewUrl, WebviewWindowBuilder};
    let w = match WebviewWindowBuilder::new(app, "ocr-check", WebviewUrl::App("ocr-check.html".into()))
        .additional_browser_args(crate::WEB_ARGS)
        .title("Copy text check")
        .inner_size(1000.0, 260.0)
        .position(80.0, 80.0)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .focused(false)
        .build()
    {
        Ok(w) => w,
        Err(e) => {
            crate::log(&format!("fresh: copy text check window: {e}"));
            return;
        }
    };
    std::thread::sleep(std::time::Duration::from_millis(2500));
    let (Ok(at), Ok(size)) = (w.inner_position(), w.inner_size()) else { return };
    let k = w.scale_factor().unwrap_or(1.0);
    // The first line: 1000 points wide and 70 high.
    #[cfg(windows)]
    let (line, all) = (
        crate::ocr::read_area(at.x, at.y + (20.0 * k) as i32, size.width as i32, (70.0 * k) as i32),
        crate::ocr::read_area(at.x, at.y, size.width as i32, size.height as i32),
    );
    #[cfg(target_os = "linux")]
    let (line, all) = if crate::cg::reader_present() {
        (
            crate::cg::read_area((at.x, at.y + (20.0 * k) as i32, size.width as i32, (70.0 * k) as i32)),
            crate::cg::read_area((at.x, at.y, size.width as i32, size.height as i32)),
        )
    } else {
        (Err("no text reading".to_string()), Err(String::new()))
    };
    let _ = w.destroy();
    let low = |r: &Result<String, String>| r.as_ref().map(|t| t.to_lowercase()).unwrap_or_default();
    match (&line, &all) {
        (Err(e), _) if e.contains("no text reading") => crate::log("fresh: copy text: this machine has no text reader for its language"),
        _ => {
            crate::log(&format!("fresh: copy text reads a wide line {}", low(&line).contains("reads this line")));
            crate::log(&format!("fresh: copy text reads the card {}", low(&all).contains("reads this line") && low(&all).contains("2513")));
            crate::log(&format!("fresh: copy text read {:?} and {:?}", line, all));
        }
    }
}
