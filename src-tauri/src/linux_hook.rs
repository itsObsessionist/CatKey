//! Linux: the keyboard, the `hook` module on Linux (as mac_hook.rs is on a Mac; P-151).
//!
//! Cat Key reads the keyboards below the display server, from the kernel's input devices (evdev), so
//! the same works on X11 and on Wayland. It takes each keyboard for itself (a grab), runs every key
//! through the engine as on Windows, and types what comes out, and every key it lets through, on a
//! keyboard of its own (uinput). The Windows key on its own opens Cat Spot (the desktop then never
//! sees it alone, as Cat Spot's key on Windows); with another key it's the desktop's as before.
//!
//! Reading keyboards and typing aren't allowed by default. The person allows it once from the
//! Permissions page: the desktop's own password question (pkexec) adds a rule that gives the person
//! at the computer those two devices (udev's `uaccess`, as for a game controller), and works at once.
//! Nothing here runs as administrator afterwards.
#![allow(dead_code)]
use catkey_core::engine::Effect;
use catkey_core::{Compiled, Engine, Env, KeyEvent, Out};
use evdev::{Device, EventType, InputEvent, KeyCode};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

pub enum Cmd {
    Config(Arc<Compiled>),
    Enabled(bool),
    StartRecord,
    StopRecord,
    /// Look for keyboards again (one was plugged in).
    Refresh,
    Quit,
}

/// Keys the watchdog fixed (Windows only; always 0 here).
pub static WATCH_FIXES: AtomicU32 = AtomicU32::new(0);
/// The Windows key on its own opens Cat Spot (switcher.rs sets it from Cat Spot's key).
pub static WIN_PAW: AtomicBool = AtomicBool::new(false);

const OWN_NAME: &str = "Cat Key keyboard";

/// evdev key code ⇄ the engine's virtual key (Windows' numbers, which the engine and the rules use).
const KEYS: &[(u16, u8)] = &[
    (1, 0x1B), (2, 0x31), (3, 0x32), (4, 0x33), (5, 0x34), (6, 0x35), (7, 0x36), (8, 0x37), (9, 0x38), (10, 0x39), (11, 0x30),
    (12, 0xBD), (13, 0xBB), (14, 0x08), (15, 0x09), (16, 0x51), (17, 0x57), (18, 0x45), (19, 0x52), (20, 0x54), (21, 0x59),
    (22, 0x55), (23, 0x49), (24, 0x4F), (25, 0x50), (26, 0xDB), (27, 0xDD), (28, 0x0D), (29, 0xA2), (30, 0x41), (31, 0x53),
    (32, 0x44), (33, 0x46), (34, 0x47), (35, 0x48), (36, 0x4A), (37, 0x4B), (38, 0x4C), (39, 0xBA), (40, 0xDE), (41, 0xC0),
    (42, 0xA0), (43, 0xDC), (44, 0x5A), (45, 0x58), (46, 0x43), (47, 0x56), (48, 0x42), (49, 0x4E), (50, 0x4D), (51, 0xBC),
    (52, 0xBE), (53, 0xBF), (54, 0xA1), (55, 0x6A), (56, 0xA4), (57, 0x20), (58, 0x14), (59, 0x70), (60, 0x71), (61, 0x72),
    (62, 0x73), (63, 0x74), (64, 0x75), (65, 0x76), (66, 0x77), (67, 0x78), (68, 0x79), (69, 0x90), (70, 0x91), (71, 0x67),
    (72, 0x68), (73, 0x69), (74, 0x6D), (75, 0x64), (76, 0x65), (77, 0x66), (78, 0x6B), (79, 0x61), (80, 0x62), (81, 0x63),
    (82, 0x60), (83, 0x6E), (86, 0xE2), (87, 0x7A), (88, 0x7B), (97, 0xA3), (98, 0x6F), (99, 0x2C), (100, 0xA5), (102, 0x24),
    (103, 0x26), (104, 0x21), (105, 0x25), (106, 0x27), (107, 0x23), (108, 0x28), (109, 0x22), (110, 0x2D), (111, 0x2E),
    (113, 0xAD), (114, 0xAE), (115, 0xAF), (119, 0x13), (125, 0x5B), (126, 0x5C), (127, 0x5D), (163, 0xB0), (164, 0xB3),
    (165, 0xB1), (166, 0xB2), (183, 0x7C), (184, 0x7D), (185, 0x7E), (186, 0x7F), (187, 0x80), (188, 0x81), (189, 0x82),
    (190, 0x83), (191, 0x84), (192, 0x85), (193, 0x86), (194, 0x87), (96, 0x0D),
];

pub(crate) fn code_to_vk(code: u16) -> u8 {
    KEYS.iter().find(|(c, _)| *c == code).map(|(_, v)| *v).unwrap_or(0)
}
pub(crate) fn vk_to_code(vk: u8) -> Option<u16> {
    KEYS.iter().find(|(_, v)| *v == vk).map(|(c, _)| *c)
}

/// The modifiers in the order the hooks keep them (left/right Ctrl, Shift, Alt, Windows).
const MODS: [u8; 8] = [0xA2, 0xA3, 0xA0, 0xA1, 0xA4, 0xA5, 0x5B, 0x5C];
fn mod_index(vk: u8) -> Option<usize> {
    MODS.iter().position(|m| *m == vk)
}

// ---------------------------------------------------------------- what the engine asks about

struct LinuxEnv {
    exe: String,
    checked: Option<Instant>,
    phys: u8,
}

impl Env for LinuxEnv {
    fn foreground_exe(&mut self) -> &str {
        if self.checked.is_none_or(|t| t.elapsed() > Duration::from_millis(300)) {
            self.exe = crate::win::front_app().map(|(e, _)| e).unwrap_or_default();
            self.checked = Some(Instant::now());
        }
        &self.exe
    }
    fn key_down_async(&mut self, vk: u8) -> bool {
        mod_index(vk).is_some_and(|i| self.phys & (1 << i) != 0)
    }
}

struct Ctx {
    engine: Engine,
    env: LinuxEnv,
    effects: Sender<Effect>,
    out: Option<evdev::uinput::VirtualDevice>,
    /// The Windows key went down on its own and is held back: Cat Spot's if it comes up alone.
    win_held: Option<u16>,
    cap_down: [bool; 256],
    typed: String,
}

static CTX: Mutex<Option<Ctx>> = Mutex::new(None);
static RUNNING: AtomicBool = AtomicBool::new(false);
static CALLS: AtomicU32 = AtomicU32::new(0);
static CAPTURE: AtomicBool = AtomicBool::new(false);
static TEST_KEYS: AtomicBool = AtomicBool::new(false);
static T0: OnceLock<Instant> = OnceLock::new();

fn now_ms() -> u32 {
    T0.get_or_init(Instant::now).elapsed().as_millis() as u32
}

impl Ctx {
    fn emit(&mut self, code: u16, value: i32) {
        if let Some(d) = self.out.as_mut() {
            let _ = d.emit(&[InputEvent::new(EventType::KEY.0, code, value)]);
        }
    }
    fn send_out(&mut self) {
        let outs: Vec<Out> = std::mem::take(&mut self.engine.out);
        for o in outs {
            match o {
                Out::Key { vk, down } | Out::Raw { vk, down, .. } => {
                    if let Some(code) = vk_to_code(vk) {
                        self.emit(code, down as i32);
                    }
                }
                Out::Unicode { unit, down } => {
                    if down {
                        if let Some(c) = char::from_u32(unit as u32) {
                            self.typed.push(c);
                        }
                    }
                }
                Out::Dummy => {}
            }
        }
        // Text to type: the clipboard and Ctrl+V (a keyboard can't type every letter).
        if !self.typed.is_empty() {
            let text = std::mem::take(&mut self.typed);
            if crate::win::clipboard_write_text(&text) {
                for (code, v) in [(29u16, 1), (47, 1), (47, 0), (29, 0)] {
                    self.emit(code, v);
                }
            }
        }
    }
    fn flush_effects(&mut self) {
        for e in self.engine.effects.drain(..) {
            let _ = self.effects.send(e);
        }
    }
}

/// One key from a keyboard. True when it goes no further.
fn on_key(code: u16, value: i32) {
    CALLS.fetch_add(1, Ordering::Relaxed);
    let Ok(mut g) = CTX.lock() else { return };
    let Some(ctx) = g.as_mut() else { return };
    let vk = code_to_vk(code);
    let down = value != 0;
    if vk == 0 {
        ctx.emit(code, value);
        return;
    }
    let modifier = mod_index(vk);
    if let Some(i) = modifier {
        if down {
            ctx.env.phys |= 1 << i;
        } else {
            ctx.env.phys &= !(1 << i);
        }
    }
    // The Windows key on its own: held back while it's down; up again alone, it opens Cat Spot.
    let is_win = vk == 0x5B || vk == 0x5C;
    if WIN_PAW.load(Ordering::Relaxed) {
        if is_win && value == 1 && ctx.win_held.is_none() && ctx.env.phys & !(0xC0) == 0 {
            ctx.win_held = Some(code);
            return;
        }
        if is_win && value == 2 && ctx.win_held == Some(code) {
            return;
        }
        if is_win && value == 0 && ctx.win_held == Some(code) {
            ctx.win_held = None;
            static FIRST: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
            if FIRST.swap(false, std::sync::atomic::Ordering::Relaxed) {
                crate::log("keyboard: the Super key on its own opens Cat Spot");
            }
            crate::switcher::from_win_key();
            return;
        }
        if let Some(held) = ctx.win_held.take() {
            // Another key with it: a Windows-key shortcut (the desktop's, or a rule's), as it was.
            through(ctx, held, 1);
        }
    }
    let phys = ctx.env.phys;
    if modifier.is_none() && crate::switcher::summon_key(vk, down, || phys) {
        return;
    }
    if modifier.is_none() && crate::switcher::number_key(vk, down, phys != 0) {
        return;
    }
    // Training: keys go to the trainer only while a round runs and Cat Key is in front.
    let i = vk as usize;
    if !down && ctx.cap_down[i] {
        ctx.cap_down[i] = false;
        if !ctx.engine.is_recording() {
            return;
        }
    } else if down && modifier.is_none() && CAPTURE.load(Ordering::Relaxed) && crate::win::front_app().is_some_and(|(_, pid)| pid as u32 == std::process::id()) {
        ctx.cap_down[i] = true;
        if !ctx.engine.is_recording() {
            return;
        }
    }
    through(ctx, code, value);
}

/// A key through the engine: what it sends, then the key itself unless the engine kept it.
fn through(ctx: &mut Ctx, code: u16, value: i32) {
    let vk = code_to_vk(code);
    let ev = KeyEvent { vk, scan: code, down: value != 0, extended: false, time: now_ms(), injected: false };
    let swallow = ctx.engine.handle(ev, &mut ctx.env);
    ctx.send_out();
    if !swallow {
        ctx.emit(code, value);
    }
    ctx.flush_effects();
}

// ---------------------------------------------------------------- permission

/// Cat Key may read the keyboards and type on a keyboard of its own.
pub fn keyboard_allowed() -> bool {
    let typing = std::fs::OpenOptions::new().write(true).open("/dev/uinput").is_ok();
    typing && keyboards().next().is_some()
}

/// The rule that lets the person at the computer use the keyboards and the typing device (and the
/// typing device's module, now and at every start). Asked through the desktop's password question.
const RULE: &str = "KERNEL==\"uinput\", SUBSYSTEM==\"misc\", TAG+=\"uaccess\", OPTIONS+=\"static_node=uinput\"\nSUBSYSTEM==\"input\", KERNEL==\"event*\", ENV{ID_INPUT_KEYBOARD}==\"1\", TAG+=\"uaccess\"\n";

/// Ask once (the desktop shows its own password question). True when it's allowed afterwards.
pub fn ask_permission() -> bool {
    let script = format!(
        "set -e; printf '%s' '{}' > /etc/udev/rules.d/70-cat-key.rules; echo uinput > /etc/modules-load.d/cat-key.conf; modprobe uinput || true; udevadm control --reload-rules; udevadm trigger --subsystem-match=input --subsystem-match=misc",
        RULE.replace('\'', "'\\''")
    );
    let ok = std::process::Command::new("pkexec").args(["sh", "-c", &script]).status().map(|s| s.success()).unwrap_or(false);
    crate::log(&format!("keyboard: asked for keyboard access: {}", if ok { "allowed" } else { "not allowed" }));
    std::thread::sleep(Duration::from_millis(800));
    keyboard_allowed()
}

fn keyboards() -> impl Iterator<Item = (std::path::PathBuf, Device)> {
    evdev::enumerate().filter(|(_, d)| {
        d.name() != Some(OWN_NAME) && d.supported_keys().is_some_and(|k| k.contains(KeyCode::KEY_A) && k.contains(KeyCode::KEY_ENTER) && k.contains(KeyCode::KEY_SPACE))
    })
}

// ---------------------------------------------------------------- starting

pub fn start(compiled: Arc<Compiled>, enabled: bool, effects: Sender<Effect>) {
    T0.get_or_init(Instant::now);
    if let Ok(mut g) = CTX.lock() {
        *g = Some(Ctx {
            engine: Engine::new(compiled, enabled),
            env: LinuxEnv { exe: String::new(), checked: None, phys: 0 },
            effects,
            out: None,
            win_held: None,
            cap_down: [false; 256],
            typed: String::new(),
        });
    }
    std::thread::Builder::new().name("catkey-keyboard".into()).spawn(run).expect("start keyboard thread");
}

fn virtual_keyboard() -> Option<evdev::uinput::VirtualDevice> {
    let mut keys = evdev::AttributeSet::<KeyCode>::new();
    for code in 1..=255u16 {
        keys.insert(KeyCode::new(code));
    }
    evdev::uinput::VirtualDevice::builder().ok()?.name(OWN_NAME).with_keys(&keys).ok()?.build().ok()
}

static GRABBED: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn run() {
    let mut said = false;
    while !keyboard_allowed() {
        if !said {
            said = true;
            crate::log("keyboard: waiting for keyboard access (Permissions → Keyboard)");
        }
        std::thread::sleep(Duration::from_secs(2));
    }
    let Some(dev) = virtual_keyboard() else {
        crate::log("keyboard: couldn't make Cat Key's own keyboard");
        return;
    };
    if let Ok(mut g) = CTX.lock() {
        if let Some(ctx) = g.as_mut() {
            ctx.out = Some(dev);
        }
    }
    // The new keyboard needs a moment before the desktop listens to it.
    std::thread::sleep(Duration::from_millis(400));
    RUNNING.store(true, Ordering::SeqCst);
    crate::log("keyboard: running (evdev)");
    loop {
        grab_new();
        std::thread::sleep(Duration::from_secs(3));
    }
}

/// Every keyboard not read yet gets a reader of its own (a keyboard plugged in later too).
fn grab_new() {
    for (path, mut d) in keyboards() {
        let p = path.to_string_lossy().to_string();
        if GRABBED.lock().map(|g| g.contains(&p)).unwrap_or(true) {
            continue;
        }
        // Keys held while Cat Key takes the keyboard would stay down for the desktop: wait.
        let held = d.get_key_state().map(|s| s.iter().count()).unwrap_or(0);
        if held > 0 {
            continue;
        }
        if let Err(e) = d.grab() {
            crate::log(&format!("keyboard: couldn't take {} ({e})", d.name().unwrap_or("a keyboard")));
            continue;
        }
        crate::log(&format!("keyboard: reading {} ({p})", d.name().unwrap_or("a keyboard")));
        if let Ok(mut g) = GRABBED.lock() {
            g.push(p.clone());
        }
        std::thread::Builder::new()
            .name("catkey-keyboard-read".into())
            .spawn(move || {
                loop {
                    match d.fetch_events() {
                        Ok(evs) => {
                            for ev in evs {
                                if ev.event_type() == EventType::KEY {
                                    let r = std::panic::catch_unwind(|| on_key(ev.code(), ev.value()));
                                    if r.is_err() {
                                        recover();
                                    }
                                }
                            }
                        }
                        Err(_) => break, // unplugged
                    }
                }
                if let Ok(mut g) = GRABBED.lock() {
                    g.retain(|x| *x != p);
                }
                crate::log(&format!("keyboard: {p} went away"));
            })
            .ok();
    }
}

/// A bug in the engine must never leave keys stuck: reset and carry on.
fn recover() {
    crate::log("keyboard engine panicked; state reset");
    if let Ok(mut g) = CTX.lock() {
        if let Some(ctx) = g.as_mut() {
            ctx.engine.hard_reset();
            ctx.send_out();
        }
    }
}

pub fn engine_running() -> bool {
    RUNNING.load(Ordering::SeqCst)
}

pub fn hook_calls() -> u32 {
    CALLS.load(Ordering::Relaxed)
}

/// Send a command to the keyboard engine (safe from any thread).
pub fn send(cmd: Cmd) {
    if let Ok(mut g) = CTX.lock() {
        if let Some(ctx) = g.as_mut() {
            match cmd {
                Cmd::Config(c) => ctx.engine.set_compiled(c),
                Cmd::Enabled(on) => {
                    ctx.engine.set_enabled(on);
                    ctx.send_out();
                }
                Cmd::StartRecord => ctx.engine.start_recording(now_ms()),
                Cmd::StopRecord => ctx.engine.stop_recording(),
                Cmd::Refresh => {}
                Cmd::Quit => {
                    ctx.engine.set_enabled(false);
                    ctx.send_out();
                }
            }
            ctx.flush_effects();
        }
    }
}

/// Keys to the app in front, on Cat Key's own keyboard ("ctrl", "shift", "alt", "super" and a key).
pub fn press(mods: &[&str], k: &str) {
    let m: Vec<u16> = mods
        .iter()
        .filter_map(|m| match m.to_lowercase().as_str() {
            "ctrl" | "control" => Some(29),
            "shift" => Some(42),
            "alt" | "option" => Some(56),
            "super" | "cmd" | "command" | "win" | "meta" => Some(125),
            _ => None,
        })
        .collect();
    let up = k.to_uppercase();
    let key = if up.len() == 1 {
        vk_to_code(up.as_bytes()[0])
    } else {
        match up.as_str() {
            "ENTER" | "RETURN" => Some(28),
            "TAB" => Some(15),
            "ESC" | "ESCAPE" => Some(1),
            "SPACE" => Some(57),
            _ => None,
        }
    };
    let Some(key) = key else { return };
    if let Ok(mut g) = CTX.lock() {
        if let Some(ctx) = g.as_mut() {
            for c in &m {
                ctx.emit(*c, 1);
            }
            ctx.emit(key, 1);
            ctx.emit(key, 0);
            for c in m.iter().rev() {
                ctx.emit(*c, 0);
            }
        }
    }
}

pub fn set_capture(on: bool) {
    CAPTURE.store(on, Ordering::SeqCst);
}

pub fn set_test_keys(on: bool) {
    TEST_KEYS.store(on, Ordering::SeqCst);
}

// ---------------------------------------------------------------- shortcuts being learned (the coach is
// Windows' and the Mac's for now)

pub struct Tracked;

pub fn set_tracked(_list: Vec<(String, catkey_core::keys::Shortcut, Vec<String>)>) {}

pub fn take_tracked_counts() -> std::collections::HashMap<String, u32> {
    std::collections::HashMap::new()
}

static DIAG: Mutex<Option<Vec<String>>> = Mutex::new(None);

pub fn diag_set(on: bool) {
    if let Ok(mut g) = DIAG.lock() {
        *g = on.then(Vec::new);
    }
}

pub fn diag_take() -> (bool, Vec<String>) {
    match DIAG.lock() {
        Ok(mut g) => match g.as_mut() {
            Some(v) => (true, std::mem::take(v)),
            None => (false, Vec::new()),
        },
        Err(_) => (false, Vec::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_go_both_ways() {
        for (code, vk) in KEYS {
            if *code == 96 {
                continue; // the number pad's Enter is Enter
            }
            assert_eq!(code_to_vk(*code), *vk);
            assert_eq!(vk_to_code(*vk), Some(*code), "vk {vk:#x}");
        }
        assert_eq!(code_to_vk(30), 0x41); // A
        assert_eq!(code_to_vk(125), 0x5B); // the left Windows key
    }
}
