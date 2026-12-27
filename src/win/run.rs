//! The programs of this PC: which of them the Start menu has, which are running, and how much they ask of it.
use super::desk::{self, about, path_of};
use crate::geom::{Load, Task};
use crate::util::Lock;
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Instant;
use windows::core::{HSTRING, PWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::DeleteObject;
use windows::Win32::System::Com::*;
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::ProcessStatus::*;
use windows::Win32::System::SystemInformation::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

// ---- the Start menu ----

fn text(s: windows::core::Result<PWSTR>) -> Option<String> {
    let s = s.ok()?;
    let t = unsafe { s.to_string() }.ok();
    unsafe { CoTaskMemFree(Some(s.0 as *const _)) };
    t.filter(|t| !t.is_empty())
}
/// What the Start menu can start, those from the Store as well: the name Windows knows it by, and the one that people read.
pub fn programs() -> Vec<(String, String)> {
    let mut l = Vec::new();
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE);
        let all = SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from("shell:AppsFolder"), None).and_then(|f| f.BindToHandler::<_, IEnumShellItems>(None, &BHID_EnumItems));
        let Ok(all) = all else { return l };
        loop {
            let mut one = [None];
            let mut n = 0u32;
            if all.Next(&mut one, Some(&mut n)).is_err() || n == 0 {
                break;
            }
            let Some(i) = one[0].take() else { break };
            let (Some(id), Some(name)) = (text(i.GetDisplayName(SIGDN_PARENTRELATIVEPARSING)), text(i.GetDisplayName(SIGDN_NORMALDISPLAY))) else { continue };
            // Links to a page stand among them, for help and the like.
            if !id.to_lowercase().starts_with("http") {
                l.push((id, name));
            }
        }
    }
    l
}
pub fn program_icon(id: &str) -> Option<(&'static str, Vec<u8>)> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE);
        let f: IShellItemImageFactory = SHCreateItemFromParsingName(&HSTRING::from(format!("shell:AppsFolder\\{id}")), None).ok()?;
        let b = f.GetImage(SIZE { cx: 96, cy: 96 }, SIIGBF_ICONONLY).ok()?;
        let r = super::clip::encode(b, true).ok();
        let _ = DeleteObject(b.into());
        r.map(|p| ("image/png", p))
    }
}

/// Whether a program can be started by the name of its file, as in the box "Run" of Windows.
pub fn has_program(exe: &str) -> bool {
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ};
    let path = format!("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\App Paths\\{exe}.exe");
    [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE].into_iter().any(|root| super::Reg::open(root, &path, KEY_READ).is_some())
}
pub fn start_program(exe: &str) -> bool {
    super::sys::open(&format!("{exe}.exe"))
}

// ---- what is running ----

/// How long everything has been busy, at the last look: the whole PC, and every program that has a window.
struct Was {
    at: Instant,
    idle: u64,
    all: u64,
    each: HashMap<u32, u64>,
}
static WAS: Mutex<Option<Was>> = Mutex::new(None);

fn ticks(t: FILETIME) -> u64 {
    (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64
}
/// Every process: its number and the name of its file, in small letters.
fn processes() -> Vec<(u32, String)> {
    let mut l = Vec::new();
    unsafe {
        let Ok(s) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return l };
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(s, &mut e).is_ok();
        while more {
            let n = e.szExeFile.iter().position(|c| *c == 0).unwrap_or(e.szExeFile.len());
            l.push((e.th32ProcessID, String::from_utf16_lossy(&e.szExeFile[..n]).to_lowercase()));
            more = Process32NextW(s, &mut e).is_ok();
        }
        let _ = CloseHandle(s);
    }
    l
}
/// How long it has been busy, and how much of the memory is its own.
fn cost(pid: u32) -> Option<(u64, u64)> {
    unsafe {
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let (mut a, mut b, mut k, mut u) = Default::default();
        let time = GetProcessTimes(p, &mut a, &mut b, &mut k, &mut u).is_ok();
        let mut m = PROCESS_MEMORY_COUNTERS_EX { cb: size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32, ..Default::default() };
        let memory = GetProcessMemoryInfo(p, &mut m as *mut _ as *mut PROCESS_MEMORY_COUNTERS, m.cb).is_ok();
        let _ = CloseHandle(p);
        (time && memory).then(|| (ticks(k) + ticks(u), m.PrivateUsage as u64))
    }
}
/// The process that a window belongs to. That of a program from the Store lies inside of a frame of Windows.
fn process_of(h: HWND) -> u32 {
    let mut pid = 0;
    unsafe {
        let inner = FindWindowExW(Some(h), None, windows::core::w!("Windows.UI.Core.CoreWindow"), None).unwrap_or(h);
        GetWindowThreadProcessId(inner, Some(&mut pid));
    }
    pid
}
/// Whether it may be ended from the phone: not this program, not the desktop, nothing that belongs to Windows itself.
fn own(path: &str) -> bool {
    let p = path.to_lowercase();
    let mut b = [0u16; 260];
    let n = unsafe { GetSystemWindowsDirectoryW(Some(&mut b)) } as usize;
    let windows = String::from_utf16_lossy(&b[..n.min(b.len())]).to_lowercase();
    let me = std::env::current_exe().unwrap_or_default().to_string_lossy().to_lowercase();
    // Nothing is known about who it is: better leave it alone.
    !p.is_empty() && !windows.is_empty() && p != me && !p.ends_with("\\cookimote.exe") && !p.starts_with(&format!("{windows}\\"))
}

pub fn load() -> Load {
    let mut tasks: Vec<Task> = Vec::new();
    for w in desk::windows() {
        let h = HWND(w.id as usize as *mut _);
        let path = path_of(process_of(h));
        let stuck = unsafe { IsHungAppWindow(h) }.as_bool();
        // One that nobody may ask about has at least a name of its own.
        let id = if path.is_empty() { w.app.clone() } else { path.clone() };
        match tasks.iter_mut().find(|t| t.id == id) {
            Some(t) => {
                t.stuck |= stuck;
                t.windows.push(w);
            }
            None => tasks.push(Task { name: if path.contains("\\WindowsApps\\") || path.is_empty() { w.app.clone() } else { about(&path) }, own: own(&path) && !w.admin, stuck, id, windows: vec![w], ..Default::default() }),
        }
    }
    let (mut idle, mut kernel, mut user) = Default::default();
    let _ = unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)) };
    let (idle, all) = (ticks(idle), ticks(kernel) + ticks(user));
    let mut was = WAS.get();
    // What was seen long ago says nothing about now.
    let old = was.take().filter(|w| w.at.elapsed().as_secs() < 20 && all > w.all);
    let mut each = HashMap::new();
    let processes = processes();
    for t in &mut tasks {
        let file = t.id.rsplit('\\').next().unwrap_or("").to_lowercase();
        let mut busy = 0;
        for (pid, _) in processes.iter().filter(|p| p.1 == file) {
            let Some((time, memory)) = cost(*pid) else { continue };
            busy += old.as_ref().and_then(|o| o.each.get(pid)).map_or(0, |b| time.saturating_sub(*b));
            t.memory += memory;
            each.insert(*pid, time);
        }
        t.cpu = old.as_ref().map_or(0, |o| (busy * 100 / (all - o.all)).min(100) as u8);
    }
    let cpu = old.as_ref().map_or(0, |o| 100 - ((idle.saturating_sub(o.idle)) * 100 / (all - o.all)).min(100) as u8);
    *was = Some(Was { at: Instant::now(), idle, all, each });
    let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    let _ = unsafe { GlobalMemoryStatusEx(&mut m) };
    Load { cpu, memory: m.dwMemoryLoad.min(100) as u8, tasks }
}
/// Ends a program that hangs, with everything it has started of itself. `id` is one that `load` has just named.
pub fn end(id: &str) -> bool {
    if !own(id) {
        return false;
    }
    let file = id.rsplit('\\').next().unwrap_or("").to_lowercase();
    let mut done = false;
    for (pid, _) in processes().iter().filter(|p| p.1 == file) {
        if !path_of(*pid).eq_ignore_ascii_case(id) {
            continue;
        }
        unsafe {
            let Ok(p) = OpenProcess(PROCESS_TERMINATE, false, *pid) else { continue };
            done |= TerminateProcess(p, 1).is_ok();
            let _ = CloseHandle(p);
        }
    }
    crate::log::line("tasks", if done { "a program that hung was ended from the phone" } else { "a program that hangs could not be ended" });
    done
}
