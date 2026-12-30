//! Cat Spot's own keys belong to apps, not to the path an app's program had when the key was set.
//!
//! Up to 2.25.12 a key was kept, and found again, by that path. A Store app runs from a folder named
//! after its version (…\WindowsApps\Claude_20.3155.2.0_x64__pzs8sxrjxfjjc\app\claude.exe), and apps such
//! as Discord update into a new folder each time (…\Discord\app-1.0.9275\Discord.exe). So after the
//! app's next update its key found nothing: the app showed an automatic number instead, and the key
//! opened nothing. And an open app's window and its pin on the Cat Taskbar
//! (shell:AppsFolder\Claude_pzs8sxrjxfjjc!Claude) were two paths, so the key showed on one and a number
//! on the other.
//!
//! Here a key finds its app by what lasts: a Store app by its family (its name and publisher) or its
//! app id, a program that updates into new folders by its path without the version folder. Keys are
//! kept under a path that lasts too (the OS side turns a Store app's program into its app id), and
//! nothing here ever drops a key you set: only you set, change or take one off.
use crate::config::SpotKey;
use std::collections::BTreeMap;

pub type Keys = BTreeMap<String, SpotKey>;

/// A program or an app (and not a folder, a file or one of Cat Spot's tools).
pub fn is_program(path: &str) -> bool {
    let l = path.trim().to_lowercase();
    l.ends_with(".exe") || l.ends_with(".lnk") || l.starts_with("shell:appsfolder\\") || l.ends_with(".app") || l.contains(".app/")
}

fn app_id(path: &str) -> Option<&str> {
    let p = path.trim();
    let prefix = "shell:appsfolder\\";
    (p.len() > prefix.len() && p[..prefix.len()].eq_ignore_ascii_case(prefix)).then(|| &p[prefix.len()..])
}

/// The package folder of a Store app (Name_Version_Architecture_ResourceId_Publisher), as the
/// family Windows knows it by: "Claude_pzs8sxrjxfjjc", the same before and after an update.
fn family_of_folder(folder: &str) -> Option<String> {
    let parts: Vec<&str> = folder.split('_').collect();
    let versioned = parts.len() == 5 && !parts[1].is_empty() && parts[1].chars().all(|c| c.is_ascii_digit() || c == '.');
    (versioned && !parts[0].is_empty() && !parts[4].is_empty()).then(|| format!("{}_{}", parts[0], parts[4]))
}

/// The family of a Store app, from a program in its package (…\WindowsApps\<package>\…) or from its
/// app id (shell:AppsFolder\<family>!<app>).
pub fn store_family(path: &str) -> Option<String> {
    if let Some(id) = app_id(path) {
        return id.split_once('!').map(|(f, _)| f.to_string()).filter(|f| !f.is_empty());
    }
    let p = path.replace('/', "\\");
    let at = p.to_lowercase().find("\\windowsapps\\")?;
    family_of_folder(p[at + 13..].split('\\').next()?)
}

/// Which app of the Start menu (its name, its app id) a Store app's program is: the one of its
/// family, and when the package holds more than one app, the one named like it or whose id is the
/// program's name.
pub fn store_app_id(path: &str, name: &str, apps: &[(String, String)]) -> Option<String> {
    app_id(path).is_none().then_some(())?;
    let family = store_family(path)?.to_lowercase();
    let mine: Vec<&(String, String)> = apps
        .iter()
        .filter(|(_, id)| id.split_once('!').is_some_and(|(f, a)| f.eq_ignore_ascii_case(&family) && !a.is_empty()))
        .collect();
    match mine.len() {
        0 => None,
        1 => Some(mine[0].1.clone()),
        _ => {
            let file = path.replace('/', "\\");
            let stem = file.rsplit('\\').next().unwrap_or("").trim_end_matches(".exe").trim_end_matches(".EXE").to_lowercase();
            mine.iter()
                .find(|(n, _)| !name.trim().is_empty() && n.trim().eq_ignore_ascii_case(name.trim()))
                .or_else(|| mine.iter().find(|(_, id)| id.rsplit('!').next().is_some_and(|a| a.eq_ignore_ascii_case(&stem))))
                .map(|(_, id)| id.clone())
        }
    }
}

/// A path as it stays through updates, in lower case: without a version folder ("app-1.0.9275") and
/// with a Store app's package folder as its family.
pub fn steady(path: &str) -> String {
    let p = path.trim().replace('/', "\\").to_lowercase();
    p.split('\\')
        .filter(|part| !part.strip_prefix("app-").is_some_and(|v| !v.is_empty() && v.chars().all(|c| c.is_ascii_digit() || c == '.')))
        .map(|part| family_of_folder(part).unwrap_or_else(|| part.to_string()))
        .collect::<Vec<_>>()
        .join("\\")
}

/// Are these two paths the same app, whatever version each was taken from? A Store app's program
/// and its app id are the same app when they are of one family; two app ids only when they are the
/// same id (one package can hold several apps).
pub fn same_app(a: &str, b: &str) -> bool {
    let (a, b) = (a.trim(), b.trim());
    if a.is_empty() || b.is_empty() {
        return false;
    }
    if a.eq_ignore_ascii_case(b) {
        return true;
    }
    if !is_program(a) || !is_program(b) {
        return false;
    }
    match (app_id(a), app_id(b)) {
        (Some(x), Some(y)) => x.eq_ignore_ascii_case(y),
        _ => {
            if steady(a) == steady(b) {
                return true;
            }
            matches!((store_family(a), store_family(b)), (Some(x), Some(y)) if x.eq_ignore_ascii_case(&y))
        }
    }
}

/// The key that belongs to a row (an open window, a pin or a search result): the one kept under its
/// path, or else the first that `same` says is the same app.
pub fn key_for<'a>(keys: &'a Keys, path: &str, same: impl Fn(&SpotKey) -> bool) -> Option<(&'a String, &'a SpotKey)> {
    let low = path.trim().to_lowercase();
    if !low.is_empty() {
        if let Some(hit) = keys.get_key_value(&low).filter(|(_, o)| o.act.is_none()) {
            return Some(hit);
        }
        if let Some(hit) = keys.iter().find(|(_, o)| o.act.is_none() && o.path.trim().eq_ignore_ascii_case(path.trim())) {
            return Some(hit);
        }
    }
    keys.iter().find(|(_, o)| o.act.is_none() && is_program(&o.path) && same(o))
}

/// The name a key is kept under: "act:<tool>" for a tool, the path in lower case for anything else.
pub fn id_for(entry: &SpotKey, fallback: &str) -> String {
    if let Some(a) = &entry.act {
        return format!("act:{a}");
    }
    let p = entry.path.trim();
    if p.is_empty() { fallback.to_string() } else { p.to_lowercase() }
}

/// A key set (`id` is where the app's key was kept, if it had one): the key is this app's alone, and
/// the app has this one key (an older key of the same app goes, as does whoever had the key before).
pub fn set_key(keys: &Keys, id: &str, entry: SpotKey, same: impl Fn(&SpotKey, &SpotKey) -> bool) -> Keys {
    let new_id = id_for(&entry, id);
    let mut out = Keys::new();
    for (k, o) in keys {
        let older = k == id || k == &new_id || (entry.act.is_none() && o.act.is_none() && is_program(&entry.path) && same(o, &entry));
        if older || o.key.eq_ignore_ascii_case(&entry.key) {
            continue;
        }
        out.insert(k.clone(), o.clone());
    }
    out.insert(new_id, entry);
    out
}

/// A key taken off (and any older key of the same app, so the app has none).
pub fn clear_key(keys: &Keys, id: &str, same: impl Fn(&SpotKey, &SpotKey) -> bool) -> Keys {
    let Some(gone) = keys.get(id) else { return keys.clone() };
    keys.iter()
        .filter(|(k, o)| *k != id && !(gone.act.is_none() && o.act.is_none() && is_program(&gone.path) && same(o, gone)))
        .map(|(k, o)| (k.clone(), o.clone()))
        .collect()
}

/// Keys from before 2.25.11 (kept in Cat Spot's own window) join the settings: only those whose key
/// isn't taken and whose app has no key yet. Nothing that's there is changed.
pub fn import_keys(keys: &Keys, old: &Keys) -> Keys {
    let mut out = keys.clone();
    for (k, o) in old {
        let taken = out.contains_key(k) || out.values().any(|x| x.key.eq_ignore_ascii_case(&o.key));
        let has = o.act.is_none() && out.values().any(|x| x.act.is_none() && same_app(&x.path, &o.path));
        if !taken && !has && !o.key.trim().is_empty() {
            out.insert(k.clone(), o.clone());
        }
    }
    out
}

/// Each key's path made to last (`lasting` gives it). A key that moves is kept under its new path when
/// that name is free, and under its old one otherwise: none is ever dropped or merged.
/// Returns the keys and the names of the apps whose path moved.
pub fn settle_keys(keys: &Keys, lasting: impl Fn(&SpotKey) -> String) -> (Keys, Vec<String>) {
    let mut out = Keys::new();
    let mut moved = Vec::new();
    for (k, o) in keys {
        let now = if o.act.is_none() && is_program(&o.path) { lasting(o) } else { o.path.clone() };
        if now.trim().is_empty() || now == o.path {
            out.insert(k.clone(), o.clone());
        } else {
            moved.push((k.clone(), SpotKey { path: now, ..o.clone() }));
        }
    }
    let names = moved.iter().map(|(_, o)| if o.name.is_empty() { o.path.clone() } else { o.name.clone() }).collect();
    for (k, o) in moved {
        let want = o.path.to_lowercase();
        let mut id = if out.contains_key(&want) { k } else { want };
        let mut n = 2;
        while out.contains_key(&id) {
            id = format!("{}#{n}", id.split('#').next().unwrap_or(&id));
            n += 1;
        }
        out.insert(id, o);
    }
    (out, names)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(k: &str, path: &str, name: &str) -> SpotKey {
        SpotKey { key: k.into(), path: path.into(), name: name.into(), act: None }
    }
    const CLAUDE_OLD: &str = r"C:\Program Files\WindowsApps\Claude_20.3155.2.0_x64__pzs8sxrjxfjjc\app\claude.exe";
    const CLAUDE_NEW: &str = r"C:\Program Files\WindowsApps\Claude_20.10192.1.0_x64__pzs8sxrjxfjjc\app\claude.exe";
    const CLAUDE_ID: &str = r"shell:AppsFolder\Claude_pzs8sxrjxfjjc!Claude";
    const DISCORD_OLD: &str = r"C:\Users\Me\AppData\Local\Discord\app-1.0.9274\Discord.exe";
    const DISCORD_NEW: &str = r"C:\Users\Me\AppData\Local\Discord\app-1.0.9275\Discord.exe";
    const WISPR_APP: &str = r"C:\Users\Me\AppData\Local\WisprFlow\app-1.6.1882\Wispr Flow.exe";
    const WISPR_STUB: &str = r"C:\Users\Me\AppData\Local\WisprFlow\Wispr Flow.exe";

    fn apps() -> Vec<(String, String)> {
        vec![
            ("Claude".into(), "Claude_pzs8sxrjxfjjc!Claude".into()),
            ("WhatsApp".into(), "5319275A.WhatsAppDesktop_cv1g1gvanyjgm!App".into()),
            ("Word".into(), "Microsoft.Office_8wekyb3d8bbwe!Word".into()),
            ("Excel".into(), "Microsoft.Office_8wekyb3d8bbwe!Excel".into()),
            ("Notepad".into(), "Microsoft.WindowsNotepad_8wekyb3d8bbwe!App".into()),
        ]
    }

    #[test]
    fn a_store_app_is_the_same_app_in_every_version_and_by_its_app_id() {
        assert!(same_app(CLAUDE_OLD, CLAUDE_NEW));
        assert!(same_app(CLAUDE_OLD, CLAUDE_ID));
        assert!(same_app(CLAUDE_ID, CLAUDE_NEW));
        assert_eq!(store_family(CLAUDE_OLD).as_deref(), Some("Claude_pzs8sxrjxfjjc"));
        assert_eq!(store_family(CLAUDE_ID).as_deref(), Some("Claude_pzs8sxrjxfjjc"));
        // Two apps of one package are two apps.
        assert!(!same_app(r"shell:AppsFolder\Microsoft.Office_8wekyb3d8bbwe!Word", r"shell:AppsFolder\Microsoft.Office_8wekyb3d8bbwe!Excel"));
        assert!(!same_app(CLAUDE_OLD, r"C:\Program Files\WindowsApps\Dia_1.0.0.0_x64__pzs8sxrjxfjjc\dia.exe"));
    }

    #[test]
    fn an_app_that_updates_into_new_folders_is_the_same_app() {
        assert!(same_app(DISCORD_OLD, DISCORD_NEW));
        assert!(same_app(WISPR_APP, WISPR_STUB));
        assert!(!same_app(DISCORD_NEW, WISPR_APP));
        assert!(!same_app(r"C:\Tools\a.exe", r"C:\Other\a.exe"));
        // Folders and files are what they are.
        assert!(!same_app(r"C:\Users\Me\Downloads", r"C:\Users\You\Downloads"));
        assert!(same_app(r"C:\Users\Me\Downloads", r"c:\users\me\downloads"));
    }

    #[test]
    fn a_store_apps_program_turns_into_its_app_id() {
        assert_eq!(store_app_id(CLAUDE_OLD, "Claude", &apps()).as_deref(), Some("Claude_pzs8sxrjxfjjc!Claude"));
        let wa = r"C:\Program Files\WindowsApps\5319275A.WhatsAppDesktop_2.2647.101.0_x64__cv1g1gvanyjgm\WhatsApp.Root.exe";
        assert_eq!(store_app_id(wa, "WhatsApp.Root", &apps()).as_deref(), Some("5319275A.WhatsAppDesktop_cv1g1gvanyjgm!App"));
        // A package with several apps: the one named like it, or none rather than a wrong one.
        let word = r"C:\Program Files\WindowsApps\Microsoft.Office_16.0.1.0_x64__8wekyb3d8bbwe\root\winword.exe";
        assert_eq!(store_app_id(word, "Word", &apps()).as_deref(), Some("Microsoft.Office_8wekyb3d8bbwe!Word"));
        assert_eq!(store_app_id(word, "Writer", &apps()), None);
        assert_eq!(store_app_id(DISCORD_NEW, "Discord", &apps()), None);
        assert_eq!(store_app_id(CLAUDE_ID, "Claude", &apps()), None);
    }

    #[test]
    fn a_rows_key_is_found_by_its_app() {
        let mut keys = Keys::new();
        keys.insert(CLAUDE_OLD.to_lowercase(), key("C", CLAUDE_OLD, "Claude"));
        keys.insert(DISCORD_OLD.to_lowercase(), key("K", DISCORD_OLD, "Discord"));
        keys.insert("act:ocr".into(), SpotKey { key: "3".into(), path: String::new(), name: "Copy text".into(), act: Some("ocr".into()) });
        let find = |path: &str| key_for(&keys, path, |o| same_app(&o.path, path)).map(|(_, o)| o.key.clone());
        assert_eq!(find(CLAUDE_NEW).as_deref(), Some("C"));
        assert_eq!(find(CLAUDE_ID).as_deref(), Some("C"));
        assert_eq!(find(DISCORD_NEW).as_deref(), Some("K"));
        assert_eq!(find(WISPR_STUB), None);
        assert_eq!(find(""), None);
    }

    #[test]
    fn setting_a_key_keeps_every_other_app_and_takes_the_key_from_whoever_had_it() {
        let mut keys = Keys::new();
        keys.insert(CLAUDE_OLD.to_lowercase(), key("C", CLAUDE_OLD, "Claude"));
        keys.insert(DISCORD_OLD.to_lowercase(), key("K", DISCORD_OLD, "Discord"));
        keys.insert(WISPR_APP.to_lowercase(), key("F", WISPR_APP, "Wispr Flow"));
        let same = |a: &SpotKey, b: &SpotKey| same_app(&a.path, &b.path);
        // Claude again, as it is now, with L: its old key goes, the others stay.
        let next = set_key(&keys, &CLAUDE_OLD.to_lowercase(), key("L", CLAUDE_ID, "Claude"), same);
        assert_eq!(next.len(), 3);
        assert_eq!(next.get(&CLAUDE_ID.to_lowercase()).map(|o| o.key.as_str()), Some("L"));
        assert!(!next.contains_key(&CLAUDE_OLD.to_lowercase()));
        // K for Wispr Flow: Discord lets K go, Wispr Flow has K.
        let next = set_key(&next, &WISPR_APP.to_lowercase(), key("K", WISPR_APP, "Wispr Flow"), same);
        assert_eq!(next.len(), 2);
        assert_eq!(next.get(&WISPR_APP.to_lowercase()).map(|o| o.key.as_str()), Some("K"));
        // Taken off: that app's keys go, nothing else.
        let next = clear_key(&next, &WISPR_APP.to_lowercase(), same);
        assert_eq!(next.len(), 1);
        assert_eq!(clear_key(&next, "nothing", same), next);
    }

    #[test]
    fn settling_never_drops_a_key() {
        let mut keys = Keys::new();
        keys.insert(CLAUDE_OLD.to_lowercase(), key("C", CLAUDE_OLD, "Claude"));
        // The same app twice (set again after an update): both stay.
        keys.insert(CLAUDE_NEW.to_lowercase(), key("X", CLAUDE_NEW, "Claude"));
        keys.insert(CLAUDE_ID.to_lowercase(), key("Y", CLAUDE_ID, "Claude"));
        keys.insert("act:ocr".into(), SpotKey { key: "3".into(), path: String::new(), name: "Copy text".into(), act: Some("ocr".into()) });
        keys.insert(r"c:\users\me\downloads".into(), key("D", r"C:\Users\Me\Downloads", "Downloads"));
        let lasting = |o: &SpotKey| store_app_id(&o.path, &o.name, &apps()).map(|id| format!("shell:AppsFolder\\{id}")).unwrap_or_else(|| o.path.clone());
        let (out, moved) = settle_keys(&keys, lasting);
        assert_eq!(out.len(), keys.len());
        assert_eq!(moved.len(), 2);
        let mut letters: Vec<_> = out.values().map(|o| o.key.clone()).collect();
        letters.sort();
        assert_eq!(letters, ["3", "C", "D", "X", "Y"]);
        assert!(out.values().filter(|o| o.name == "Claude").all(|o| o.path == CLAUDE_ID));
        // Settled again, nothing moves.
        let (again, moved) = settle_keys(&out, lasting);
        assert_eq!(again, out);
        assert!(moved.is_empty());
    }

    #[test]
    fn old_keys_only_fill_gaps() {
        let mut keys = Keys::new();
        keys.insert(CLAUDE_ID.to_lowercase(), key("C", CLAUDE_ID, "Claude"));
        let mut old = Keys::new();
        old.insert(CLAUDE_OLD.to_lowercase(), key("Q", CLAUDE_OLD, "Claude"));
        old.insert("x".into(), key("C", DISCORD_OLD, "Discord"));
        old.insert(WISPR_APP.to_lowercase(), key("F", WISPR_APP, "Wispr Flow"));
        let out = import_keys(&keys, &old);
        assert_eq!(out.len(), 2);
        assert_eq!(out.get(&CLAUDE_ID.to_lowercase()).map(|o| o.key.as_str()), Some("C"));
        assert!(out.contains_key(&WISPR_APP.to_lowercase()));
    }
}
