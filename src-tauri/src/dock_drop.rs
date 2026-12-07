//! Windows: what's dropped on the Cat Dock (files, text, links). Like wry's file-drop
//! handler, this takes the place of WebView2's own drop target on the Dock's window, but it
//! also takes text and links.

use std::cell::{Cell, RefCell};
use std::ptr::null_mut;
use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Controller4;
use windows::core::{implement, Interface, Ref, BOOL};
use windows::Win32::Foundation::{DRAGDROP_E_INVALIDHWND, HWND, LPARAM, POINTL, S_OK};
use windows::Win32::System::Com::{IDataObject, DVASPECT_CONTENT, FORMATETC, TYMED_HGLOBAL};
use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::System::Ole::{
    IDropTarget, IDropTarget_Impl, OleInitialize, RegisterDragDrop, ReleaseStgMedium, RevokeDragDrop, CF_HDROP, CF_UNICODETEXT,
    DROPEFFECT, DROPEFFECT_COPY, DROPEFFECT_NONE,
};
use windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS;
use windows::Win32::Foundation::{LRESULT, WPARAM};
use windows::Win32::UI::Shell::{DefSubclassProc, DragAcceptFiles, DragFinish, DragQueryFileW, SetWindowSubclass, HDROP};
use windows::Win32::UI::WindowsAndMessaging::{ChangeWindowMessageFilterEx, MSGFLT_ALLOW, WM_COPYDATA, WM_DROPFILES};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumChildWindows, GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT,
};

thread_local! {
    /// The targets must live as long as their windows (on the main thread, where OLE calls them).
    static TARGETS: RefCell<Vec<(isize, IDropTarget)>> = const { RefCell::new(Vec::new()) };
}

#[implement(IDropTarget)]
struct DockTarget {
    ok: Cell<bool>,
    /// The window it catches drops for ("dock" or "island").
    to: &'static str,
}

fn format(cf: u16) -> FORMATETC {
    FORMATETC { cfFormat: cf, ptd: null_mut(), dwAspect: DVASPECT_CONTENT.0, lindex: -1, tymed: TYMED_HGLOBAL.0 as u32 }
}

unsafe fn offers(obj: &IDataObject, cf: u16) -> bool {
    obj.QueryGetData(&format(cf)) == S_OK
}

/// The dropped files, or else the dropped text.
unsafe fn read(obj: &IDataObject) -> (Vec<String>, String) {
    let mut paths = Vec::new();
    if let Ok(mut m) = obj.GetData(&format(CF_HDROP.0)) {
        let h = HDROP(m.u.hGlobal.0 as _);
        let n = DragQueryFileW(h, u32::MAX, None);
        for i in 0..n.min(500) {
            let len = DragQueryFileW(h, i, None) as usize;
            let mut buf = vec![0u16; len + 1];
            DragQueryFileW(h, i, Some(&mut buf));
            paths.push(String::from_utf16_lossy(&buf[..len]));
        }
        ReleaseStgMedium(&mut m);
    }
    let mut text = String::new();
    if paths.is_empty() {
        if let Ok(mut m) = obj.GetData(&format(CF_UNICODETEXT.0)) {
            let g = m.u.hGlobal;
            let p = GlobalLock(g) as *const u16;
            if !p.is_null() {
                let max = GlobalSize(g) / 2;
                let mut len = 0usize;
                while len < max && *p.add(len) != 0 {
                    len += 1;
                }
                text = String::from_utf16_lossy(std::slice::from_raw_parts(p, len));
                let _ = GlobalUnlock(g);
            }
            ReleaseStgMedium(&mut m);
        }
    }
    (paths, text)
}

#[allow(non_snake_case)]
impl IDropTarget_Impl for DockTarget_Impl {
    fn DragEnter(&self, obj: Ref<'_, IDataObject>, _keys: MODIFIERKEYS_FLAGS, _pt: &POINTL, effect: *mut DROPEFFECT) -> windows::core::Result<()> {
        let ok = obj.as_ref().is_some_and(|o| unsafe { offers(o, CF_HDROP.0) || offers(o, CF_UNICODETEXT.0) });
        self.ok.set(ok);
        unsafe { *effect = if ok { DROPEFFECT_COPY } else { DROPEFFECT_NONE } };
        if ok {
            let to = self.to;
            std::thread::spawn(move || crate::dock::drag_phase("enter", to));
        }
        Ok(())
    }

    fn DragOver(&self, _keys: MODIFIERKEYS_FLAGS, _pt: &POINTL, effect: *mut DROPEFFECT) -> windows::core::Result<()> {
        unsafe { *effect = if self.ok.get() { DROPEFFECT_COPY } else { DROPEFFECT_NONE } };
        Ok(())
    }

    fn DragLeave(&self) -> windows::core::Result<()> {
        if self.ok.get() {
            let to = self.to;
            std::thread::spawn(move || crate::dock::drag_phase("leave", to));
        }
        Ok(())
    }

    fn Drop(&self, obj: Ref<'_, IDataObject>, _keys: MODIFIERKEYS_FLAGS, _pt: &POINTL, effect: *mut DROPEFFECT) -> windows::core::Result<()> {
        if !self.ok.get() {
            unsafe { *effect = DROPEFFECT_NONE };
            return Ok(());
        }
        let Some(o) = obj.as_ref() else { return Ok(()) };
        // The data is only there during this call: read it now, handle it on another thread.
        let (paths, text) = unsafe { read(o) };
        unsafe { *effect = DROPEFFECT_COPY };
        let to = self.to;
        std::thread::spawn(move || {
            crate::dock::dropped(paths, text);
            crate::dock::drag_phase("drop", to);
        });
        Ok(())
    }
}

unsafe extern "system" fn collect(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let list = &mut *(lparam.0 as *mut Vec<HWND>);
    list.push(hwnd);
    BOOL(1)
}

/// Make the Dock's window a tool window (no taskbar button, not in Alt+Tab) and catch drops.
pub fn attach(w: &tauri::WebviewWindow) {
    catch_drops(w);
    // WebView2 can make its inner windows a little after the window itself: look again, so
    // the ones that came later catch drops too (the island missed every drop otherwise).
    let w = w.clone();
    std::thread::spawn(move || {
        for wait in [700u64, 2500, 6000] {
            std::thread::sleep(std::time::Duration::from_millis(wait));
            let w2 = w.clone();
            let _ = w.run_on_main_thread(move || catch_drops(&w2));
        }
    });
}

/// Cat Key runs as administrator (admin mode): Windows lets no drag-and-drop from Explorer
/// (or any app that doesn't run as administrator) reach it, the usual way. The older way still
/// does when the window says so: files, sent to the window itself as WM_DROPFILES.
unsafe fn catch_files_as_admin(top: HWND, to: &'static str) {
    const WM_COPYGLOBALDATA: u32 = 0x0049;
    if TARGETS.with(|t| t.borrow().iter().any(|(k, _)| *k == top.0 as isize)) || ADMIN_TO.with(|m| m.borrow().iter().any(|(k, _)| *k == top.0 as isize)) {
        return;
    }
    for m in [WM_DROPFILES, WM_COPYDATA, WM_COPYGLOBALDATA] {
        let _ = ChangeWindowMessageFilterEx(top, m, MSGFLT_ALLOW, None);
    }
    DragAcceptFiles(top, true);
    if SetWindowSubclass(top, Some(dropped_files), 0xCA7D, 0).as_bool() {
        ADMIN_TO.with(|m| m.borrow_mut().push((top.0 as isize, to)));
        crate::log(&format!("drops: Cat Key runs as administrator; the {to} takes dropped files the way Windows allows then (not text or links)"));
    }
}

thread_local! {
    /// The windows that take dropped files the older way, and where their drops go.
    static ADMIN_TO: RefCell<Vec<(isize, &'static str)>> = const { RefCell::new(Vec::new()) };
}

unsafe extern "system" fn dropped_files(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM, _id: usize, _data: usize) -> LRESULT {
    if msg != WM_DROPFILES {
        return DefSubclassProc(hwnd, msg, wp, lp);
    }
    let h = HDROP(wp.0 as _);
    let n = DragQueryFileW(h, u32::MAX, None);
    let mut paths = Vec::new();
    for i in 0..n.min(500) {
        let len = DragQueryFileW(h, i, None) as usize;
        let mut buf = vec![0u16; len + 1];
        DragQueryFileW(h, i, Some(&mut buf));
        paths.push(String::from_utf16_lossy(&buf[..len]));
    }
    DragFinish(h);
    let to = ADMIN_TO.with(|m| m.borrow().iter().find(|(k, _)| *k == hwnd.0 as isize).map(|(_, t)| *t)).unwrap_or("dock");
    if !paths.is_empty() {
        std::thread::spawn(move || {
            crate::dock::drag_phase("enter", to);
            crate::dock::dropped(paths, String::new());
            crate::dock::drag_phase("drop", to);
        });
    }
    LRESULT(0)
}

fn catch_drops(w: &tauri::WebviewWindow) {
    let to: &'static str = if w.label() == "island" { "island" } else { "dock" };
    let admin = crate::win::is_elevated();
    let island_top = w.hwnd().ok().map(|h| h.0 as isize);
    if let Ok(h) = w.hwnd() {
        let hwnd = HWND(h.0);
        unsafe {
            let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex | WS_EX_TOOLWINDOW.0 as isize);
        }
    }
    let _ = w.with_webview(move |pw| unsafe {
        let _ = OleInitialize(None);
        let controller = pw.controller();
        // WebView2 must leave outside drops to us.
        if let Ok(c4) = controller.cast::<ICoreWebView2Controller4>() {
            let _ = c4.SetAllowExternalDrop(false);
        }
        let mut parent = HWND::default();
        if controller.ParentWindow(&mut parent).is_err() || parent.is_invalid() {
            return;
        }
        let mut kids: Vec<HWND> = Vec::new();
        let _ = EnumChildWindows(Some(parent), Some(collect), LPARAM(&mut kids as *mut Vec<HWND> as isize));
        if admin {
            // No drop targets of the usual kind anywhere in it (Windows would stop there and
            // refuse), then the window itself takes the files.
            for kid in &kids {
                let _ = RevokeDragDrop(*kid);
            }
            let _ = RevokeDragDrop(parent);
            catch_files_as_admin(parent, to);
            if to == "island" {
                // What's under the pointer on the island is the web view's window (another
                // process's), where Windows stops: a window of Cat Key's own catches instead.
                if let Some(top) = island_top {
                    crate::drop_catch::start(top);
                }
            }
            return;
        }
        // The window itself too: OLE asks the parents of a window that has no drop target.
        kids.push(parent);
        let mut caught = 0;
        for kid in kids {
            if TARGETS.with(|t| t.borrow().iter().any(|(k, _)| *k == kid.0 as isize)) {
                continue;
            }
            let target: IDropTarget = DockTarget { ok: Cell::new(false), to }.into();
            if RevokeDragDrop(kid) != Err(DRAGDROP_E_INVALIDHWND.into()) && RegisterDragDrop(kid, &target).is_ok() {
                TARGETS.with(|t| t.borrow_mut().push((kid.0 as isize, target)));
                caught += 1;
            }
        }
        if caught > 0 {
            crate::log(&format!("drops: caught on {caught} more windows"));
        }
    });
}

/// A window that shows things but never takes clicks or the keyboard (the cat walk).
pub fn no_activate(w: &tauri::WebviewWindow) {
    if let Ok(h) = w.hwnd() {
        let hwnd = HWND(h.0);
        unsafe {
            let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex | (WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0 | WS_EX_TRANSPARENT.0) as isize);
        }
    }
}

/// A window nobody sees, that Cat Key's little windows (the paws, the island, the bubbles…)
/// belong to. Windows never lists a window that belongs to another one in Alt+Tab or Task
/// View, whatever happens to its styles: marking them as tool windows alone didn't hold
/// (the mark can be dropped for a moment, and the paw showed among your apps).
static OWNER: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

/// Give a window to the unseen owner (on the main thread, where the windows live).
pub fn out_of_alt_tab(w: &tauri::WebviewWindow) {
    let Ok(h) = w.hwnd() else { return };
    let hwnd = h.0 as isize;
    let _ = w.run_on_main_thread(move || unsafe {
        use windows::core::w as wstr;
        use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, GetWindow, SetWindowLongPtrW, GWLP_HWNDPARENT, GW_OWNER, WS_EX_NOACTIVATE, WS_POPUP};
        let mut owner = OWNER.load(std::sync::atomic::Ordering::SeqCst);
        if owner == 0 {
            let made = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, wstr!("Static"), wstr!("Cat Key"), WS_POPUP, 0, 0, 0, 0, None, None, None, None);
            let Ok(made) = made else { return };
            owner = made.0 as isize;
            OWNER.store(owner, std::sync::atomic::Ordering::SeqCst);
        }
        let hwnd = HWND(hwnd as *mut _);
        if GetWindow(hwnd, GW_OWNER).map(|o| o.0 as isize).unwrap_or(0) != owner {
            SetWindowLongPtrW(hwnd, GWLP_HWNDPARENT, owner);
        }
    });
}

/// A window that never takes the keyboard and stays out of Alt+Tab, but takes clicks where
/// its shape lets them in (the timer's cat).
pub fn no_focus(w: &tauri::WebviewWindow) {
    out_of_alt_tab(w);
    if let Ok(h) = w.hwnd() {
        let hwnd = HWND(h.0);
        unsafe {
            let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex | (WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0) as isize);
        }
    }
}

/// A window that stays out of Alt+Tab and the taskbar but still takes clicks (the switcher).
pub fn tool_window(w: &tauri::WebviewWindow) {
    out_of_alt_tab(w);
    if let Ok(h) = w.hwnd() {
        let hwnd = HWND(h.0);
        unsafe {
            let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex | WS_EX_TOOLWINDOW.0 as isize);
        }
    }
}

/// Still a tool window? Windows (or the window library, when it sets its own styles again)
/// can drop the mark, and then the window shows in Alt+Tab and Task View like an app. Puts
/// it back when it's gone; true when it had to.
pub fn keep_tool_window(w: &tauri::WebviewWindow) -> bool {
    const APPWINDOW: isize = 0x0004_0000;
    out_of_alt_tab(w);
    let Ok(h) = w.hwnd() else { return false };
    let hwnd = HWND(h.0);
    unsafe {
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let want = (ex | WS_EX_TOOLWINDOW.0 as isize) & !APPWINDOW;
        if want == ex {
            return false;
        }
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, want);
        true
    }
}
