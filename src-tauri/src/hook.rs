//! The low-level keyboard hook.
//!
//! Three parts, so that a slow program elsewhere can never make Cat Key miss a key:
//!
//! * The **hook thread** owns the hook and the [`Engine`]. Its callback only decides
//!   "swallow or pass" and queues the keys to send. It never sends and never waits.
//!   Windows skips a hook that answers late (the original Alt+W then reaches the app:
//!   the "ding") and silently removes it if that keeps happening.
//! * The **sender thread** sends the queued keys. `SendInput` can wait on every other
//!   program's keyboard hook (overlays, dictation and macro tools); only this thread
//!   waits, so the hook thread is always free to answer the next key at once.
//! * A **watchdog** on the hook thread gets every real key straight from the keyboard
//!   (raw input). If the hook missed a key release, the watchdog finishes that press,
//!   so the next press works the first time. If the hook stopped getting keys, the
//!   watchdog installs it again at once (not 10 seconds later), and if that doesn't
//!   bring it back, starts the whole keyboard thread over.
//!
//! Raw input is one listener per program: whoever registers last gets the keyboard. The
//! window library registers its own when the app is built (after this thread started), so
//! the app asks for it back ([`Cmd::Rewatch`]) and every refresh checks it's still ours.

use catkey_core::engine::{Effect, Engine, Env, KeyEvent, Out};
use catkey_core::keys::{key_name, DUMMY_VK};
use catkey_core::Compiled;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Condvar, Mutex};

use windows_sys::Win32::Foundation::{GetLastError, HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::SystemInformation::GetTickCount;
use windows_sys::Win32::System::Threading::{
    GetCurrentThread, GetCurrentThreadId, SetThreadPriority, THREAD_PRIORITY_TIME_CRITICAL,
};
use windows_sys::Win32::UI::Accessibility::{SetWinEventHook, HWINEVENTHOOK};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, MapVirtualKeyW, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY,
    KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, MAPVK_VK_TO_VSC_EX,
};
use windows_sys::Win32::UI::Input::{
    GetRawInputData, GetRegisteredRawInputDevices, RegisterRawInputDevices, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE,
    RAWINPUTHEADER, RIDEV_INPUTSINK, RID_INPUT, RIM_TYPEKEYBOARD,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, CreateWindowExW, DefWindowProcW, DispatchMessageW, GetForegroundWindow, GetGUIThreadInfo, GetMessageW,
    GetWindowThreadProcessId, KillTimer, PeekMessageW, PostQuitMessage, PostThreadMessageW, RegisterClassW, SetTimer,
    SetWindowsHookExW, UnhookWindowsHookEx, EVENT_SYSTEM_DESKTOPSWITCH, HC_ACTION, HHOOK, HWND_MESSAGE, KBDLLHOOKSTRUCT,
    LLKHF_EXTENDED, LLKHF_INJECTED, MSG, PM_NOREMOVE, RI_KEY_BREAK, RI_KEY_E0, RI_KEY_E1, WH_KEYBOARD_LL,
    GUITHREADINFO, WINEVENT_OUTOFCONTEXT, WM_APP, WM_INPUT, WM_KEYDOWN, WM_SYSKEYDOWN, WM_TIMER, WM_USER, WNDCLASSW,
};

/// `dwExtraInfo` on every event we inject, so the hook lets them through.
pub const MARK: usize = 0x0CA7_CA7E;
/// Keys the demo film's recording types (demo.rs, "--demo-film"): taken exactly like a person's
/// presses, so the footage shows what a person sees. Nothing else sends them.
pub const PERSON: usize = 0x4361_7450;

const WM_CATKEY: u32 = WM_APP + 0x0CA;
/// Re-install the hook every so often: keeps us first in line and recovers if
/// Windows ever drops a hook (for example after the PC was very busy).
const REFRESH_MS: u32 = 10_000;
const TIMER_REFRESH: usize = 1;
const TIMER_WATCH: usize = 2;
/// How long the hook may take to see a key release the keyboard already reported. Windows
/// waits at most one second for a hook (LowLevelHooksTimeout) before skipping it.
const WATCH_GRACE_MS: u32 = 1_000;
/// A press the keyboard reported that the hook still hasn't seen after this long: Windows
/// stopped calling the hook (it drops a hook that answered late once, without a word).
/// Putting it in again is cheap, so this errs on the quick side.
const PRESS_GRACE_MS: u32 = 500;
/// A send that takes longer than this is written to the log (another program's
/// keyboard hook is slowing every key down).
const SLOW_SEND_MS: u32 = 150;
/// If queued keys haven't gone out after this long, stop holding real keys back
/// behind them (something is badly stuck; typing must keep working).
const STUCK_SEND_MS: u32 = 2_000;

pub enum Cmd {
    Config(Arc<Compiled>),
    Enabled(bool),
    StartRecord,
    StopRecord,
    /// Put the hook in again (Windows had stopped calling it).
    Refresh,
    /// Take the raw keyboard back for the watchdog (the window library takes it for its
    /// own window when the app is built, after this thread started).
    Rewatch,
    Quit,
}

static THREAD_ID: AtomicU32 = AtomicU32::new(0);
/// Training: while a round runs and Cat Key's window is in front, every real key goes
/// to the trainer only. Nothing reaches Windows or another app (no Alt+F4 by accident).
static CAPTURE: AtomicBool = AtomicBool::new(false);

pub fn set_capture(on: bool) {
    CAPTURE.store(on, Ordering::SeqCst);
}

fn own_window_in_front() -> bool {
    unsafe {
        let fg = GetForegroundWindow();
        if fg.is_null() {
            return false;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(fg, &mut pid);
        pid == windows_sys::Win32::System::Threading::GetCurrentProcessId()
    }
}
static HOOK_OK: AtomicBool = AtomicBool::new(false);

/// The keyboard thread's pulse: when it last woke, where it is, which message, hook calls.
static BEAT: AtomicU32 = AtomicU32::new(0);
static WHERE: AtomicU32 = AtomicU32::new(0);
static LAST_MSG: AtomicU32 = AtomicU32::new(0);
static HOOK_CALLS: AtomicU32 = AtomicU32::new(0);
/// Times the hook was put in again, and the keyboard thread started over, this session.
static REINSTALLS: AtomicU32 = AtomicU32::new(0);
static RESTARTS: AtomicU32 = AtomicU32::new(0);
/// The keyboard thread should start over once its loop ends (it stayed deaf after being
/// put in again).
static RESTART: AtomicBool = AtomicBool::new(false);
/// When the main log last heard about the hook being put back (once a minute at most).
static LAST_KB_LOG: AtomicU32 = AtomicU32::new(0);
/// When the keyboard thread last started over (it does so once a minute at most).
static LAST_RESTART: AtomicU32 = AtomicU32::new(0);
/// Cat Key runs as administrator (then it hears admin apps' keys too).
static SELF_ELEVATED: AtomicBool = AtomicBool::new(false);

/// How many key events Windows has handed to the hook so far (the window compares it with
/// the keys it saw itself, to notice a hook Windows stopped calling).
pub fn hook_calls() -> u32 {
    HOOK_CALLS.load(Ordering::Relaxed)
}

/// How the keyboard thread is doing, for the log.
pub fn pulse() -> String {
    let age = unsafe { GetTickCount() }.wrapping_sub(BEAT.load(Ordering::Relaxed));
    format!(
        "last woke {} ms ago, at step {}, message {:#x}, hook called {} times, put back {} times, thread started over {} times, watchdog {}",
        age,
        WHERE.load(Ordering::Relaxed),
        LAST_MSG.load(Ordering::Relaxed),
        HOOK_CALLS.load(Ordering::Relaxed),
        REINSTALLS.load(Ordering::Relaxed),
        RESTARTS.load(Ordering::Relaxed),
        if WATCH_ON.load(Ordering::Relaxed) { "listening" } else { "deaf" }
    )
}

/// Treat keys typed by other programs as real key presses (only with `--test-keys`,
/// so automated tests can drive Cat Key).
static TEST_KEYS: AtomicBool = AtomicBool::new(false);
/// Keys the watchdog caught that the hook missed, and hook re-installs it caused.
pub static WATCH_FIXES: AtomicU32 = AtomicU32::new(0);
pub static WATCH_REINSTALLS: AtomicU32 = AtomicU32::new(0);

/// Shortcuts you're learning, counted when you use them for real (Train yourself).
pub struct Tracked {
    ids: Vec<String>,
    by_vk: Vec<Vec<(catkey_core::keys::ModSpec, Vec<String>, u32)>>,
}
static TRACKED: Mutex<Option<Arc<Tracked>>> = Mutex::new(None);
static TRACK_COUNTS: Mutex<Vec<(u32, u32)>> = Mutex::new(Vec::new());

pub fn set_tracked(list: Vec<(String, catkey_core::keys::Shortcut, Vec<String>)>) {
    let mut t = Tracked { ids: Vec::with_capacity(list.len()), by_vk: vec![Vec::new(); 256] };
    for (i, (id, sc, apps)) in list.into_iter().enumerate() {
        t.ids.push(id);
        let apps = apps.into_iter().map(|a| a.to_ascii_lowercase()).collect();
        t.by_vk[sc.key as usize].push((sc.mods, apps, i as u32));
    }
    if let Ok(mut g) = TRACKED.lock() {
        *g = if t.ids.is_empty() { None } else { Some(Arc::new(t)) };
    }
    if let Ok(mut c) = TRACK_COUNTS.lock() {
        c.clear();
    }
}

pub fn take_tracked_counts() -> std::collections::HashMap<String, u32> {
    let counts: Vec<(u32, u32)> = TRACK_COUNTS.lock().map(|mut c| std::mem::take(&mut *c)).unwrap_or_default();
    let Some(t) = TRACKED.lock().ok().and_then(|g| g.clone()) else { return Default::default() };
    let mut out = std::collections::HashMap::new();
    for (i, n) in counts {
        if let Some(id) = t.ids.get(i as usize) {
            *out.entry(id.clone()).or_insert(0) += n;
        }
    }
    out
}

/// A real key press: if it's a shortcut being learned, in its app, count it.
fn count_tracked(ctx: &mut Ctx, ev: &KeyEvent) {
    let vk = ev.vk as usize;
    let fresh = ev.down && !ctx.track_down[vk];
    ctx.track_down[vk] = ev.down;
    if fresh && !ev.injected && !ctx.engine.is_recording() {
        crate::keysound::pressed(ev.vk, ctx.engine.held_mods());
    }
    if !fresh || ev.injected || catkey_core::keys::is_modifier(ev.vk) || ctx.engine.is_recording() {
        return;
    }
    let Some(t) = TRACKED.try_lock().ok().and_then(|g| g.clone()) else { return };
    let list = &t.by_vk[vk];
    if list.is_empty() {
        return;
    }
    let mods = ctx.engine.held_mods();
    let mut exe: Option<String> = None;
    for (spec, apps, idx) in list {
        if !spec.matches(mods) {
            continue;
        }
        if !apps.is_empty() {
            let e = exe.get_or_insert_with(|| ctx.env.foreground_exe().to_string());
            if !apps.iter().any(|a| catkey_core::config::app_matches(a, e)) {
                continue;
            }
        }
        if let Ok(mut c) = TRACK_COUNTS.try_lock() {
            match c.iter_mut().find(|(i, _)| i == idx) {
                Some((_, n)) => *n += 1,
                None => c.push((*idx, 1)),
            }
        }
    }
}

/// For the shortcut coach, on real presses only: count shortcuts used in each app
/// (Ctrl, Alt or Win with a key), and notice runs of the same editing key
/// (Backspace ×10 is a word Ctrl+Backspace could delete). A few integer checks:
/// nothing here waits.
fn coach_keys(ctx: &mut Ctx, ev: &KeyEvent, fresh: bool) {
    use catkey_core::keys::bit::*;
    if !fresh || ev.injected || ctx.engine.is_recording() || catkey_core::keys::is_modifier(ev.vk) {
        return;
    }
    let mods = ctx.engine.held_mods();
    // Ctrl+Alt is AltGr on many layouts: it types characters, it isn't a shortcut.
    let altgr = mods & (LCTRL | RCTRL) != 0 && mods & RALT != 0;
    if mods & (LCTRL | RCTRL | LALT | RALT | LWIN | RWIN) != 0 && !altgr {
        crate::coach::count_combo(ctx.env.foreground_exe());
    }
    let vk = ev.vk;
    let editing = matches!(vk, 0x08 | 0x2E | 0x25 | 0x26 | 0x27 | 0x28);
    let h = &mut ctx.habit;
    if !editing || mods & !(LSHIFT | RSHIFT) != 0 {
        *h = Habit::default();
        return;
    }
    if h.vk == vk && h.mods == mods && ev.time.wrapping_sub(h.last) < 1_500 {
        h.n += 1;
    } else {
        *h = Habit { vk, mods, n: 1, last: ev.time, told: false };
    }
    h.last = ev.time;
    let need = match vk {
        0x08 | 0x2E => 10,
        0x25 | 0x27 => 12,
        _ => 15,
    };
    if h.n >= need && !h.told {
        h.told = true;
        crate::coach::habit(vk, mods, h.n);
    }
}

pub fn set_test_keys(on: bool) {
    TEST_KEYS.store(on, Ordering::SeqCst);
}

// ---------------------------------------------------------------- key log
// "Settings → Try a shortcut → Key log": every key Cat Key sees, what it decided and
// what it sent. Off unless the window turns it on; stops by itself after 10 minutes.

static DIAG_ON: AtomicBool = AtomicBool::new(false);
static DIAG_T0: AtomicU32 = AtomicU32::new(0);
static DIAG: Mutex<VecDeque<String>> = Mutex::new(VecDeque::new());
const DIAG_MAX_LINES: usize = 3000;
const DIAG_MAX_MS: u32 = 10 * 60 * 1000;

pub fn diag_set(on: bool) {
    if on {
        if let Ok(mut q) = DIAG.lock() {
            q.clear();
        }
        DIAG_T0.store(unsafe { GetTickCount() }, Ordering::SeqCst);
        diag_line(format!(
            "key log started · Cat Key {} · hook {} · watchdog {}",
            env!("CARGO_PKG_VERSION"),
            if engine_running() { "on" } else { "OFF" },
            if WATCH_ON.load(Ordering::SeqCst) { "on" } else { "off" },
        ));
    } else if DIAG_ON.load(Ordering::SeqCst) {
        diag_line("key log stopped".into());
    }
    DIAG_ON.store(on, Ordering::SeqCst);
}

/// Lines logged since the last call.
pub fn diag_take() -> (bool, Vec<String>) {
    let lines = DIAG.lock().map(|mut q| q.drain(..).collect()).unwrap_or_default();
    (DIAG_ON.load(Ordering::SeqCst), lines)
}

fn diag_on() -> bool {
    if !DIAG_ON.load(Ordering::Relaxed) {
        return false;
    }
    let age = unsafe { GetTickCount() }.wrapping_sub(DIAG_T0.load(Ordering::Relaxed));
    if age > DIAG_MAX_MS {
        diag_set(false);
        return false;
    }
    true
}

fn diag_line(text: String) {
    let t = unsafe { GetTickCount() }.wrapping_sub(DIAG_T0.load(Ordering::Relaxed));
    if let Ok(mut q) = DIAG.lock() {
        if q.len() >= DIAG_MAX_LINES {
            q.pop_front();
        }
        q.push_back(format!("{:>7.3}s  {}", t as f64 / 1000.0, text));
    }
}

fn fmt_outs(outs: &[Out]) -> String {
    let arrow = |d: bool| if d { "↓" } else { "↑" };
    outs.iter()
        .map(|o| match *o {
            Out::Key { vk, down } => format!("{}{}", key_name(vk), arrow(down)),
            Out::Raw { vk, down, .. } => format!("{}{}(again)", key_name(vk), arrow(down)),
            Out::Unicode { down: true, .. } => "text".to_string(),
            Out::Unicode { .. } => String::new(),
            Out::Dummy => "mask".to_string(),
        })
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// The modifiers Windows reports as held right now.
fn held_now() -> String {
    const MODS: [(u8, &str); 8] = [
        (0xA2, "LCtrl"), (0xA3, "RCtrl"), (0xA0, "LShift"), (0xA1, "RShift"),
        (0xA4, "LAlt"), (0xA5, "RAlt"), (0x5B, "LWin"), (0x5C, "RWin"),
    ];
    let held: Vec<&str> = MODS
        .iter()
        .filter(|(vk, _)| unsafe { (GetAsyncKeyState(*vk as i32) as u16) & 0x8000 != 0 })
        .map(|(_, n)| *n)
        .collect();
    if held.is_empty() { "-".into() } else { held.join("+") }
}

// ---------------------------------------------------------------- sender thread

static OUTBOX: Mutex<Vec<Out>> = Mutex::new(Vec::new());
static OUTBOX_READY: Condvar = Condvar::new();
/// Keys queued that haven't gone out yet. Until then Windows' own key state lags
/// behind ours, and a real key must wait its turn behind them.
static OUTSTANDING: AtomicUsize = AtomicUsize::new(0);
/// When the queue last went from empty to busy.
static BUSY_SINCE: AtomicU32 = AtomicU32::new(0);
static LAST_SLOW_LOG: AtomicU32 = AtomicU32::new(0);
static STUCK_LOGGED: AtomicBool = AtomicBool::new(false);

fn enqueue(outs: &[Out]) {
    if outs.is_empty() {
        return;
    }
    if OUTSTANDING.fetch_add(outs.len(), Ordering::SeqCst) == 0 {
        BUSY_SINCE.store(unsafe { GetTickCount() }, Ordering::SeqCst);
    }
    match OUTBOX.lock() {
        Ok(mut q) => q.extend_from_slice(outs),
        Err(p) => p.into_inner().extend_from_slice(outs),
    }
    OUTBOX_READY.notify_one();
}

/// Our keys are still on their way (and not hopelessly stuck).
fn sending() -> bool {
    if OUTSTANDING.load(Ordering::SeqCst) == 0 {
        return false;
    }
    let busy = unsafe { GetTickCount() }.wrapping_sub(BUSY_SINCE.load(Ordering::SeqCst));
    if busy > STUCK_SEND_MS {
        if !STUCK_LOGGED.swap(true, Ordering::SeqCst) {
            crate::log("sending keys is stuck (another program's keyboard hook isn't answering)");
        }
        return false;
    }
    true
}

/// Wait (briefly) until everything queued has gone out.
fn wait_sent(max_ms: u32) {
    let start = unsafe { GetTickCount() };
    while OUTSTANDING.load(Ordering::SeqCst) > 0 && unsafe { GetTickCount() }.wrapping_sub(start) < max_ms {
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
}

fn start_sender() {
    std::thread::Builder::new()
        .name("catkey-sender".into())
        .spawn(|| unsafe { sender_loop() })
        .expect("start key sender thread");
}

unsafe fn sender_loop() {
    SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL);
    crate::win::opt_out_of_power_throttling_for_thread();
    loop {
        let batch: Vec<Out> = {
            let mut q = match OUTBOX.lock() {
                Ok(q) => q,
                Err(p) => p.into_inner(),
            };
            while q.is_empty() {
                q = match OUTBOX_READY.wait(q) {
                    Ok(q) => q,
                    Err(p) => p.into_inner(),
                };
            }
            std::mem::take(&mut *q)
        };
        let started = GetTickCount();
        let result = std::panic::catch_unwind(|| send_outputs(&batch));
        // Count them as gone whatever happened, or real keys would wait forever.
        OUTSTANDING.fetch_sub(batch.len(), Ordering::SeqCst);
        STUCK_LOGGED.store(false, Ordering::SeqCst);
        let Ok((asked, sent, err)) = result else { continue };
        let took = GetTickCount().wrapping_sub(started);
        if sent < asked {
            let last = LAST_SLOW_LOG.load(Ordering::Relaxed);
            if last == 0 || started.wrapping_sub(last) > 60_000 {
                LAST_SLOW_LOG.store(started, Ordering::Relaxed);
                crate::log(&format!("Windows accepted only {sent} of {asked} keys (error {err}); an app running as administrator?"));
            }
        }
        if diag_on() {
            diag_line(format!(
                "   sent {sent}/{asked} in {took} ms{}",
                if sent < asked { format!("  ← Windows refused the rest (error {err})") } else { String::new() }
            ));
        }
        if took > SLOW_SEND_MS {
            let last = LAST_SLOW_LOG.load(Ordering::Relaxed);
            if last == 0 || started.wrapping_sub(last) > 60_000 {
                LAST_SLOW_LOG.store(started, Ordering::Relaxed);
                crate::log(&format!("sending {} keys took {took} ms (another program's keyboard hook is slow)", batch.len()));
            }
        }
    }
}

// ---------------------------------------------------------------- hook thread state

/// True while the keyboard hook is installed and its thread is running.
pub fn engine_running() -> bool {
    HOOK_OK.load(Ordering::SeqCst) && THREAD_ID.load(Ordering::SeqCst) != 0
}
static PENDING: Mutex<Vec<Cmd>> = Mutex::new(Vec::new());
static WATCH_ON: AtomicBool = AtomicBool::new(false);

struct Ctx {
    engine: Engine,
    env: WinEnv,
    hook: HHOOK,
    effects: Sender<Effect>,
    /// (time, vk, flags, scan) of the last event, to ignore an exact duplicate.
    last: (u32, u32, u32, u32),
    watch: Watch,
    /// Real keys held (to count a tracked shortcut once per press, not per repeat).
    track_down: [bool; 256],
    /// The run of one editing key pressed again and again (for the shortcut coach).
    habit: Habit,
    /// Keys whose press training kept from Windows (so their release is kept too).
    cap_down: [bool; 256],
}

#[derive(Default, Clone, Copy)]
struct Habit {
    vk: u8,
    mods: u8,
    n: u32,
    last: u32,
    told: bool,
}

impl Ctx {
    /// Queue what the engine just asked for.
    fn queue_out(&mut self) {
        enqueue(&self.engine.out);
        self.engine.out.clear();
    }

    fn reinstall(&mut self) -> bool {
        let fresh = unsafe { install() };
        if fresh.is_null() {
            return false;
        }
        // A hook Windows already dropped can hand its number on to the new one: never take
        // out the hook we just put in.
        if !self.hook.is_null() && self.hook != fresh {
            unsafe { UnhookWindowsHookEx(self.hook) };
        }
        self.hook = fresh;
        REINSTALLS.fetch_add(1, Ordering::Relaxed);
        HOOK_OK.store(true, Ordering::SeqCst);
        true
    }
}

/// One key event as both the hook and the keyboard (raw input) describe it.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Phys {
    scan: u16,
    ext: bool,
    down: bool,
}

/// What the raw-input watchdog knows.
#[derive(Default)]
struct Watch {
    hwnd: usize,
    /// When the hook last saw a real key.
    hook_seen: u32,
    /// Keys the hook saw go down and hasn't seen come up: (scan, ext, vk).
    held: Vec<(u16, bool, u8)>,
    /// Reported by the keyboard, not seen by the hook yet (with when).
    waiting: Vec<(Phys, u32)>,
    /// Seen by the hook, not reported by the keyboard yet (with when).
    recent: VecDeque<(Phys, u32)>,
    last_reinstall: u32,
    timer_on: bool,
    /// Hook calls when the watchdog last put it in again, and how many times in a row that
    /// brought nothing back.
    calls_at_reinstall: u32,
    silent: u8,
}

impl Watch {
    fn reset(&mut self) {
        self.held.clear();
        self.waiting.clear();
        self.recent.clear();
    }

    /// The hook saw a real key.
    fn hook(&mut self, p: Phys, vk: u8, now: u32) {
        self.hook_seen = now;
        if let Some(i) = self.waiting.iter().position(|w| w.0 == p) {
            self.waiting.remove(i);
        } else {
            if self.recent.len() >= 64 {
                self.recent.pop_front();
            }
            self.recent.push_back((p, now));
        }
        let at = self.held.iter().position(|h| h.0 == p.scan && h.1 == p.ext);
        match (p.down, at) {
            (true, None) => self.held.push((p.scan, p.ext, vk)),
            (false, Some(i)) => {
                self.held.remove(i);
            }
            _ => {}
        }
    }

    /// The keyboard reported a key. True if we now wait to see it in the hook.
    fn raw(&mut self, p: Phys, now: u32) -> bool {
        if let Some(i) = self.recent.iter().position(|r| r.0 == p && now.wrapping_sub(r.1) < WATCH_GRACE_MS) {
            self.recent.remove(i);
            return false;
        }
        // Presses tell us whether the hook is alive; releases matter for keys it holds.
        if p.down || self.held.iter().any(|h| h.0 == p.scan && h.1 == p.ext) {
            if self.waiting.len() >= 64 {
                self.waiting.remove(0);
            }
            self.waiting.push((p, now));
            return true;
        }
        false
    }
}

thread_local! {
    static CTX: RefCell<Option<Ctx>> = const { RefCell::new(None) };
}

#[derive(Default)]
struct WinEnv {
    hwnd: usize,
    pid: u32,
    exe: String,
}

impl Env for WinEnv {
    fn foreground_exe(&mut self) -> &str {
        unsafe {
            let hwnd = GetForegroundWindow();
            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, &mut pid);
            if hwnd as usize != self.hwnd || pid != self.pid {
                self.hwnd = hwnd as usize;
                self.pid = pid;
                self.exe = crate::win::window_exe(hwnd, pid).unwrap_or_default();
            }
        }
        &self.exe
    }

    fn focus(&mut self) -> usize {
        unsafe { GetForegroundWindow() as usize }
    }

    fn typing(&mut self) -> bool {
        // A text box with a blinking cursor (Win32 caret) has the keyboard.
        unsafe {
            let mut gti: GUITHREADINFO = zeroed();
            gti.cbSize = size_of::<GUITHREADINFO>() as u32;
            GetGUIThreadInfo(0, &mut gti) != 0 && !gti.hwndCaret.is_null()
        }
    }

    fn key_down_async(&mut self, vk: u8) -> bool {
        // While our keys are still on their way, Windows' answer is out of date
        // (a held-back Alt hasn't reached it yet): trust our own record instead.
        if OUTSTANDING.load(Ordering::SeqCst) > 0 {
            return true;
        }
        unsafe { (GetAsyncKeyState(vk as i32) as u16) & 0x8000 != 0 }
    }
}

/// Send a command to the hook thread (safe from any thread).
pub fn send(cmd: Cmd) {
    if let Ok(mut q) = PENDING.lock() {
        q.push(cmd);
    }
    let tid = THREAD_ID.load(Ordering::SeqCst);
    if tid != 0 {
        unsafe {
            PostThreadMessageW(tid, WM_CATKEY, 0, 0);
        }
    }
}

pub fn start(compiled: Arc<Compiled>, enabled: bool, effects: Sender<Effect>) {
    start_sender();
    if !spawn_keyboard_thread(compiled, enabled, effects) {
        crate::log("could not start the keyboard thread");
    }
    spawn!(|| {
        // Once, for the log: how long Windows waits for a keyboard hook before skipping it
        // (and, from Windows 7 on, dropping it without a word).
        let t = hooks_timeout_ms();
        crate::log(&format!(
            "keyboard: Windows waits {} for a keyboard hook (LowLevelHooksTimeout){}",
            t.map(|ms| format!("{ms} ms")).unwrap_or_else(|| "its usual time".into()),
            if crate::win::is_elevated() { "; Cat Key runs as administrator" } else { "" }
        ));
    });
}

fn spawn_keyboard_thread(compiled: Arc<Compiled>, enabled: bool, effects: Sender<Effect>) -> bool {
    std::thread::Builder::new()
        .name("catkey-keyboard".into())
        .spawn(move || unsafe { run(compiled, enabled, effects) })
        .is_ok()
}

/// HKCU\Control Panel\Desktop\LowLevelHooksTimeout, when someone set it.
fn hooks_timeout_ms() -> Option<u32> {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RRF_RT_REG_SZ};
    let key = crate::win::wide("Control Panel\\Desktop");
    let name = crate::win::wide("LowLevelHooksTimeout");
    unsafe {
        let mut v: u32 = 0;
        let mut size = 4u32;
        if RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), RRF_RT_REG_DWORD, null_mut(), &mut v as *mut u32 as *mut c_void, &mut size) == 0 {
            return Some(v);
        }
        let mut buf = [0u16; 32];
        let mut size = (buf.len() * 2) as u32;
        if RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), RRF_RT_REG_SZ, null_mut(), buf.as_mut_ptr() as *mut c_void, &mut size) == 0 {
            let n = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
            return String::from_utf16_lossy(&buf[..n]).trim().parse().ok();
        }
    }
    None
}

/// Into the main log, once a minute at most (the hook thread must never wait on the disk
/// for long, and a flapping hook would fill the log).
fn kb_log(text: &str) {
    let now = unsafe { GetTickCount() };
    let last = LAST_KB_LOG.load(Ordering::Relaxed);
    if last != 0 && now.wrapping_sub(last) < 60_000 {
        return;
    }
    LAST_KB_LOG.store(now.max(1), Ordering::Relaxed);
    let text = text.to_string();
    spawn!(move || crate::log(&text));
}

unsafe fn install() -> HHOOK {
    SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_proc), GetModuleHandleW(null_mut()), 0)
}

unsafe fn run(compiled: Arc<Compiled>, enabled: bool, effects: Sender<Effect>) {
    let mut msg: MSG = zeroed();
    // Make sure this thread has a message queue before anyone posts to it.
    PeekMessageW(&mut msg, null_mut(), WM_USER, WM_USER, PM_NOREMOVE);
    SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL);
    crate::win::opt_out_of_power_throttling_for_thread();
    SELF_ELEVATED.store(crate::win::is_elevated(), Ordering::Relaxed);

    let hook = install();
    if hook.is_null() {
        crate::log("could not install the keyboard hook");
    }
    HOOK_OK.store(!hook.is_null(), Ordering::SeqCst);
    let hwnd = create_watch_window();
    CTX.with(|c| {
        *c.borrow_mut() = Some(Ctx {
            engine: Engine::new(compiled, enabled),
            env: WinEnv::default(),
            hook,
            effects,
            last: (0, 0, 0, 0),
            watch: Watch { hwnd: hwnd as usize, ..Watch::default() },
            track_down: [false; 256],
            habit: Habit::default(),
            cap_down: [false; 256],
        })
    });
    THREAD_ID.store(GetCurrentThreadId(), Ordering::SeqCst);
    SetWinEventHook(
        EVENT_SYSTEM_DESKTOPSWITCH,
        EVENT_SYSTEM_DESKTOPSWITCH,
        null_mut(),
        Some(on_desktop_switch),
        0,
        0,
        WINEVENT_OUTOFCONTEXT,
    );
    if hwnd.is_null() {
        SetTimer(null_mut(), 0, REFRESH_MS, None); // thread timer: WM_TIMER with no window
    }
    drain_commands();

    loop {
        WHERE.store(0, Ordering::Relaxed);
        let r = GetMessageW(&mut msg, null_mut(), 0, 0);
        BEAT.store(GetTickCount(), Ordering::Relaxed);
        LAST_MSG.store(msg.message, Ordering::Relaxed);
        if r == 0 || r == -1 {
            break;
        }
        if msg.message == WM_CATKEY {
            WHERE.store(2, Ordering::Relaxed);
            drain_commands();
        } else if msg.message == WM_TIMER && msg.hwnd.is_null() {
            WHERE.store(3, Ordering::Relaxed);
            refresh_hook();
        } else {
            WHERE.store(4, Ordering::Relaxed);
            DispatchMessageW(&msg);
        }
    }
    wait_sent(500);
    let mut again: Option<(Arc<Compiled>, bool, Sender<Effect>)> = None;
    let restart = RESTART.swap(false, Ordering::SeqCst);
    CTX.with(|c| {
        if let Some(ctx) = c.borrow_mut().as_mut() {
            if !ctx.hook.is_null() {
                UnhookWindowsHookEx(ctx.hook);
                ctx.hook = null_mut();
            }
            if restart {
                again = Some((ctx.engine.compiled(), ctx.engine.enabled(), ctx.effects.clone()));
            }
        }
        *c.borrow_mut() = None;
    });
    let me = GetCurrentThreadId();
    let _ = THREAD_ID.compare_exchange(me, 0, Ordering::SeqCst, Ordering::SeqCst);
    if let Some((compiled, enabled, effects)) = again {
        // A fresh thread, a fresh hook, a fresh ear: whatever Windows held against this one
        // stays here.
        RESTARTS.fetch_add(1, Ordering::Relaxed);
        if spawn_keyboard_thread(compiled, enabled, effects) {
            return;
        }
        crate::log("keyboard: couldn't start the keyboard thread over");
    }
    HOOK_OK.store(false, Ordering::SeqCst);
    WATCH_ON.store(false, Ordering::SeqCst);
}

unsafe fn refresh_hook() {
    CTX.with(|c| {
        if let Ok(mut g) = c.try_borrow_mut() {
            if let Some(ctx) = g.as_mut() {
                if !ctx.reinstall() && diag_on() {
                    diag_line(format!("could not re-install the keyboard hook (error {})", GetLastError()));
                }
            }
        }
    });
}

unsafe fn drain_commands() {
    let cmds: Vec<Cmd> = match PENDING.lock() {
        Ok(mut q) => std::mem::take(&mut *q),
        Err(_) => return,
    };
    if cmds.is_empty() {
        return;
    }
    let mut quit = false;
    CTX.with(|c| {
        let Ok(mut g) = c.try_borrow_mut() else { return };
        let Some(ctx) = g.as_mut() else { return };
        for cmd in cmds {
            match cmd {
                Cmd::Config(compiled) => ctx.engine.set_compiled(compiled),
                Cmd::Refresh => {
                    let ok = ctx.reinstall();
                    let ear = ensure_watch(ctx.watch.hwnd as HWND);
                    crate::log(&format!(
                        "keyboard: hook put in again ({}); watchdog {}",
                        if ok { "ok" } else { "failed" },
                        ear
                    ));
                }
                Cmd::Rewatch => {
                    // Expected once, right after the app is built.
                    let hwnd = ctx.watch.hwnd as HWND;
                    let ok = !hwnd.is_null() && (watch_registered(hwnd) || register_watch(hwnd));
                    crate::log(&format!("keyboard: watchdog {}", if ok { "listening" } else { "couldn't listen to the keyboard" }));
                }
                Cmd::Enabled(on) => {
                    ctx.engine.set_enabled(on);
                    ctx.queue_out();
                }
                Cmd::StartRecord => ctx.engine.start_recording(GetTickCount()),
                Cmd::StopRecord => ctx.engine.stop_recording(),
                Cmd::Quit => {
                    ctx.engine.set_enabled(false);
                    ctx.queue_out();
                    quit = true;
                }
            }
        }
    });
    if quit {
        wait_sent(300); // let go of anything we hold before the thread ends
        PostQuitMessage(0);
    }
}

/// Lock screen, UAC prompt, Ctrl+Alt+Del: we won't see the key releases that
/// happen there, so start clean (and let go of anything we were holding).
unsafe extern "system" fn on_desktop_switch(
    _hook: HWINEVENTHOOK,
    _event: u32,
    _hwnd: HWND,
    _obj: i32,
    _child: i32,
    _thread: u32,
    _time: u32,
) {
    CTX.with(|c| {
        if let Ok(mut g) = c.try_borrow_mut() {
            if let Some(ctx) = g.as_mut() {
                ctx.engine.hard_reset();
                ctx.queue_out();
                ctx.watch.reset();
            }
        }
    });
    refresh_hook();
}

unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    HOOK_CALLS.fetch_add(1, Ordering::Relaxed);
    if code == HC_ACTION as i32 && lparam != 0 {
        let kb = &*(lparam as *const KBDLLHOOKSTRUCT);
        if kb.dwExtraInfo == MARK && diag_on() {
            let down = wparam as u32 == WM_KEYDOWN || wparam as u32 == WM_SYSKEYDOWN;
            diag_line(format!("      ↳ ours: {}{}", key_name(kb.vkCode as u8), if down { "↓" } else { "↑" }));
        }
        if kb.dwExtraInfo != MARK && kb.vkCode < 256 {
            let t0 = GetTickCount();
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| handle(kb, wparam)));
            // Windows drops a hook that answers late, without a word: say which key was slow.
            let took = GetTickCount().wrapping_sub(t0);
            if took >= 150 {
                let last = SLOW_HOOK_LOGGED.load(Ordering::Relaxed);
                if last == 0 || t0.wrapping_sub(last) > 60_000 {
                    SLOW_HOOK_LOGGED.store(t0.max(1), Ordering::Relaxed);
                    let vk = kb.vkCode as u8;
                    let down = wparam as u32 == WM_KEYDOWN || wparam as u32 == WM_SYSKEYDOWN;
                    spawn!(move || crate::log(&format!("keyboard: {}{} took {took} ms in Cat Key's hook (Windows may drop a hook that slow)", key_name(vk), if down { "↓" } else { "↑" })));
                }
            }
            match r {
                Ok(true) => return 1,
                Ok(false) => {}
                Err(_) => recover(),
            }
        }
    }
    CallNextHookEx(null_mut(), code, wparam, lparam)
}

/// The Cat Taskbar's Start: the Windows key pressed and let go on its own opens Cat Start
/// instead of Windows' Start (a combo like Win+E still goes to Windows).
pub static WIN_START: AtomicBool = AtomicBool::new(false);
/// The Windows key on its own brings the paw switcher up beside the pointer (it comes before
/// Cat Start: the cat's eye on the taskbar still opens that).
pub static WIN_PAW: AtomicBool = AtomicBool::new(false);
/// When a Windows key was last let go (GetTickCount), whatever came of it.
pub static WIN_UP_AT: AtomicU32 = AtomicU32::new(0);
/// The same, from the keyboard itself (raw input), which hears it even when Windows has
/// quietly stopped calling the hook: a Windows key let go on its own, and one that went
/// with another key. What slipped past the hook to Windows' Start is still known for ours.
pub static RAW_WIN_UP_AT: AtomicU32 = AtomicU32::new(0);
pub static RAW_WIN_COMBO_AT: AtomicU32 = AtomicU32::new(0);
static RAW_WIN_HELD: AtomicBool = AtomicBool::new(false);
static RAW_WIN_ALONE: AtomicBool = AtomicBool::new(false);
/// When a key last took Cat Key's hook long (it's logged, once a minute at most).
static SLOW_HOOK_LOGGED: AtomicU32 = AtomicU32::new(0);

/// Windows still thinks a Windows key is held while it's up (its release was ours, and the
/// one we sent in its place got lost): let it go now. A key typed next would otherwise be
/// Win + that key (Win + S opened Windows' Search).
pub fn unstick_win() {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    if WIN_HELD.load(Ordering::SeqCst) {
        return;
    }
    let mut outs: Vec<Out> = Vec::new();
    for vk in [0x5Bu8, 0x5C] {
        if unsafe { GetAsyncKeyState(vk as i32) } as u16 & 0x8000 != 0 {
            if outs.is_empty() {
                outs.push(Out::Dummy);
            }
            outs.push(Out::Raw { vk, scan: vk as u16, extended: true, down: false });
        }
    }
    if !outs.is_empty() {
        enqueue(&outs);
        kb_log("keyboard: Windows still had the Windows key down after it was let go; let it go");
    }
}
/// The Cat Taskbar's Windows key + 1, 2 … 0: its apps in order (Windows' own taskbar is
/// hidden, so its Win+number would open what's pinned there instead).
pub static WIN_NUMBERS: AtomicBool = AtomicBool::new(false);
static WIN_HELD: AtomicBool = AtomicBool::new(false);
/// The Windows key's press, held back from Windows (it's the paw switcher's or Cat Start's key):
/// 0, or 1 + (vk | scan << 8 | extended << 24). Windows only ever hears of it if another key
/// comes while it's held (it goes first then, so Win+E and the rest work); a press on its own
/// never reaches Windows at all, so its Start can't open, however slow a moment is.
static WIN_BACK: AtomicU32 = AtomicU32::new(0);
/// The held-back press went out after all (a combo): its release goes to Windows too.
static WIN_REPLAYED: AtomicBool = AtomicBool::new(false);
/// Win+L while the press was held back: Cat Key locks the PC itself (Windows won't lock for a
/// Windows key that was typed), and keeps L's release.
static WIN_L_ATE: AtomicBool = AtomicBool::new(false);
static WIN_ALONE: AtomicBool = AtomicBool::new(false);
/// When the Windows key was last let go on its own and opened Cat Start (GetTickCount).
pub static LONE_WIN_AT: AtomicU32 = AtomicU32::new(0);
/// When the Windows key last went with another key (Win+S, Win+E…).
pub static WIN_COMBO_AT: AtomicU32 = AtomicU32::new(0);
/// A Win+number was ours: the Windows key's release mustn't open Start.
static WIN_ATE: AtomicBool = AtomicBool::new(false);
/// Which number keys went down with the Windows key (their releases are ours too).
static WIN_DIGITS: std::sync::atomic::AtomicU16 = std::sync::atomic::AtomicU16::new(0);

unsafe fn handle(kb: &KBDLLHOOKSTRUCT, wparam: WPARAM) -> bool {
    CTX.with(|c| {
        let Ok(mut g) = c.try_borrow_mut() else { return false };
        let Some(ctx) = g.as_mut() else { return false };
        let key = (kb.time, kb.vkCode, kb.flags, kb.scanCode);
        if key == ctx.last {
            return false; // the same event twice (hook refresh race): handled already
        }
        ctx.last = key;
        let down = wparam as u32 == WM_KEYDOWN || wparam as u32 == WM_SYSKEYDOWN;
        let really_injected = kb.flags & LLKHF_INJECTED != 0 && kb.dwExtraInfo != PERSON;
        let ev = KeyEvent {
            vk: kb.vkCode as u8,
            scan: kb.scanCode as u16,
            down,
            extended: kb.flags & LLKHF_EXTENDED != 0,
            time: kb.time,
            injected: really_injected && !TEST_KEYS.load(Ordering::Relaxed),
        };
        if !really_injected && kb.scanCode & 0x200 == 0 && kb.scanCode != 0 {
            let p = Phys { scan: (kb.scanCode & 0xFF) as u16, ext: ev.extended, down };
            ctx.watch.hook(p, ev.vk, GetTickCount());
        }
        let logging = diag_on();
        if !really_injected {
            let vk = ev.vk as usize;
            if !ev.down && ctx.cap_down[vk] {
                ctx.cap_down[vk] = false;
                if !ctx.engine.is_recording() {
                    return true; // its press never reached Windows: neither does its release
                }
            } else if ev.down && CAPTURE.load(Ordering::Relaxed) && own_window_in_front() {
                ctx.cap_down[vk] = true;
                if !ctx.engine.is_recording() {
                    if logging {
                        diag_line(format!("{}↓  kept for the trainer", key_name(ev.vk)));
                    }
                    return true;
                }
            }
        }
        // The paw switcher's own key (Ctrl+Space, say): it comes up beside the pointer.
        if !really_injected && crate::switcher::summon_key(ev.vk, ev.down, || {
            use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
            let mut bits = 0u8;
            for (i, vk) in [0xA2, 0xA3, 0xA0, 0xA1, 0xA4, 0xA5, 0x5B, 0x5C].into_iter().enumerate() {
                if GetAsyncKeyState(vk) as u16 & 0x8000 != 0 {
                    bits |= 1 << i;
                }
            }
            bits
        }) {
            // Alt or the Windows key held: Windows saw it go down and, with this key gone, would
            // take its release as on its own (the menu bar, or Start). The unassigned key first.
            if ev.down {
                use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
                if [0xA4, 0xA5, 0x5B, 0x5C].iter().any(|&vk| GetAsyncKeyState(vk) as u16 & 0x8000 != 0) {
                    crate::win::tap_key(DUMMY_VK as u16, false);
                }
            }
            if logging {
                diag_line(format!("{}{}  from keyboard  → the paw switcher's own key", key_name(ev.vk), if ev.down { "↓" } else { "↑" }));
            }
            return true;
        }
        // The app switcher open under the pointer: a number key goes to its app.
        if !really_injected && crate::switcher::keys_busy() {
            use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
            let held = |vk: i32| GetAsyncKeyState(vk) as u16 & 0x8000 != 0;
            let mods = held(0x10) || held(0x11) || held(0x12) || held(0x5B) || held(0x5C);
            if crate::switcher::number_key(ev.vk, ev.down, mods) {
                return true;
            }
        }
        // Volume keys while the island is on screen: the island changes the volume and shows
        // it, and Windows never sees the key (so its own volume box doesn't show as well).
        // (Keyboard software, a knob or a headset's app often types these keys itself: those
        // count too. Only Cat Key's own keys, marked, never reach this point.)
        if matches!(ev.vk, 0xAD..=0xAF) && crate::island::volume_here() {
            if ev.down {
                crate::island::volume_key(ev.vk);
            }
            if logging {
                diag_line(format!("{}{}  from keyboard  → the island shows the volume", key_name(ev.vk), if ev.down { "↓" } else { "↑" }));
            }
            return true;
        }
        // Alt+Tab: Cat Key's own row of apps takes Tab (and, while it's up, the arrows, Esc
        // and Alt's release).
        let mut alt_up = false;
        if !ev.injected {
            use catkey_core::keys::bit::*;
            let m = ctx.engine.held_mods();
            match crate::alttab::key(ev.vk, ev.down, m & (LALT | RALT) != 0, m & (LSHIFT | RSHIFT) != 0, m & (LCTRL | RCTRL | LWIN | RWIN) != 0) {
                crate::alttab::Take::Swallow => {
                    if logging {
                        diag_line(format!("{}{}  from keyboard  → Cat Key's Alt+Tab row", key_name(ev.vk), if ev.down { "↓" } else { "↑" }));
                    }
                    return true;
                }
                crate::alttab::Take::AltUp => alt_up = true,
                crate::alttab::Take::Pass => {}
            }
        }
        let held = if logging { held_now() } else { String::new() };
        let mut swallow = ctx.engine.handle(ev, &mut ctx.env);
        // Alt let go after the row took its Tab: Windows saw Alt go down and nothing else, and
        // would open the window's menu bar. The unassigned key goes first, as with a lone
        // Windows key.
        let mut alt_out: Vec<Out> = Vec::new();
        if alt_up && !swallow && ctx.engine.out.is_empty() {
            swallow = true;
            alt_out.push(Out::Dummy);
            alt_out.push(Out::Raw { vk: ev.vk, scan: ev.scan, extended: ev.extended, down: false });
        }
        if !really_injected {
            let fresh = ev.down && !ctx.track_down[ev.vk as usize];
            count_tracked(ctx, &ev);
            coach_keys(ctx, &ev, fresh);
        }
        // A lone Windows key: tap the unassigned key while it's still held (so Windows doesn't
        // open its Start), let it go, and open Cat Start.
        let mut lone_win: Vec<Out> = Vec::new();
        if !really_injected {
            if ev.vk == 0x5B || ev.vk == 0x5C {
                if ev.down {
                    // A held key repeats several times a second. A press that comes more than
                    // a second after the last one is a new press, even if we never saw the
                    // key let go (it was let go on the lock screen, or over a window that
                    // runs as administrator while Cat Key doesn't).
                    static WIN_SEEN: AtomicU32 = AtomicU32::new(0);
                    let now = GetTickCount();
                    let stale = now.wrapping_sub(WIN_SEEN.swap(now, Ordering::SeqCst)) > 1200;
                    if !WIN_HELD.swap(true, Ordering::SeqCst) || stale {
                        WIN_ALONE.store(true, Ordering::SeqCst);
                        WIN_ATE.store(false, Ordering::SeqCst);
                        WIN_REPLAYED.store(false, Ordering::SeqCst);
                        WIN_BACK.store(0, Ordering::SeqCst);
                        if (WIN_START.load(Ordering::SeqCst) || WIN_PAW.load(Ordering::SeqCst)) && !swallow && ctx.engine.out.is_empty() {
                            // Cat Key's own key: Windows doesn't hear of it yet (see WIN_BACK).
                            WIN_BACK.store(1 + (ev.vk as u32 | (ev.scan as u32 & 0xFFFF) << 8 | (ev.extended as u32) << 24), Ordering::SeqCst);
                            swallow = true;
                        } else if WIN_NUMBERS.load(Ordering::SeqCst) && !swallow {
                            // Tap the unassigned key right away, while the Windows key is
                            // down: Windows never takes it as pressed on its own, so its Start
                            // can't open. Combos like Win+E still work.
                            lone_win.push(Out::Dummy);
                        }
                    } else if WIN_BACK.load(Ordering::SeqCst) != 0 {
                        swallow = true; // its repeats, held back with it
                    }
                } else {
                    WIN_HELD.store(false, Ordering::SeqCst);
                    WIN_UP_AT.store(GetTickCount().max(1), Ordering::SeqCst);
                    let ate = WIN_ATE.swap(false, Ordering::SeqCst);
                    let paw = WIN_PAW.load(Ordering::SeqCst);
                    let back = WIN_BACK.swap(0, Ordering::SeqCst) != 0;
                    let replayed = WIN_REPLAYED.swap(false, Ordering::SeqCst);
                    if back && !replayed {
                        // Windows never heard it go down: nor does it hear it come up.
                        swallow = true;
                    }
                    if WIN_ALONE.swap(false, Ordering::SeqCst) && (paw || WIN_START.load(Ordering::SeqCst)) && !swallow_was(back, replayed, swallow) {
                        if !back {
                            swallow = true;
                            lone_win.push(Out::Dummy);
                            lone_win.push(Out::Raw { vk: ev.vk, scan: ev.scan, extended: ev.extended, down: false });
                        }
                        LONE_WIN_AT.store(GetTickCount().max(1), Ordering::SeqCst);
                        if paw {
                            crate::switcher::from_win_key();
                        } else {
                            crate::catstart::from_win_key();
                        }
                    } else if ate && !swallow && !back {
                        // Only our Win+number went with it: no Start either.
                        swallow = true;
                        lone_win.push(Out::Dummy);
                        lone_win.push(Out::Raw { vk: ev.vk, scan: ev.scan, extended: ev.extended, down: false });
                    }
                }
            } else if (0x30..=0x39).contains(&ev.vk) && WIN_NUMBERS.load(Ordering::SeqCst) && !swallow && ctx.engine.out.is_empty() {
                let bit = 1u16 << (ev.vk - 0x30);
                if ev.down && WIN_HELD.load(Ordering::SeqCst) {
                    WIN_ALONE.store(false, Ordering::SeqCst);
                    WIN_ATE.store(true, Ordering::SeqCst);
                    swallow = true;
                    if WIN_DIGITS.fetch_or(bit, Ordering::SeqCst) & bit == 0 {
                        // 1 is the first app … 9 the ninth, 0 the tenth.
                        let n = if ev.vk == 0x30 { 9 } else { (ev.vk - 0x31) as usize };
                        crate::appdock::win_number(n);
                    }
                } else if !ev.down && WIN_DIGITS.fetch_and(!bit, Ordering::SeqCst) & bit != 0 {
                    swallow = true;
                }
            } else if ev.down {
                WIN_ALONE.store(false, Ordering::SeqCst);
                if WIN_HELD.load(Ordering::SeqCst) {
                    WIN_COMBO_AT.store(GetTickCount().max(1), Ordering::SeqCst);
                }
            }
            // Another key with the held-back Windows key: Windows hears the Windows key first,
            // then this key (both from here, in that order), and from then on it's an ordinary
            // combo. Win+L: Cat Key locks the PC itself.
            let back = WIN_BACK.load(Ordering::SeqCst);
            if ev.vk != 0x5B && ev.vk != 0x5C && back != 0 && !WIN_REPLAYED.load(Ordering::SeqCst) {
                if ev.down && ev.vk == 0x4C && !swallow {
                    swallow = true;
                    WIN_ATE.store(true, Ordering::SeqCst);
                    WIN_L_ATE.store(true, Ordering::SeqCst);
                    spawn!(|| unsafe {
                        windows_sys::Win32::System::Shutdown::LockWorkStation();
                    });
                } else if !ev.down && ev.vk == 0x4C && WIN_L_ATE.swap(false, Ordering::SeqCst) {
                    swallow = true;
                } else if ev.down && !swallow {
                    WIN_REPLAYED.store(true, Ordering::SeqCst);
                    let b = back - 1;
                    lone_win.push(Out::Raw { vk: (b & 0xFF) as u8, scan: ((b >> 8) & 0xFFFF) as u16, extended: (b >> 24) & 1 == 1, down: true });
                    lone_win.push(Out::Raw { vk: ev.vk, scan: ev.scan, extended: ev.extended, down: true });
                    swallow = true;
                }
            }
        }
        let mut deferred = false;
        let mut sends: Vec<Out> = Vec::new();
        if !swallow && !ev.injected && sending() {
            deferred = true;
            // A real key arrived while our keys are still on their way: send it after
            // them, so it can't overtake (e.g. land before the Ctrl we are releasing).
            // Keys from other programs keep their own markers, so those always pass.
            sends.push(Out::Raw { vk: ev.vk, scan: ev.scan, extended: ev.extended, down: ev.down });
            swallow = true;
        }
        sends.extend_from_slice(&ctx.engine.out);
        ctx.engine.out.clear();
        sends.extend(lone_win);
        sends.extend(alt_out);
        enqueue(&sends);
        if logging {
            let src = if really_injected {
                format!("typed by another program (tag {:#x}){}", kb.dwExtraInfo, if ev.injected { "" } else { " · test mode" })
            } else {
                "keyboard".to_string()
            };
            let app = ctx.env.foreground_exe().to_string();
            let what = if deferred { "held back (keys still going out)" } else if swallow { "swallowed" } else { "passed" };
            let sends = fmt_outs(&sends[if deferred { 1 } else { 0 }..]);
            diag_line(format!(
                "{}{}  from {}  held: {}  → {}{}  [{}]",
                key_name(ev.vk),
                if ev.down { "↓" } else { "↑" },
                src,
                held,
                what,
                if sends.is_empty() { String::new() } else { format!("  then send: {sends}") },
                if app.is_empty() { "?" } else { app.as_str() },
            ));
        }
        for e in ctx.engine.effects.drain(..) {
            let _ = ctx.effects.send(e);
        }
        swallow
    })
}

/// The lone Windows key's release: a release we keep from Windows doesn't stop it counting as
/// Cat Key's own lone press (held back and never replayed).
fn swallow_was(back: bool, replayed: bool, swallow: bool) -> bool {
    if back && !replayed {
        false
    } else {
        swallow
    }
}

/// A bug in the engine must never leave keys stuck: reset and carry on.
unsafe fn recover() {
    crate::log("keyboard engine panicked; state reset");
    CTX.with(|c| {
        if let Ok(mut g) = c.try_borrow_mut() {
            if let Some(ctx) = g.as_mut() {
                ctx.engine.hard_reset();
                ctx.queue_out();
                ctx.watch.reset();
            }
        }
    });
}

// ---------------------------------------------------------------- watchdog

unsafe fn create_watch_window() -> HWND {
    let class = crate::win::wide("CatKeyWatchdog");
    let hinst = GetModuleHandleW(null());
    let mut wc: WNDCLASSW = zeroed();
    wc.lpfnWndProc = Some(watch_proc);
    wc.hInstance = hinst;
    wc.lpszClassName = class.as_ptr();
    RegisterClassW(&wc);
    let hwnd = CreateWindowExW(0, class.as_ptr(), null(), 0, 0, 0, 0, 0, HWND_MESSAGE, null_mut(), hinst, null());
    if hwnd.is_null() {
        crate::log(&format!("watchdog window failed (error {})", GetLastError()));
        return hwnd;
    }
    SetTimer(hwnd, TIMER_REFRESH, REFRESH_MS, None);
    if !register_watch(hwnd) {
        crate::log(&format!("watchdog couldn't listen to the keyboard (error {})", GetLastError()));
    }
    hwnd
}

/// The keyboard, straight from the keyboard (raw input), to the watchdog window, even when
/// another app has the focus.
unsafe fn register_watch(hwnd: HWND) -> bool {
    let rid = RAWINPUTDEVICE { usUsagePage: 0x01, usUsage: 0x06, dwFlags: RIDEV_INPUTSINK, hwndTarget: hwnd };
    let ok = RegisterRawInputDevices(&rid, 1, size_of::<RAWINPUTDEVICE>() as u32) != 0;
    WATCH_ON.store(ok, Ordering::SeqCst);
    ok
}

/// Is the raw keyboard still the watchdog's? (A program has one listener per kind of
/// device: whoever registered last has it.)
unsafe fn watch_registered(hwnd: HWND) -> bool {
    let mut n: u32 = 0;
    let one = size_of::<RAWINPUTDEVICE>() as u32;
    GetRegisteredRawInputDevices(null_mut(), &mut n, one);
    if n == 0 {
        return false;
    }
    let mut list: Vec<RAWINPUTDEVICE> = vec![zeroed(); n as usize];
    let got = GetRegisteredRawInputDevices(list.as_mut_ptr(), &mut n, one);
    if got == u32::MAX {
        return false;
    }
    list.truncate(got as usize);
    list.iter().any(|d| d.usUsagePage == 0x01 && d.usUsage == 0x06 && d.hwndTarget == hwnd && d.dwFlags & RIDEV_INPUTSINK != 0)
}

/// Make sure the watchdog hears the keyboard; says how it went, for the log.
unsafe fn ensure_watch(hwnd: HWND) -> &'static str {
    if hwnd.is_null() {
        return "has no window";
    }
    if watch_registered(hwnd) {
        WATCH_ON.store(true, Ordering::SeqCst);
        return "listening";
    }
    if register_watch(hwnd) {
        "listening again (something else in Cat Key had taken the keyboard)"
    } else {
        "couldn't listen to the keyboard"
    }
}

unsafe extern "system" fn watch_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_INPUT => on_raw_input(lparam),
        WM_TIMER => {
            match wparam {
                TIMER_REFRESH => {
                    refresh_hook();
                    let ear = ensure_watch(hwnd);
                    if ear.starts_with("listening again") || ear.starts_with("couldn't") {
                        kb_log(&format!("keyboard: watchdog {ear}"));
                    }
                }
                TIMER_WATCH => watch_check(),
                _ => {}
            }
            return 0;
        }
        _ => {}
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

unsafe fn on_raw_input(lparam: LPARAM) {
    let mut ri: RAWINPUT = zeroed();
    let mut size = size_of::<RAWINPUT>() as u32;
    let got = GetRawInputData(
        lparam as HRAWINPUT,
        RID_INPUT,
        &mut ri as *mut RAWINPUT as *mut c_void,
        &mut size,
        size_of::<RAWINPUTHEADER>() as u32,
    );
    if got == u32::MAX || got == 0 || ri.header.dwType != RIM_TYPEKEYBOARD {
        return;
    }
    // Keys typed by programs have no keyboard behind them.
    if ri.header.hDevice.is_null() {
        return;
    }
    let kb = ri.data.keyboard;
    let flags = kb.Flags as u32;
    if flags & RI_KEY_E1 != 0 || kb.MakeCode == 0 || kb.MakeCode >= 0x80 || kb.VKey == 0xFF {
        return;
    }
    let ext = flags & RI_KEY_E0 != 0;
    if ext && (kb.MakeCode == 0x2A || kb.MakeCode == 0x36) {
        return; // "fake Shift" around arrow keys
    }
    let p = Phys { scan: kb.MakeCode, ext, down: flags & RI_KEY_BREAK == 0 };
    let now = GetTickCount();
    if ext && (kb.MakeCode == 0x5B || kb.MakeCode == 0x5C) {
        if p.down {
            if !RAW_WIN_HELD.swap(true, Ordering::SeqCst) {
                RAW_WIN_ALONE.store(true, Ordering::SeqCst);
            }
        } else {
            RAW_WIN_HELD.store(false, Ordering::SeqCst);
            if RAW_WIN_ALONE.swap(false, Ordering::SeqCst) {
                RAW_WIN_UP_AT.store(now.max(1), Ordering::SeqCst);
            }
        }
    } else if p.down && RAW_WIN_HELD.load(Ordering::SeqCst) {
        RAW_WIN_ALONE.store(false, Ordering::SeqCst);
        RAW_WIN_COMBO_AT.store(now.max(1), Ordering::SeqCst);
    }
    CTX.with(|c| {
        let Ok(mut g) = c.try_borrow_mut() else { return };
        let Some(ctx) = g.as_mut() else { return };
        if ctx.watch.raw(p, now) && !ctx.watch.timer_on {
            ctx.watch.timer_on = true;
            SetTimer(ctx.watch.hwnd as HWND, TIMER_WATCH, 400, None);
        }
    });
}

/// The app in front runs as administrator.
unsafe fn foreground_elevated() -> bool {
    let fg = GetForegroundWindow();
    if fg.is_null() {
        return false;
    }
    let mut pid = 0u32;
    GetWindowThreadProcessId(fg, &mut pid);
    crate::win::process_elevated(pid) == Some(true)
}

/// Keys the keyboard reported that the hook still hasn't seen.
unsafe fn watch_check() {
    let now = GetTickCount();
    CTX.with(|c| {
        let Ok(mut g) = c.try_borrow_mut() else { return };
        let Some(ctx) = g.as_mut() else { return };
        let mut missed_press = false;
        let mut missed_release: Vec<(u8, Phys)> = Vec::new();
        let mut missed_scan: u16 = 0;
        let hook_seen = ctx.watch.hook_seen;
        let mut held = std::mem::take(&mut ctx.watch.held);
        ctx.watch.waiting.retain(|(p, at)| {
            if now.wrapping_sub(*at) < if p.down { PRESS_GRACE_MS } else { WATCH_GRACE_MS } {
                return true;
            }
            if p.down {
                // The hook saw nothing at all since: it is gone, not just slow.
                if (hook_seen.wrapping_sub(*at) as i32) < -100 {
                    missed_press = true;
                    missed_scan = p.scan;
                }
            } else if let Some(i) = held.iter().position(|h| h.0 == p.scan && h.1 == p.ext) {
                missed_release.push((held[i].2, *p));
                held.remove(i);
            }
            false
        });
        ctx.watch.held = held;
        let logging = diag_on();
        for (vk, _) in &missed_release {
            if ctx.engine.missed_release(*vk) {
                WATCH_FIXES.fetch_add(1, Ordering::SeqCst);
                if logging {
                    let fix = fmt_outs(&ctx.engine.out);
                    diag_line(format!(
                        "watchdog: the keyboard released {} but the hook never saw it → finished that press{}",
                        key_name(*vk),
                        if fix.is_empty() { String::new() } else { format!(" (send: {fix})") }
                    ));
                }
                ctx.queue_out();
            }
        }
        // Typing into an app that runs as administrator while Cat Key doesn't: Windows keeps
        // those keys from every hook that isn't (the keyboard itself still reports them).
        // Nothing is wrong with the hook then, so leave it be.
        let admin_app = (missed_press || !missed_release.is_empty())
            && !SELF_ELEVATED.load(Ordering::Relaxed)
            && foreground_elevated();
        if (missed_press || !missed_release.is_empty()) && !admin_app && now.wrapping_sub(ctx.watch.last_reinstall) > 1_000 {
            let calls = HOOK_CALLS.load(Ordering::Relaxed);
            // Put in again last time, and not one key since: this thread is the problem.
            if missed_press && ctx.watch.last_reinstall != 0 && calls == ctx.watch.calls_at_reinstall {
                ctx.watch.silent = ctx.watch.silent.saturating_add(1);
            } else {
                ctx.watch.silent = 0;
            }
            ctx.watch.last_reinstall = now.max(1);
            let restarted = LAST_RESTART.load(Ordering::Relaxed);
            if ctx.watch.silent >= 2 && (restarted == 0 || now.wrapping_sub(restarted) > 60_000) {
                LAST_RESTART.store(now.max(1), Ordering::Relaxed);
                kb_log(&format!("keyboard: Windows stopped calling the hook and putting it back didn't help; starting the keyboard thread over ({})", pulse()));
                if logging {
                    diag_line("watchdog: the hook stayed deaf → starting the keyboard thread over".into());
                }
                ctx.engine.hard_reset();
                ctx.queue_out();
                ctx.watch.reset();
                RESTART.store(true, Ordering::SeqCst);
                PostQuitMessage(0);
                return;
            }
            if ctx.reinstall() {
                WATCH_REINSTALLS.fetch_add(1, Ordering::SeqCst);
                ctx.watch.calls_at_reinstall = HOOK_CALLS.load(Ordering::Relaxed);
                // Which key, and over which app: what the misses have in common shows why.
                let over = ctx.env.foreground_exe().to_string();
                kb_log(&format!(
                    "keyboard: Windows stopped calling the hook (missed a key {}{}, over {}); put it back at once",
                    if missed_press { "press" } else { "release" },
                    if missed_press { format!(", key at 0x{missed_scan:02X}") } else { String::new() },
                    if over.is_empty() { "no window" } else { &over }
                ));
                if logging {
                    diag_line("watchdog: the hook was missing keys → installed it again".into());
                }
            }
        }
        if ctx.watch.waiting.is_empty() {
            ctx.watch.timer_on = false;
            KillTimer(ctx.watch.hwnd as HWND, TIMER_WATCH);
        }
    });
}

// ---------------------------------------------------------------- sending

fn is_extended(vk: u8) -> bool {
    matches!(
        vk,
        0x03 | 0x21..=0x28 | 0x2C | 0x2D | 0x2E | 0x5B | 0x5C | 0x5D | 0x6F | 0x90 | 0xA3 | 0xA5 | 0xA6..=0xB7
    )
}

unsafe fn key_input(vk: u8, scan: Option<u16>, extended: Option<bool>, down: bool) -> INPUT {
    let sc = scan.unwrap_or_else(|| MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC_EX) as u16);
    let ext = extended.unwrap_or_else(|| (sc & 0xFF00) == 0xE000 || is_extended(vk));
    let mut flags = if down { 0 } else { KEYEVENTF_KEYUP };
    if ext {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT { wVk: vk as u16, wScan: sc & 0xFF, dwFlags: flags, time: 0, dwExtraInfo: MARK },
        },
    }
}

/// Returns (events asked, events Windows accepted, last error).
unsafe fn send_outputs(outs: &[Out]) -> (u32, u32, u32) {
    if outs.is_empty() {
        return (0, 0, 0);
    }
    let mut buf: Vec<INPUT> = Vec::with_capacity(outs.len() + 2);
    for o in outs {
        match *o {
            Out::Key { vk, down } => buf.push(key_input(vk, None, None, down)),
            Out::Raw { vk, scan, extended, down } => buf.push(key_input(vk, Some(scan), Some(extended), down)),
            Out::Unicode { unit, down } => buf.push(INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: 0,
                        wScan: unit,
                        dwFlags: KEYEVENTF_UNICODE | if down { 0 } else { KEYEVENTF_KEYUP },
                        time: 0,
                        dwExtraInfo: MARK,
                    },
                },
            }),
            Out::Dummy => {
                buf.push(key_input(DUMMY_VK, Some(0), Some(false), true));
                buf.push(key_input(DUMMY_VK, Some(0), Some(false), false));
            }
        }
    }
    let asked = buf.len() as u32;
    let sent = SendInput(asked, buf.as_ptr(), size_of::<INPUT>() as i32);
    let err = if sent < asked { GetLastError() } else { 0 };
    (asked, sent, err)
}
