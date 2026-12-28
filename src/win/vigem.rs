//! ViGEmBus, for PCs that already have it: a driver that shows games an Xbox pad. Cookimote does not bring, fetch or install it, it only speaks to it. What it understands is written in BusShared.h of
//! github.com/nefarius/ViGEmClient (MIT). A pad is gone as soon as the process that made it lets go.

use std::ffi::c_void;
use windows::core::{Error, GUID, PCWSTR};
use windows::Win32::Devices::DeviceAndDriverInstallation::{CM_Get_Device_Interface_ListW, CM_Get_Device_Interface_List_SizeW, CM_GET_DEVICE_INTERFACE_LIST_PRESENT, CR_SUCCESS};
use windows::Win32::Foundation::{CloseHandle, ERROR_INVALID_PARAMETER, GENERIC_READ, GENERIC_WRITE, HANDLE};
use windows::Win32::Storage::FileSystem::{CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING};
use windows::Win32::System::IO::DeviceIoControl;

const DRIVER: GUID = GUID::from_u128(0x96E42B22_F5E9_42F8_B043_ED0F932F014F);
/// CTL_CODE(FILE_DEVICE_BUS_EXTENDER, 0x801 + n, METHOD_BUFFERED, FILE_WRITE_DATA)
const fn order(n: u32) -> u32 {
    0x2A << 16 | 2 << 14 | (0x801 + n) << 2
}
const PLUG: u32 = order(0);
const UNPLUG: u32 = order(1);
const VERSION: u32 = order(2);
const READY: u32 = order(3);
const REPORT: u32 = order(0x201);
/// So many pads it tells apart, those of other programs with them.
const MOST: u32 = 16;

pub struct Bus {
    h: HANDLE,
    n: u32,
}
/// Everything it is told begins with its own length.
fn tell(h: HANDLE, order: u32, rest: &[u8]) -> windows::core::Result<()> {
    let mut l = (rest.len() as u32 + 4).to_le_bytes().to_vec();
    l.extend(rest);
    let mut got = 0;
    unsafe { DeviceIoControl(h, order, Some(l.as_ptr() as *const c_void), l.len() as u32, None, 0, Some(&mut got), None) }
}
/// Where the driver listens, if this PC has it.
fn place() -> Option<Vec<u16>> {
    let mut n = 0;
    if unsafe { CM_Get_Device_Interface_List_SizeW(&mut n, &DRIVER, PCWSTR::null(), CM_GET_DEVICE_INTERFACE_LIST_PRESENT) } != CR_SUCCESS || n < 2 {
        return None;
    }
    let mut l = vec![0u16; n as usize];
    if unsafe { CM_Get_Device_Interface_ListW(&DRIVER, PCWSTR::null(), &mut l, CM_GET_DEVICE_INTERFACE_LIST_PRESENT) } != CR_SUCCESS || l[0] == 0 {
        return None;
    }
    // Several, each with a zero at its end: the first one is enough.
    Some(l)
}
pub fn there() -> bool {
    place().is_some()
}
impl Bus {
    /// Another pad, with nothing pressed.
    pub fn plug() -> windows::core::Result<Bus> {
        let p = place().ok_or_else(Error::empty)?;
        let h = unsafe { CreateFileW(PCWSTR(p.as_ptr()), (GENERIC_READ | GENERIC_WRITE).0, FILE_SHARE_READ | FILE_SHARE_WRITE, None, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, None)? };
        let mut b = Bus { h, n: 0 };
        tell(h, VERSION, &1u32.to_le_bytes())?;
        let mut last = Error::empty();
        for n in 1..=MOST {
            // The number of the pad, a wired one of the Xbox 360, and what such a one calls itself.
            let mut what = [n.to_le_bytes(), 0u32.to_le_bytes()].concat();
            what.extend(0x045Eu16.to_le_bytes());
            what.extend(0x028Eu16.to_le_bytes());
            match tell(h, PLUG, &what) {
                Ok(()) => {
                    b.n = n;
                    break;
                }
                Err(e) => last = e,
            }
        }
        if b.n == 0 {
            return Err(last);
        }
        match tell(h, READY, &b.n.to_le_bytes()) {
            // An older one does not know this question.
            Err(e) if e.code() != ERROR_INVALID_PARAMETER.to_hresult() => Err(e),
            _ => Ok(b),
        }
    }
    /// Buttons in the order of gamepad::BUTTONS, sticks from -1 to 1, right and down.
    pub fn show(&self, b: u16, sticks: [f64; 4]) -> windows::core::Result<()> {
        let mut l = self.n.to_le_bytes().to_vec();
        l.extend(report(b, sticks));
        tell(self.h, REPORT, &l)
    }
}
impl Drop for Bus {
    fn drop(&mut self) {
        if self.n > 0 {
            let _ = tell(self.h, UNPLUG, &self.n.to_le_bytes());
        }
        let _ = unsafe { CloseHandle(self.h) };
    }
}
/// The same twelve bytes that XInput gives to games.
fn report(b: u16, [lx, ly, rx, ry]: [f64; 4]) -> Vec<u8> {
    // A B X Y LB RB, the two triggers (no buttons), L3 R3 View Menu, up right down left
    const BITS: [u16; 16] = [0x1000, 0x2000, 0x4000, 0x8000, 0x100, 0x200, 0, 0, 0x40, 0x80, 0x20, 0x10, 1, 8, 2, 4];
    let on = |i: usize| b >> i & 1 != 0;
    let all = BITS.iter().enumerate().filter(|(i, _)| on(*i)).fold(0, |a, (_, x)| a | x);
    let mut l = all.to_le_bytes().to_vec();
    l.extend([6, 7].map(|i| if on(i) { 255u8 } else { 0 }));
    // Upwards is more here.
    for v in [lx, -ly, rx, -ry] {
        l.extend(((v.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    l
}
