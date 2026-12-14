//! Cat Key's own tray: while the Cat Taskbar has the taskbar's place, the little icons apps
//! keep in the tray (chat apps, cloud drives, game launchers…) show on the Cat Taskbar
//! itself, and its ^ opens the rest, so Windows' taskbar never has to come back for them.
//!
//! How: an app puts its icon in the tray by sending it to the first window called
//! "Shell_TrayWnd". Cat Key opens one of those (invisible, at the top), keeps a copy of each
//! icon, and passes every message straight on to Windows' own taskbar, so Windows has all
//! of them too and nothing is lost when Cat Key goes. A click on an icon is sent to its
//! app the way Windows' taskbar sends it. No code goes into Explorer or any other app.
//!
//! The same thread watches for Windows' taskbar coming up and sends it away at once.

use serde::Serialize;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::Mutex;

/// One tray icon, for the page.
#[derive(Serialize, Clone, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TrayIcon {
    pub key: String,
    pub tip: String,
    /// PNG data URL.
    pub icon: Option<String>,
    /// The app's program (file name, lower case).
    pub exe: String,
    /// Windows shows this one on the taskbar itself (rather than behind the ^).
    pub shown: bool,
}

#[derive(Clone, Debug)]
#[cfg_attr(not(windows), allow(dead_code))]
struct Item {
    key: String,
    hwnd: isize,
    uid: u32,
    callback: u32,
    version: u32,
    tip: String,
    icon: Option<String>,
    icon_handle: u32,
    hidden: bool,
    exe: String,
}

/// The tray thread is running.
static RUN: AtomicBool = AtomicBool::new(false);
/// It should be.
static WANT: AtomicBool = AtomicBool::new(false);
/// Cat Key's tray window (0: none).
static HOST: AtomicIsize = AtomicIsize::new(0);
/// The icons changed since the page last heard.
static DIRTY: AtomicBool = AtomicBool::new(false);
static ITEMS: Mutex<Vec<Item>> = Mutex::new(Vec::new());

/// Open Cat Key's tray (and watch for Windows' taskbar coming up).
pub fn start() {
    if !cfg!(windows) || !crate::appdock::settings().tray {
        return;
    }
    WANT.store(true, Ordering::SeqCst);
    if RUN.swap(true, Ordering::SeqCst) {
        return;
    }
    #[cfg(windows)]
    std::thread::Builder::new()
        .name("catkey-tray".into())
        .spawn(|| {
            unsafe { imp::run() };
            RUN.store(false, Ordering::SeqCst);
        })
        .ok();
}

/// Close it: Windows' taskbar gets every icon straight away again (it had them all along).
pub fn stop() {
    WANT.store(false, Ordering::SeqCst);
    #[cfg(windows)]
    unsafe {
        imp::close();
    }
    ITEMS.lock().unwrap().clear();
    DIRTY.store(true, Ordering::SeqCst);
}

/// Cat Key's tray is up (so the ^ opens it rather than Windows' taskbar).
pub fn active() -> bool {
    HOST.load(Ordering::SeqCst) != 0
}

/// Explorer started again: be first in line again, and ask the apps for their icons.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn explorer_restarted() {
    #[cfg(windows)]
    spawn!(|| {
        std::thread::sleep(std::time::Duration::from_millis(1500));
        unsafe { imp::after_explorer() };
    });
}

/// Whether the icons changed since the last call.
pub fn take_dirty() -> bool {
    DIRTY.swap(false, Ordering::SeqCst)
}

/// The icons, in the order they arrived.
pub fn list() -> Vec<TrayIcon> {
    #[cfg(windows)]
    let shown = imp::promoted();
    let items = ITEMS.lock().unwrap();
    items
        .iter()
        .filter(|i| !i.hidden && (i.icon.is_some() || !i.tip.is_empty()))
        .map(|i| TrayIcon {
            key: i.key.clone(),
            tip: i.tip.clone(),
            icon: i.icon.clone(),
            exe: i.exe.clone(),
            #[cfg(windows)]
            shown: shown.get(&i.exe).copied().unwrap_or(false),
            #[cfg(not(windows))]
            shown: false,
        })
        .collect()
}

/// A click on an icon: "left", "right" or "double".
pub fn click(key: &str, what: &str) -> Result<(), String> {
    let it = ITEMS.lock().unwrap().iter().find(|i| i.key == key).cloned().ok_or("That icon has gone.")?;
    #[cfg(windows)]
    unsafe {
        imp::send_click(&it, what)
    }
    #[cfg(not(windows))]
    {
        let _ = (it, what);
        Err("Windows only.".into())
    }
}

/// Where the Cat Taskbar is (physical pixels), so apps asking where "the taskbar" is get it.
pub fn set_rect(l: i32, t: i32, r: i32, b: i32) {
    #[cfg(windows)]
    unsafe {
        imp::set_rect(l, t, r, b);
    }
    #[cfg(not(windows))]
    let _ = (l, t, r, b);
}

#[cfg(windows)]
mod imp {
    use super::{Item, DIRTY, HOST, ITEMS, WANT};
    use std::collections::HashMap;
    use std::ptr::{null, null_mut};
    use std::sync::atomic::Ordering;
    use std::sync::Mutex;
    use std::time::Instant;
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
    use windows_sys::Win32::System::DataExchange::COPYDATASTRUCT;
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::System::Registry::{RegCloseKey, RegEnumKeyExW, RegGetValueW, RegOpenKeyExW, HKEY, HKEY_CURRENT_USER, KEY_READ, RRF_RT_REG_DWORD, RRF_RT_REG_SZ};
    use windows_sys::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    const SIGNATURE: u32 = 0x3475_3423;
    const NIM_ADD: u32 = 0;
    const NIM_MODIFY: u32 = 1;
    const NIM_DELETE: u32 = 2;
    const NIM_SETVERSION: u32 = 4;
    const NIF_MESSAGE: u32 = 0x1;
    const NIF_ICON: u32 = 0x2;
    const NIF_TIP: u32 = 0x4;
    const NIF_STATE: u32 = 0x8;
    const NIF_GUID: u32 = 0x20;
    const NIS_HIDDEN: u32 = 0x1;
    /// Ours: look for Explorer's windows again (it restarted).
    const WM_REHOOK: u32 = WM_APP + 0x51;

    /// What an app sends: Windows' notify-icon data, with its handles as 32-bit numbers.
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Nid {
        cb: u32,
        hwnd: u32,
        uid: u32,
        flags: u32,
        callback: u32,
        hicon: u32,
        tip: [u16; 128],
        state: u32,
        state_mask: u32,
        info: [u16; 256],
        version: u32,
        info_title: [u16; 64],
        info_flags: u32,
        guid: [u8; 16],
        balloon: u32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct TrayData {
        signature: u32,
        message: u32,
        nid: Nid,
    }

    static HOOK: Mutex<isize> = Mutex::new(0);

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn text(buf: &[u16]) -> String {
        let end = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
        String::from_utf16_lossy(&buf[..end]).trim().to_string()
    }

    /// A 32-bit handle as Windows widens it.
    fn handle(v: u32) -> isize {
        v as i32 as isize
    }

    pub unsafe fn run() {
        let hinst = GetModuleHandleW(null());
        let class = wide("Shell_TrayWnd");
        let mut wc: WNDCLASSW = std::mem::zeroed();
        wc.lpfnWndProc = Some(proc_);
        wc.hInstance = hinst;
        wc.lpszClassName = class.as_ptr();
        RegisterClassW(&wc);
        let hwnd = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_TOPMOST, class.as_ptr(), null(), WS_POPUP, 0, 0, 0, 0, null_mut(), null_mut(), hinst, null());
        if hwnd.is_null() {
            crate::log(&format!("cat tray: couldn't open ({})", windows_sys::Win32::Foundation::GetLastError()));
            return;
        }
        // Apps that aren't run as admin can still reach it when Cat Key is.
        for m in [WM_COPYDATA, WM_COMMAND] {
            ChangeWindowMessageFilterEx(hwnd, m, MSGFLT_ALLOW, null_mut());
        }
        HOST.store(hwnd as isize, Ordering::SeqCst);
        keep_first(hwnd);
        SetTimer(hwnd, 1, 1000, None);
        hook();
        ask_for_icons();
        crate::log("cat tray: open (the apps' tray icons come to the Cat Taskbar too)");
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        unhook();
        HOST.store(0, Ordering::SeqCst);
        crate::log("cat tray: closed");
    }

    pub unsafe fn close() {
        let h = HOST.load(Ordering::SeqCst) as HWND;
        if !h.is_null() {
            PostMessageW(h, WM_CLOSE, 0, 0);
        }
    }

    pub unsafe fn after_explorer() {
        let h = HOST.load(Ordering::SeqCst) as HWND;
        if h.is_null() {
            return;
        }
        PostMessageW(h, WM_REHOOK, 0, 0);
    }

    pub unsafe fn set_rect(l: i32, t: i32, r: i32, b: i32) {
        let h = HOST.load(Ordering::SeqCst) as HWND;
        if !h.is_null() {
            SetWindowPos(h, null_mut(), l, t, r - l, b - t, SWP_NOZORDER | SWP_NOACTIVATE);
        }
    }

    /// Be the first "Shell_TrayWnd" there is, so the icons come here first.
    unsafe fn keep_first(hwnd: HWND) {
        let first = FindWindowW(wide("Shell_TrayWnd").as_ptr(), null());
        if first != hwnd {
            SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        }
    }

    /// Every app puts its icons in again (what they do when Windows' taskbar starts).
    unsafe fn ask_for_icons() {
        let m = RegisterWindowMessageW(wide("TaskbarCreated").as_ptr());
        if m != 0 {
            SendNotifyMessageW(HWND_BROADCAST, m, 0, 0);
        }
    }

    /// Watch Explorer's windows coming up, to send its taskbar away at once.
    unsafe fn hook() {
        unhook();
        let t = crate::taskbar::explorer_tray() as HWND;
        if t.is_null() {
            return;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(t, &mut pid);
        let h = SetWinEventHook(EVENT_OBJECT_SHOW, EVENT_OBJECT_SHOW, null_mut(), Some(on_show), pid, 0, WINEVENT_OUTOFCONTEXT);
        *HOOK.lock().unwrap() = h as isize;
    }

    unsafe fn unhook() {
        let mut g = HOOK.lock().unwrap();
        if *g != 0 {
            UnhookWinEvent(*g as HWINEVENTHOOK);
            *g = 0;
        }
    }

    unsafe extern "system" fn on_show(_h: HWINEVENTHOOK, _ev: u32, hwnd: HWND, obj: i32, child: i32, _thread: u32, _time: u32) {
        if obj != OBJID_WINDOW || child != CHILDID_SELF as i32 || hwnd.is_null() {
            return;
        }
        let mut buf = [0u16; 64];
        let n = GetClassNameW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
        let class = String::from_utf16_lossy(&buf[..n.max(0) as usize]);
        if class == "Shell_TrayWnd" || class == "Shell_SecondaryTrayWnd" {
            crate::taskbar::shown(hwnd as isize);
        }
    }

    /// Pass a message on to Windows' own taskbar; what it answered.
    unsafe fn forward(msg: u32, w: WPARAM, l: LPARAM) -> Option<isize> {
        let ex = crate::taskbar::explorer_tray() as HWND;
        if ex.is_null() || ex as isize == HOST.load(Ordering::SeqCst) {
            return None;
        }
        let mut res: usize = 0;
        (SendMessageTimeoutW(ex, msg, w, l, SMTO_ABORTIFHUNG, 2000, &mut res) != 0).then_some(res as isize)
    }

    unsafe extern "system" fn proc_(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        match msg {
            WM_COPYDATA => {
                let cds = l as *const COPYDATASTRUCT;
                let ours = if !cds.is_null() && (*cds).dwData == 1 { on_icon(&*cds) } else { None };
                let theirs = forward(msg, w, l);
                ours.or(theirs).unwrap_or(0)
            }
            WM_TIMER => {
                keep_first(hwnd);
                prune();
                if !WANT.load(Ordering::SeqCst) {
                    DestroyWindow(hwnd);
                }
                0
            }
            WM_REHOOK => {
                keep_first(hwnd);
                hook();
                ask_for_icons();
                0
            }
            WM_CLOSE => {
                DestroyWindow(hwnd);
                0
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                0
            }
            // Other messages apps send "the taskbar" (show the desktop, and the like).
            WM_COMMAND => forward(msg, w, l).unwrap_or(0),
            m if (WM_USER..WM_APP).contains(&m) => forward(msg, w, l).unwrap_or(0),
            _ => DefWindowProcW(hwnd, msg, w, l),
        }
    }

    /// An app adding, changing or taking away a tray icon: keep our copy. Some(1) when we
    /// took it (so the app hears it worked even if Windows' hidden taskbar says no).
    unsafe fn on_icon(cds: &COPYDATASTRUCT) -> Option<isize> {
        let len = cds.cbData as usize;
        if cds.lpData.is_null() || len < 32 {
            return None;
        }
        let mut d: TrayData = std::mem::zeroed();
        std::ptr::copy_nonoverlapping(cds.lpData as *const u8, &mut d as *mut TrayData as *mut u8, len.min(std::mem::size_of::<TrayData>()));
        if d.signature != SIGNATURE {
            return None;
        }
        let n = d.nid;
        let guid = (n.flags & NIF_GUID != 0 && n.guid.iter().any(|b| *b != 0)).then_some(n.guid);
        let key = match guid {
            Some(g) => format!("g:{}", g.iter().map(|b| format!("{b:02x}")).collect::<String>()),
            None => format!("h:{:x}:{}", handle(n.hwnd), n.uid),
        };
        let mut items = ITEMS.lock().unwrap();
        let at = items.iter().position(|i| i.key == key);
        match d.message {
            NIM_DELETE => {
                if let Some(i) = at {
                    items.remove(i);
                    DIRTY.store(true, Ordering::SeqCst);
                }
                Some(1)
            }
            NIM_SETVERSION => {
                if let Some(i) = at {
                    items[i].version = n.version;
                }
                None
            }
            NIM_ADD | NIM_MODIFY => {
                if at.is_none() && d.message == NIM_MODIFY && n.flags & NIF_ICON == 0 {
                    return None;
                }
                let i = match at {
                    Some(i) => i,
                    None => {
                        let hwnd = handle(n.hwnd);
                        let mut pid = 0u32;
                        GetWindowThreadProcessId(hwnd as HWND, &mut pid);
                        let exe = crate::win::process_path(pid).map(|p| crate::win::file_name_lower(&p)).unwrap_or_default();
                        if items.len() > 200 {
                            items.remove(0);
                        }
                        items.push(Item {
                            key: key.clone(),
                            hwnd,
                            uid: n.uid,
                            callback: 0,
                            version: 0,
                            tip: String::new(),
                            icon: None,
                            icon_handle: 0,
                            hidden: false,
                            exe,
                        });
                        items.len() - 1
                    }
                };
                let it = &mut items[i];
                if n.hwnd != 0 {
                    it.hwnd = handle(n.hwnd);
                }
                if n.flags & NIF_MESSAGE != 0 {
                    it.callback = n.callback;
                }
                if n.flags & NIF_TIP != 0 {
                    it.tip = text(&n.tip);
                }
                if n.flags & NIF_STATE != 0 && n.state_mask & NIS_HIDDEN != 0 {
                    it.hidden = n.state & NIS_HIDDEN != 0;
                }
                if n.flags & NIF_ICON != 0 && n.hicon != 0 && n.hicon != it.icon_handle {
                    if let Some(url) = crate::win::hicon_data_url(handle(n.hicon)) {
                        it.icon = Some(url);
                        it.icon_handle = n.hicon;
                    }
                }
                DIRTY.store(true, Ordering::SeqCst);
                Some(1)
            }
            _ => None,
        }
    }

    /// Icons whose app has gone.
    unsafe fn prune() {
        let mut items = ITEMS.lock().unwrap();
        let before = items.len();
        items.retain(|i| IsWindow(i.hwnd as HWND) != 0);
        if items.len() != before {
            DIRTY.store(true, Ordering::SeqCst);
        }
    }

    pub unsafe fn send_click(it: &Item, what: &str) -> Result<(), String> {
        if it.callback == 0 {
            return Err("That icon doesn't take clicks.".into());
        }
        let hwnd = it.hwnd as HWND;
        if IsWindow(hwnd) == 0 {
            return Err("That app has gone.".into());
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        // The click landed in Cat Key's web view (another process), so Windows doesn't count
        // Cat Key as the one the user just used, and the app couldn't come to the front to
        // show its menu (a right-click did nothing). An empty mouse event first makes Cat Key
        // the one, then it hands the front over to the app, as Windows' own tray does.
        {
            use windows_sys::Win32::UI::Input::KeyboardAndMouse::{SendInput, INPUT, INPUT_MOUSE};
            let mut input: INPUT = std::mem::zeroed();
            input.r#type = INPUT_MOUSE;
            SendInput(1, &input, std::mem::size_of::<INPUT>() as i32);
        }
        windows_sys::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow(pid);
        let mut p = POINT { x: 0, y: 0 };
        GetCursorPos(&mut p);
        let v4 = it.version >= 4;
        let send = |ev: u32| {
            let (wp, lp) = if v4 {
                ((((p.y as u16 as u32) << 16) | p.x as u16 as u32) as usize, (((it.uid & 0xFFFF) << 16) | ev) as isize)
            } else {
                (it.uid as usize, ev as isize)
            };
            SendNotifyMessageW(hwnd, it.callback, wp, lp);
        };
        match what {
            "right" => {
                send(WM_RBUTTONDOWN);
                send(WM_RBUTTONUP);
                if v4 {
                    send(WM_CONTEXTMENU);
                }
            }
            "double" => {
                send(WM_LBUTTONDOWN);
                send(WM_LBUTTONUP);
                send(WM_LBUTTONDBLCLK);
                send(WM_LBUTTONUP);
            }
            _ => {
                send(WM_LBUTTONDOWN);
                send(WM_LBUTTONUP);
                if v4 {
                    send(WM_USER); // NIN_SELECT
                }
            }
        }
        Ok(())
    }

    /// Which apps' icons Windows shows on the taskbar itself (Settings → Personalisation →
    /// Taskbar → Other system tray icons), by program file name. Read now and then.
    pub fn promoted() -> HashMap<String, bool> {
        static CACHE: Mutex<Option<(Instant, HashMap<String, bool>)>> = Mutex::new(None);
        if let Some((at, m)) = CACHE.lock().unwrap().as_ref() {
            if at.elapsed().as_secs() < 15 {
                return m.clone();
            }
        }
        let mut out = HashMap::new();
        unsafe {
            let mut key: HKEY = null_mut();
            if RegOpenKeyExW(HKEY_CURRENT_USER, wide("Control Panel\\NotifyIconSettings").as_ptr(), 0, KEY_READ, &mut key) == 0 {
                let mut i = 0u32;
                loop {
                    let mut name = [0u16; 128];
                    let mut len = name.len() as u32;
                    if RegEnumKeyExW(key, i, name.as_mut_ptr(), &mut len, null_mut(), null_mut(), null_mut(), null_mut()) != 0 {
                        break;
                    }
                    i += 1;
                    let sub = &name[..len as usize + 1];
                    let mut path = [0u16; 520];
                    let mut plen = (path.len() * 2) as u32;
                    if RegGetValueW(key, sub.as_ptr(), wide("ExecutablePath").as_ptr(), RRF_RT_REG_SZ, null_mut(), path.as_mut_ptr() as *mut _, &mut plen) != 0 {
                        continue;
                    }
                    let mut v = 0u32;
                    let mut vlen = 4u32;
                    let on = RegGetValueW(key, sub.as_ptr(), wide("IsPromoted").as_ptr(), RRF_RT_REG_DWORD, null_mut(), &mut v as *mut u32 as *mut _, &mut vlen) == 0 && v != 0;
                    let exe = crate::win::file_name_lower(&text(&path));
                    if !exe.is_empty() {
                        let e = out.entry(exe).or_insert(false);
                        *e |= on;
                    }
                }
                RegCloseKey(key);
            }
        }
        *CACHE.lock().unwrap() = Some((Instant::now(), out.clone()));
        out
    }
}
