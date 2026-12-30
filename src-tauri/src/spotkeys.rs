//! Your own keys in Cat Spot, on this computer: which key each row has (an open window, a pinned app
//! or a search result), setting and taking keys off one at a time, and keeping the keys' paths good
//! through the apps' updates. The rules are in catkey_core::spotkeys; here is what needs Windows (an
//! open window's app id, the Start menu's app ids, a shortcut's target) or a Mac (an app's bundle).
//!
//! 2.25.13: up to 2.25.12 a key was found by its program's exact path, so a Store app's key (Claude,
//! WhatsApp, Dia) stopped working after the app updated itself into a new version folder, and a key
//! set on an open app didn't show on its pin. Here a key finds its app the way the Cat Taskbar finds a
//! pin's windows, and at start the keys (and pins) that point into a Store app's version folder move
//! to the app's id, which never changes.
use crate::switcher::SwitchItem;
use catkey_core::config::SpotKey;
use catkey_core::spotkeys::{self as rules, Keys};
use tauri::{AppHandle, Manager};

/// Is the key `o` the same app as this row (its path, its name, and for an open window on Windows its
/// app id)?
pub fn row_is(o: &SpotKey, path: &str, app: &str, aumid: &str) -> bool {
    if rules::same_app(&o.path, path) {
        return true;
    }
    #[cfg(windows)]
    {
        if !rules::is_program(&o.path) || (path.is_empty() && aumid.is_empty()) {
            return false;
        }
        if !path.is_empty() && !rules::is_program(path) {
            return false;
        }
        // As the Cat Taskbar matches a pin and a window: the app id, the Store app's family, the
        // program's name (not a generic one such as Update.exe), a shortcut's target.
        if crate::win::pin_matches(&o.path, &o.name, path, app, aumid) {
            return true;
        }
        if !path.is_empty() && crate::win::pin_matches(path, app, &o.path, &o.name, "") {
            return true;
        }
    }
    #[cfg(target_os = "macos")]
    {
        if !path.is_empty() && crate::appdock::fresh_pin_path(&o.path).eq_ignore_ascii_case(&crate::appdock::fresh_pin_path(path)) {
            return true;
        }
    }
    let _ = (app, aumid);
    false
}

fn same(a: &SpotKey, b: &SpotKey) -> bool {
    row_is(a, &b.path, &b.name, "")
}

/// The Start menu's apps (name, app id), for a Store app's id. Only Windows has them.
fn start_apps() -> Vec<(String, String)> {
    #[cfg(windows)]
    {
        crate::win::start_apps()
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

/// A path for a key or a pin that lasts through the app's updates: a Store app's program becomes the
/// app's id (shell:AppsFolder\…); an app that updates into new folders points at its newest one; a
/// Mac app is its bundle.
pub fn lasting(path: &str, name: &str, apps: &[(String, String)]) -> String {
    if let Some(id) = rules::store_app_id(path, name, apps) {
        return format!("shell:AppsFolder\\{id}");
    }
    crate::appdock::fresh_pin_path(path)
}
/// The same, fetching the Start menu's apps only when the path is a Store app's program.
pub fn lasting_path(path: &str, name: &str) -> String {
    let apps = if rules::store_family(path).is_some() && !path.to_lowercase().starts_with("shell:") { start_apps() } else { Vec::new() };
    lasting(path, name, &apps)
}

fn keys_now(app: &AppHandle) -> Keys {
    app.state::<crate::app::AppState>().config.lock().map(|c| c.settings.cat_spot.keys.clone()).unwrap_or_default()
}

/// Each row's key of your own, and the name it's kept under, so Cat Spot shows it on the app
/// whichever way the app is listed and whichever version it is.
pub fn annotate(app: &AppHandle, mut items: Vec<SwitchItem>) -> Vec<SwitchItem> {
    let keys = keys_now(app);
    if keys.is_empty() {
        return items;
    }
    for it in items.iter_mut() {
        if it.path.is_empty() && it.app.is_empty() {
            continue;
        }
        #[cfg(windows)]
        let aumid = if it.closed { String::new() } else { crate::appdock::window_aumid_cached(&it.id) };
        #[cfg(not(windows))]
        let aumid = String::new();
        if let Some((id, o)) = rules::key_for(&keys, &it.path, |o| row_is(o, &it.path, &it.app, &aumid)) {
            it.own = o.key.clone();
            it.own_id = id.clone();
        }
    }
    items
}

/// Set a key of your own (`entry`), or take one off (none). `id` is where Cat Spot found the app's key,
/// if it had one. Only this key changes, from the settings as they are now: nothing you set elsewhere
/// is written over. Returns your keys as they are then. (Off the main thread, for the same reason as
/// appdock_pin.)
#[tauri::command(async)]
pub fn spot_set_key(app: AppHandle, id: String, entry: Option<SpotKey>) -> Result<Keys, String> {
    let mut entry = entry;
    if let Some(e) = entry.as_mut() {
        let k = e.key.trim().to_uppercase();
        if k.chars().count() != 1 || !k.chars().all(|c| c.is_ascii_alphanumeric()) {
            return Err("A key of its own is one letter or one number.".into());
        }
        e.key = k;
        if e.act.is_none() && rules::is_program(&e.path) {
            e.path = lasting_path(&e.path, &e.name);
        }
    }
    crate::app::update_config(&app, |cfg| {
        let keys = &cfg.settings.cat_spot.keys;
        let next = match &entry {
            Some(e) => rules::set_key(keys, &id, e.clone(), same),
            None => rules::clear_key(keys, &id, same),
        };
        if &next == keys {
            return false;
        }
        crate::log(&match &entry {
            Some(e) => format!("cat spot: {} has the key {} ({} keys of your own)", if e.name.is_empty() { &e.path } else { &e.name }, e.key, next.len()),
            None => format!("cat spot: a key was taken off ({} keys of your own)", next.len()),
        });
        cfg.settings.cat_spot.keys = next;
        true
    });
    crate::switcher::refresh_soon();
    Ok(keys_now(&app))
}

/// Keys kept by Cat Spot's own window before 2.25.11 join the settings, only where they fill a gap.
pub fn import(app: &AppHandle, old: Keys) -> Keys {
    crate::app::update_config(app, |cfg| {
        let next = rules::import_keys(&cfg.settings.cat_spot.keys, &old);
        if next == cfg.settings.cat_spot.keys {
            return false;
        }
        cfg.settings.cat_spot.keys = next;
        true
    });
    keys_now(app)
}

/// At start: keys and pins that point into a Store app's version folder move to the app's id, and
/// keys of apps that update into new folders to the newest one. No key is dropped (see
/// catkey_core::spotkeys::settle_keys); the log says what moved.
pub fn settle(app: &AppHandle) {
    let state = app.state::<crate::app::AppState>();
    let (keys_store, pins_store) = {
        let Ok(c) = state.config.lock() else { return };
        let k = c.settings.cat_spot.keys.values().any(|o| {
            o.act.is_none() && rules::is_program(&o.path) && (store_program(&o.path) || crate::appdock::fresh_pin_path(&o.path) != o.path)
        });
        let p = c.settings.app_dock.pinned.iter().any(|p| store_program(&p.path));
        (k, p)
    };
    if !keys_store && !pins_store {
        return;
    }
    let apps = start_apps();
    let mut said = Vec::new();
    crate::app::update_config(app, |cfg| {
        let (keys, moved) = rules::settle_keys(&cfg.settings.cat_spot.keys, |o| lasting(&o.path, &o.name, &apps));
        let mut changed = !moved.is_empty();
        if changed {
            said.push(format!("keys of your own now follow the app, not its version: {}", moved.join(", ")));
            cfg.settings.cat_spot.keys = keys;
        }
        // Pins too: a pin into a version folder loses its icon and opens nothing after the update.
        let mut pins_moved = Vec::new();
        let mut pins: Vec<catkey_core::config::DockPin> = Vec::new();
        for p in cfg.settings.app_dock.pinned.iter() {
            let mut p = p.clone();
            if store_program(&p.path) {
                let now = lasting(&p.path, &p.name, &apps);
                if now != p.path {
                    pins_moved.push(p.name.clone());
                    p.path = now;
                }
            }
            // The same app pinned twice once both point at its id: the first stays where it is.
            if !pins.iter().any(|q| q.path.eq_ignore_ascii_case(&p.path)) {
                pins.push(p);
            }
        }
        if !pins_moved.is_empty() {
            said.push(format!("pins now open the app itself, whatever its version: {}", pins_moved.join(", ")));
            cfg.settings.app_dock.pinned = pins;
            changed = true;
        }
        changed
    });
    for s in said {
        crate::log(&format!("cat spot: {s}"));
    }
}

/// A program inside a Store app's version folder.
fn store_program(path: &str) -> bool {
    !path.to_lowercase().starts_with("shell:") && rules::store_family(path).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_store_apps_program_lasts_as_its_app_id() {
        let apps = vec![("Claude".to_string(), "Claude_pzs8sxrjxfjjc!Claude".to_string())];
        let old = r"C:\Program Files\WindowsApps\Claude_20.3155.2.0_x64__pzs8sxrjxfjjc\app\claude.exe";
        assert_eq!(lasting(old, "Claude", &apps), r"shell:AppsFolder\Claude_pzs8sxrjxfjjc!Claude");
        assert!(store_program(old));
        assert!(!store_program(r"shell:AppsFolder\Claude_pzs8sxrjxfjjc!Claude"));
        assert!(!store_program(r"C:\Program Files\LocalSend\localsend_app.exe"));
    }
}
