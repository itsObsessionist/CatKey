//! Linux: the shortcut coach, the `coach` module on Linux (P-151). The coach learns which apps you use
//! with the mouse where a shortcut would do; it reads what's under the pointer, which Windows and a Mac
//! tell apps and a Linux desktop doesn't the same way on every session. The first Linux version has no
//! tips: everything the app asks of the coach answers as when it has nothing to say yet.
#![allow(dead_code)]
use serde::Serialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use tauri::AppHandle;

pub const SAVED_PER_SHORTCUT_MS: u64 = 1_600;

#[derive(Serialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct TipPayload {
    pub id: String,
    pub app: String,
    pub app_name: String,
    pub name: String,
    pub keys: String,
    pub saves_ms: u64,
    pub times: u32,
    pub seq: u32,
    pub demo: bool,
    pub anchor: String,
    pub sound: bool,
}

pub fn set_settings(_s: &catkey_core::Settings) {}
pub fn set_dict(_dir: &Path, _dict: HashMap<String, Vec<(String, String)>>) {}
pub fn count_combo(_app: &str) {}
pub fn flush(_force: bool) {}
pub fn stats_json() -> serde_json::Value {
    serde_json::json!({ "savedPerShortcutMs": SAVED_PER_SHORTCUT_MS, "lostMenuMs": 2_400, "lostButtonMs": 1_600 })
}
pub fn forget_tip(_id: &str) {}
pub fn last_tip() -> Option<TipPayload> {
    None
}
pub fn demo() {}
pub fn hide() {}
pub fn tip_info(_id: &str) -> Option<TipPayload> {
    None
}
pub fn click(_x: f64, _y: f64, _down: bool) {}
pub fn start(_app: AppHandle, _dir: PathBuf, _s: &catkey_core::Settings) {
    crate::log("coach: tips come to Linux later");
}
