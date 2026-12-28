//! The light of the monitors, which of them show something, and switching them off.
//! The panel of a laptop and a monitor at a cable are two worlds: Windows changes the light of the first one itself, the second one is told over its own cable (DDC), if it listens.
use crate::geom::Screens;
use crate::util::Lock;
use std::sync::Mutex;
use windows::core::{w, BOOL, BSTR, PCWSTR, Result};
use windows::Win32::Devices::Display::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Power::{GetPwrCapabilities, SYSTEM_POWER_CAPABILITIES};
use windows::Win32::System::Rpc::{RPC_C_AUTHN_WINNT, RPC_C_AUTHZ_NONE};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::System::Wmi::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Whose light it is that stands in this place of the list.
#[derive(Clone, Copy, PartialEq)]
enum Lamp {
    Panel,
    /// The number of a monitor among those with a cable, and what it calls its darkest and brightest.
    Cable(usize, u32, u32),
}
static LAMPS: Mutex<Vec<Lamp>> = Mutex::new(Vec::new());

// ---- the panel of a laptop ----

fn windows_itself() -> Result<IWbemServices> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE);
        let l: IWbemLocator = CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER)?;
        let none = BSTR::new();
        let s = l.ConnectServer(&BSTR::from("ROOT\\WMI"), &none, &none, &none, 0, &none, None)?;
        CoSetProxyBlanket(&s, RPC_C_AUTHN_WINNT, RPC_C_AUTHZ_NONE, None, RPC_C_AUTHN_LEVEL_CALL, RPC_C_IMP_LEVEL_IMPERSONATE, None, EOAC_NONE)?;
        Ok(s)
    }
}
fn first(s: &IWbemServices, class: &str) -> Result<IWbemClassObject> {
    unsafe {
        let e = s.ExecQuery(&BSTR::from("WQL"), &BSTR::from(format!("SELECT * FROM {class} WHERE Active=TRUE")), WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY, None)?;
        let (mut one, mut n) = ([None], 0);
        e.Next(3000, &mut one, &mut n).ok()?;
        one[0].take().ok_or_else(windows::core::Error::empty)
    }
}
fn value(o: &IWbemClassObject, name: PCWSTR) -> Result<VARIANT> {
    let mut v = VARIANT::default();
    unsafe { o.Get(name, 0, &mut v, None, None) }?;
    Ok(v)
}
fn panel() -> Option<u8> {
    let s = windows_itself().ok()?;
    let v = value(&first(&s, "WmiMonitorBrightness").ok()?, w!("CurrentBrightness")).ok()?;
    u32::try_from(&v).ok().map(|v| v.min(100) as u8)
}
fn set_panel(v: u8) -> Result<()> {
    unsafe {
        let s = windows_itself()?;
        let path = BSTR::try_from(&value(&first(&s, "WmiMonitorBrightnessMethods")?, w!("__PATH"))?)?;
        let mut class = None;
        s.GetObject(&BSTR::from("WmiMonitorBrightnessMethods"), WBEM_FLAG_RETURN_WBEM_COMPLETE, None, Some(&mut class), None)?;
        let mut takes = None;
        class.ok_or_else(windows::core::Error::empty)?.GetMethod(w!("WmiSetBrightness"), 0, &mut takes, std::ptr::null_mut())?;
        let with = takes.ok_or_else(windows::core::Error::empty)?.SpawnInstance(0)?;
        with.Put(w!("Timeout"), 0, &VARIANT::from(0i32), 0)?;
        with.Put(w!("Brightness"), 0, &VARIANT::from(v), 0)?;
        s.ExecMethod(&path, &BSTR::from("WmiSetBrightness"), WBEM_GENERIC_FLAG_TYPE(0), None, &with, None, None)
    }
}

// ---- monitors at a cable ----

/// Does something with every monitor that has a cable, as long as it is open.
fn with_cables<T>(mut f: impl FnMut(usize, HANDLE) -> Option<T>) -> Vec<T> {
    unsafe extern "system" fn each(m: HMONITOR, _: HDC, _: *mut RECT, l: LPARAM) -> BOOL {
        unsafe { &mut *(l.0 as *mut Vec<HMONITOR>) }.push(m);
        BOOL(1)
    }
    let mut l: Vec<HMONITOR> = Vec::new();
    let _ = unsafe { EnumDisplayMonitors(None, None, Some(each), LPARAM(&mut l as *mut _ as isize)) };
    let (mut out, mut at) = (Vec::new(), 0);
    for m in l {
        unsafe {
            let mut n = 0;
            if GetNumberOfPhysicalMonitorsFromHMONITOR(m, &mut n).is_err() || n == 0 {
                continue;
            }
            let mut p = vec![PHYSICAL_MONITOR::default(); n as usize];
            if GetPhysicalMonitorsFromHMONITOR(m, &mut p).is_err() {
                continue;
            }
            for x in &p {
                out.extend(f(at, x.hPhysicalMonitor));
                at += 1;
            }
            let _ = DestroyPhysicalMonitors(&p);
        }
    }
    out
}

pub fn screens() -> Screens {
    let (mut light, mut lamps) = (Vec::new(), Vec::new());
    if let Some(v) = panel() {
        light.push(v);
        lamps.push(Lamp::Panel);
    }
    let cables = with_cables(|i, h| {
        let (mut least, mut now, mut most) = (0, 0, 0);
        let ok = unsafe { GetMonitorBrightness(h, &mut least, &mut now, &mut most) } != 0;
        (ok && most > least).then(|| ((now.clamp(least, most) - least) * 100 / (most - least), Lamp::Cable(i, least, most)))
    });
    for (v, l) in cables {
        light.push(v as u8);
        lamps.push(l);
    }
    *LAMPS.get() = lamps;
    let (several, way) = ways();
    Screens { light, several, way, dark: can_be_dark() }
}
pub fn set_light(i: usize, v: u8) -> bool {
    let Some(l) = LAMPS.get().get(i).copied() else { return false };
    match l {
        Lamp::Panel => set_panel(v).is_ok(),
        Lamp::Cable(n, least, most) => with_cables(|i, h| (i == n).then(|| unsafe { SetMonitorBrightness(h, least + (most - least) * v as u32 / 100) } != 0)).first() == Some(&true),
    }
}

// ---- which of them show something ----

/// Whether more than one monitor is there, switched on or not, and what Windows does with them.
fn ways() -> (bool, &'static str) {
    unsafe {
        let all = |how, topology: Option<*mut DISPLAYCONFIG_TOPOLOGY_ID>| {
            let (mut p, mut m) = (0, 0);
            if GetDisplayConfigBufferSizes(how, &mut p, &mut m).is_err() {
                return Vec::new();
            }
            let (mut paths, mut modes) = (vec![DISPLAYCONFIG_PATH_INFO::default(); p as usize], vec![DISPLAYCONFIG_MODE_INFO::default(); m as usize]);
            if QueryDisplayConfig(how, &mut p, paths.as_mut_ptr(), &mut m, modes.as_mut_ptr(), topology).is_err() {
                return Vec::new();
            }
            paths.truncate(p as usize);
            paths
        };
        let mut there: Vec<u32> = all(QDC_ALL_PATHS, None).iter().filter(|p| p.targetInfo.targetAvailable.as_bool()).map(|p| p.targetInfo.id).collect();
        there.sort_unstable();
        there.dedup();
        let mut now = DISPLAYCONFIG_TOPOLOGY_ID(0);
        all(QDC_DATABASE_CURRENT, Some(&mut now));
        let way = match now {
            DISPLAYCONFIG_TOPOLOGY_INTERNAL => "only",
            DISPLAYCONFIG_TOPOLOGY_CLONE => "same",
            DISPLAYCONFIG_TOPOLOGY_EXTEND => "more",
            DISPLAYCONFIG_TOPOLOGY_EXTERNAL => "second",
            _ => "",
        };
        (there.len() > 1, way)
    }
}
pub fn show_on(way: &str) -> bool {
    let to = match way {
        "only" => SDC_TOPOLOGY_INTERNAL,
        "same" => SDC_TOPOLOGY_CLONE,
        "more" => SDC_TOPOLOGY_EXTEND,
        "second" => SDC_TOPOLOGY_EXTERNAL,
        _ => return false,
    };
    unsafe { SetDisplayConfig(None, None, SDC_APPLY | to) == 0 }
}

// ---- off ----

/// Some PCs go to sleep as soon as their monitor is dark ("Modern Standby"), and then no phone reaches them any more.
fn can_be_dark() -> bool {
    let mut c = SYSTEM_POWER_CAPABILITIES::default();
    unsafe { GetPwrCapabilities(&mut c) && !c.AoAc }
}
pub fn dark() -> bool {
    const OFF: isize = 2;
    // Windows does it as soon as any window is told so, and ours is there for that.
    unsafe { PostMessageW(Some(super::ui::host()), WM_SYSCOMMAND, WPARAM(SC_MONITORPOWER as usize), LPARAM(OFF)) }.is_ok()
}
