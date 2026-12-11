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

pub fn start() {
    std::thread::Builder::new()
        .name("catkey-usage".into())
        .spawn(|| {
            let cores = unsafe {
                let mut si: SYSTEM_INFO = std::mem::zeroed();
                GetSystemInfo(&mut si);
                si.dwNumberOfProcessors.max(1) as f64
            };
            // The first reading two minutes in (starting up is over by then), then every five.
            std::thread::sleep(Duration::from_secs(120));
            let mut wait = Duration::from_secs(60);
            loop {
                let Some((a, ea)) = sample() else { return };
                let t0 = Instant::now();
                std::thread::sleep(wait);
                let Some((b, eb)) = sample() else { return };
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
                let mut top: Vec<f64> = eb.iter().filter_map(|(pid, t1)| ea.iter().find(|(p, _)| p == pid).map(|(_, t0)| (t1 - t0).max(0.0) / secs * 100.0)).collect();
                top.sort_by(|x, y| y.partial_cmp(x).unwrap_or(std::cmp::Ordering::Equal));
                crate::log(&format!("usage: the busiest web-view processes, of one core: {}", top.iter().take(5).map(|v| format!("{v:.1}%")).collect::<Vec<_>>().join(", ")));
                wait = Duration::from_secs(300);
            }
        })
        .ok();
}
