//! How much of the computer Cat Key itself uses, written to the log every few minutes: its
//! own process and its web views (each window's page runs in Windows' WebView2), as a share
//! of the whole processor, and their memory. So "is it heavy?" has a measured answer.

use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{CloseHandle, FILETIME, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS};
use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows_sys::Win32::System::SystemInformation::{GetSystemInfo, SYSTEM_INFO};
use windows_sys::Win32::System::Threading::{GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};

/// (processor seconds used so far, memory in bytes, how many) for Cat Key and for its web views.
type Each = Vec<(u32, f64)>;

/// Which window (or helper) each web-view process works for, as WebView2 tells it: "island",
/// "appdock", "gpu"… So the busiest few in the log say whose work it is.
static NAMES: std::sync::Mutex<Vec<(u32, String)>> = std::sync::Mutex::new(Vec::new());

fn ask_names(app: &tauri::AppHandle) {
    use tauri::Manager;
    use webview2_com::GetProcessExtendedInfosCompletedHandler;
    use webview2_com::Microsoft::Web::WebView2::Win32::*;
    use windows::core::Interface;
    let Some(w) = app.webview_windows().into_values().next() else { return };
    let _ = w.with_webview(|pw| unsafe {
        let Ok(core) = pw.controller().CoreWebView2() else { return };
        let Ok(env) = core.cast::<ICoreWebView2_2>().and_then(|c| c.Environment()) else { return };
        let Ok(env) = env.cast::<ICoreWebView2Environment13>() else { return };
        let handler = GetProcessExtendedInfosCompletedHandler::create(Box::new(|_hr, list| {
            let Some(list) = list else { return Ok(()) };
            let mut out: Vec<(u32, String)> = Vec::new();
            let mut n = 0u32;
            list.Count(&mut n)?;
            for i in 0..n {
                let Ok(x) = list.GetValueAtIndex(i) else { continue };
                let Ok(info) = x.ProcessInfo() else { continue };
                let (mut pid, mut kind) = (0i32, COREWEBVIEW2_PROCESS_KIND(0));
                let _ = info.ProcessId(&mut pid);
                let _ = info.Kind(&mut kind);
                let mut name = match kind.0 { 0 => "browser", 1 => "page", 2 => "utility", 3 => "sandbox", 4 => "gpu", _ => "helper" }.to_string();
                if kind.0 == 1 {
                    let mut pages: Vec<String> = Vec::new();
                    if let Ok(frames) = x.AssociatedFrameInfos() {
                        if let Ok(it) = frames.GetIterator() {
                            let mut has = windows::core::BOOL(0);
                            let _ = it.HasCurrent(&mut has);
                            while has.as_bool() {
                                if let Ok(f) = it.GetCurrent() {
                                    let mut src = windows::core::PWSTR::null();
                                    if f.Source(&mut src).is_ok() && !src.is_null() {
                                        let url = src.to_string().unwrap_or_default();
                                        windows::Win32::System::Com::CoTaskMemFree(Some(src.0 as _));
                                        let page = url.rsplit('/').next().unwrap_or("").split(['?', '#']).next().unwrap_or("").trim_end_matches(".html").to_string();
                                        if !page.is_empty() && !pages.contains(&page) {
                                            pages.push(page);
                                        }
                                    }
                                }
                                let _ = it.MoveNext(&mut has);
                            }
                        }
                    }
                    if !pages.is_empty() {
                        name = pages.join("+");
                    }
                }
                out.push((pid as u32, name));
            }
            if let Ok(mut m) = NAMES.lock() {
                *m = out;
            }
            Ok(())
        }));
        let _ = env.GetProcessExtendedInfos(&handler);
    });
}

/// Cat Key's own threads: (id, processor seconds so far, name).
fn threads() -> Vec<(u32, f64, String)> {
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{Thread32First, Thread32Next, TH32CS_SNAPTHREAD, THREADENTRY32};
    use windows_sys::Win32::System::Threading::{GetThreadDescription, GetThreadTimes, OpenThread, THREAD_QUERY_LIMITED_INFORMATION};
    let me = std::process::id();
    let mut out = Vec::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
        if snap == INVALID_HANDLE_VALUE {
            return out;
        }
        let mut te: THREADENTRY32 = std::mem::zeroed();
        te.dwSize = std::mem::size_of::<THREADENTRY32>() as u32;
        let mut ok = Thread32First(snap, &mut te) != 0;
        while ok {
            if te.th32OwnerProcessID == me {
                let h = OpenThread(THREAD_QUERY_LIMITED_INFORMATION, 0, te.th32ThreadID);
                if !h.is_null() {
                    let z = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
                    let (mut c, mut e, mut k, mut u) = (z, z, z, z);
                    if GetThreadTimes(h, &mut c, &mut e, &mut k, &mut u) != 0 {
                        let t = |f: FILETIME| ((f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64) as f64 / 1e7;
                        let mut p: *mut u16 = std::ptr::null_mut();
                        let mut name = String::new();
                        if GetThreadDescription(h, &mut p) >= 0 && !p.is_null() {
                            let mut n = 0;
                            while *p.add(n) != 0 && n < 256 {
                                n += 1;
                            }
                            name = String::from_utf16_lossy(std::slice::from_raw_parts(p, n));
                            LocalFree(p as _);
                        }
                        if name.is_empty() {
                            name = format!("#{}", te.th32ThreadID);
                        }
                        out.push((te.th32ThreadID, t(k) + t(u), name));
                    }
                    CloseHandle(h);
                }
            }
            ok = Thread32Next(snap, &mut te) != 0;
        }
        CloseHandle(snap);
    }
    out
}

fn name_of(pid: u32) -> String {
    NAMES.lock().ok().and_then(|m| m.iter().find(|(p, _)| *p == pid).map(|(_, n)| n.clone())).unwrap_or_else(|| "?".into())
}

fn sample() -> Option<([(f64, u64, u32); 2], Each)> {
    let me = std::process::id();
    let mut all: Vec<(u32, u32)> = Vec::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE {
            return None;
        }
        let mut pe: PROCESSENTRY32W = std::mem::zeroed();
        pe.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        if Process32FirstW(snap, &mut pe) != 0 {
            loop {
                all.push((pe.th32ProcessID, pe.th32ParentProcessID));
                if Process32NextW(snap, &mut pe) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
    }
    // Everything Cat Key started, and what those started (the web views' helpers).
    let mut mine = vec![me];
    let mut i = 0;
    while i < mine.len() {
        let p = mine[i];
        for (pid, parent) in &all {
            if *parent == p && *pid != 0 && !mine.contains(pid) {
                mine.push(*pid);
            }
        }
        i += 1;
    }
    let mut out = [(0.0, 0u64, 0u32); 2];
    let mut each: Each = Vec::new();
    for pid in mine {
        let slot = if pid == me { 0 } else { 1 };
        unsafe {
            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if h.is_null() {
                continue;
            }
            let z = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
            let (mut c, mut e, mut k, mut u) = (z, z, z, z);
            if GetProcessTimes(h, &mut c, &mut e, &mut k, &mut u) != 0 {
                let t = |f: FILETIME| ((f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64) as f64 / 1e7;
                out[slot].0 += t(k) + t(u);
                if slot == 1 {
                    each.push((pid, t(k) + t(u)));
                }
            }
            let mut m: PROCESS_MEMORY_COUNTERS = std::mem::zeroed();
            if K32GetProcessMemoryInfo(h, &mut m, std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32) != 0 {
                out[slot].1 += m.WorkingSetSize as u64;
            }
            out[slot].2 += 1;
            CloseHandle(h);
        }
    }
    Some((out, each))
}

pub fn start(app: tauri::AppHandle) {
    std::thread::Builder::new()
        .name("catkey-usage".into())
        .spawn(move || {
            let cores = unsafe {
                let mut si: SYSTEM_INFO = std::mem::zeroed();
                GetSystemInfo(&mut si);
                si.dwNumberOfProcessors.max(1) as f64
            };
            // The first reading two minutes in (starting up is over by then), then every five.
            std::thread::sleep(Duration::from_secs(120));
            let mut wait = Duration::from_secs(60);
            loop {
                let ta = threads();
                let Some((a, ea)) = sample() else { return };
                let t0 = Instant::now();
                std::thread::sleep(wait);
                ask_names(&app);
                let Some((b, eb)) = sample() else { return };
                let tb = threads();
                let secs = t0.elapsed().as_secs_f64().max(1.0);
                // (A web view that closed meanwhile takes its seconds with it: never below zero.)
                let pct = |i: usize| ((b[i].0 - a[i].0).max(0.0) / secs / cores * 100.0, (b[i].0 - a[i].0).max(0.0) / secs * 100.0);
                let (own, own1) = pct(0);
                let (web, web1) = pct(1);
                crate::log(&format!(
                    "usage: over {:.0}s Cat Key used {:.2}% of the processor ({:.1}% of one core) and its {} web-view processes {:.2}% ({:.1}% of one core); memory {} MB + {} MB",
                    secs,
                    own,
                    own1,
                    b[1].2,
                    web,
                    web1,
                    b[0].1 / 1_048_576,
                    b[1].1 / 1_048_576
                ));
                // The busiest few web-view processes, each as a share of one core: one of them
                // doing most of the work points at one window (or the graphics helper).
                let mut top: Vec<(f64, u32)> = eb.iter().filter_map(|(pid, t1)| ea.iter().find(|(p, _)| p == pid).map(|(_, t0)| ((t1 - t0).max(0.0) / secs * 100.0, *pid))).collect();
                top.sort_by(|x, y| y.0.partial_cmp(&x.0).unwrap_or(std::cmp::Ordering::Equal));
                // And inside Cat Key itself, the busiest threads (by name), when it's doing much.
                if own1 >= 2.0 {
                    let mut th: Vec<(f64, String)> = tb.iter().filter_map(|(id, t1, n)| ta.iter().find(|(i, _, _)| i == id).map(|(_, t0, _)| ((t1 - t0).max(0.0) / secs * 100.0, n.clone()))).collect();
                    th.sort_by(|x, y| y.0.partial_cmp(&x.0).unwrap_or(std::cmp::Ordering::Equal));
                    crate::log(&format!("usage: Cat Key's busiest threads, of one core: {}", th.iter().take(6).map(|(v, n)| format!("{n} {v:.1}%")).collect::<Vec<_>>().join(", ")));
                }
                // Every page process, and the windows there are: a busy one that no window owns
                // shows up here by elimination.
                {
                    use tauri::Manager;
                    let mut all: Vec<String> = eb.iter().filter(|(pid, _)| { let n = name_of(*pid); n != "gpu" && n != "browser" && n != "utility" }).map(|(pid, t1)| {
                        let used = ea.iter().find(|(p, _)| p == pid).map(|(_, t0)| (t1 - t0).max(0.0) / secs * 100.0).unwrap_or(-1.0);
                        format!("{}[{pid}] {used:.1}%", name_of(*pid))
                    }).collect();
                    all.sort();
                    let mut labels: Vec<String> = app.webview_windows().into_iter().map(|(l, w)| format!("{l}{}", if w.is_visible().unwrap_or(false) { "" } else { "(hidden)" })).collect();
                    labels.sort();
                    crate::log(&format!("usage: page processes: {} | windows: {} | wallpaper paused: {}", all.join(", "), labels.join(" "), crate::wallpaper::wallpaper_paused()));
                }
                crate::log(&format!("usage: the busiest web-view processes, of one core: {}", top.iter().take(6).map(|(v, pid)| format!("{} {v:.1}%", name_of(*pid))).collect::<Vec<_>>().join(", ")));
                wait = Duration::from_secs(300);
            }
        })
        .ok();
}
