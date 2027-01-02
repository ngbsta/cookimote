//! Mouse, keyboard and touch, handed to Windows as if a real device had made them.
use crate::keys;
use crate::touch::{Contact, Phase};
use crate::util::Lock;
use std::mem::size_of;
use std::sync::{Mutex, OnceLock};
use windows::Win32::Foundation::{POINT, RECT};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Input::Pointer::*;
use windows::Win32::UI::WindowsAndMessaging::*;

fn send(v: &[INPUT]) {
    if !v.is_empty() {
        unsafe { SendInput(v, size_of::<INPUT>() as i32) };
    }
}

fn mouse(dx: i32, dy: i32, data: i32, flags: MOUSE_EVENT_FLAGS) -> INPUT {
    INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dx, dy, mouseData: data as u32, dwFlags: flags, time: 0, dwExtraInfo: 0 } } }
}

/// An empty event. Windows lets the program that sent the last input bring a window to the front.
pub fn nothing() {
    send(&[mouse(0, 0, 0, MOUSE_EVENT_FLAGS(0))]);
}

fn key(vk: u16, scan: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(vk), wScan: scan, dwFlags: flags, time: 0, dwExtraInfo: 0 } } }
}

/// Absolute places are given to Windows in 65536ths of the whole desktop; rounding up lands on exactly the pixel meant.
pub fn move_to(x: i32, y: i32) {
    unsafe {
        let (l, t) = (GetSystemMetrics(SM_XVIRTUALSCREEN), GetSystemMetrics(SM_YVIRTUALSCREEN));
        let (w, h) = (GetSystemMetrics(SM_CXVIRTUALSCREEN).max(1) as i64, GetSystemMetrics(SM_CYVIRTUALSCREEN).max(1) as i64);
        let f = |v: i32, o: i32, n: i64| (((v - o) as i64).clamp(0, n - 1) * 65536 + n - 1).div_euclid(n) as i32;
        send(&[mouse(f(x, l, w), f(y, t, h), 0, MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK)]);
    }
}

pub fn move_by(dx: f64, dy: f64) {
    // Slow movements arrive as fractions of a pixel; they add up here instead of being lost.
    static REST: Mutex<(f64, f64)> = Mutex::new((0.0, 0.0));
    let mut r = REST.get();
    let (x, y) = (r.0 + dx, r.1 + dy);
    let (ix, iy) = (x.trunc(), y.trunc());
    *r = (x - ix, y - iy);
    drop(r);
    if ix != 0.0 || iy != 0.0 {
        let mut p = POINT::default();
        if unsafe { GetCursorPos(&mut p) }.is_ok() {
            move_to(p.x + ix as i32, p.y + iy as i32);
        }
    }
}

/// The same as the mouse itself would do it: games that turn a view with the mouse only look at how far it went, not at where the pointer is.
pub fn nudge(dx: f64, dy: f64) {
    static REST: Mutex<(f64, f64)> = Mutex::new((0.0, 0.0));
    let mut r = REST.get();
    let (x, y) = (r.0 + dx, r.1 + dy);
    *r = (x.fract(), y.fract());
    drop(r);
    if x.trunc() != 0.0 || y.trunc() != 0.0 {
        send(&[mouse(x.trunc() as i32, y.trunc() as i32, 0, MOUSEEVENTF_MOVE)]);
    }
}

pub fn wheel(y: i32, x: i32) {
    let mut v = Vec::with_capacity(2);
    if y != 0 {
        v.push(mouse(0, 0, y, MOUSEEVENTF_WHEEL));
    }
    if x != 0 {
        v.push(mouse(0, 0, x, MOUSEEVENTF_HWHEEL));
    }
    send(&v);
}

pub fn button(b: char, down: bool) {
    // A left-handed mouse setting swaps the buttons once more; undo that, so "left click" stays the main button.
    let swap = unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0;
    let f = match (b, swap) {
        ('l', false) | ('r', true) => (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP),
        ('r', false) | ('l', true) => (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP),
        ('x' | 'y', _) => (MOUSEEVENTF_XDOWN, MOUSEEVENTF_XUP),
        _ => (MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP),
    };
    // Those that go back and forward say here which one it is.
    let which = match b {
        'x' => XBUTTON1 as i32,
        'y' => XBUTTON2 as i32,
        _ => 0,
    };
    send(&[mouse(0, 0, which, if down { f.0 } else { f.1 })]);
}

pub fn keys(k: &[(u16, bool)]) {
    let v: Vec<INPUT> = k
        .iter()
        .map(|&(vk, down)| {
            let scan = unsafe { MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC) } as u16;
            let mut f = KEYBD_EVENT_FLAGS(0);
            if keys::extended(vk) {
                f |= KEYEVENTF_EXTENDEDKEY;
            }
            if !down {
                f |= KEYEVENTF_KEYUP;
            }
            key(vk, scan, f)
        })
        .collect();
    send(&v);
}

/// The thread that gets what is typed, and the layout its keyboard has.
fn typed_into() -> HKL {
    unsafe {
        let front = GetWindowThreadProcessId(GetForegroundWindow(), None);
        let mut i = GUITHREADINFO { cbSize: size_of::<GUITHREADINFO>() as u32, ..Default::default() };
        let _ = GetGUIThreadInfo(front, &mut i);
        // Inside of a window there may be one of another program, as with everything that shows a web page.
        let to = GetWindowThreadProcessId(i.hwndFocus, None);
        GetKeyboardLayout(if to != 0 { to } else { front })
    }
}
/// The layout of the keyboard in the window that is in front: the same text for the same layout, on every PC. Nothing if that is not certain: somebody has made this one himself, or an
/// input method puts the letters together.
pub fn keyboard() -> String {
    let layout = typed_into().0 as usize as u32 >> 16;
    match layout {
        0 | 0xe000..=0xefff | 0xf0c0..=0xffff => String::new(),
        n => format!("{n:04x}"),
    }
}
/// Presses the key that writes this, with Shift if it takes that. False if this keyboard has none for it, or only with AltGr.
pub fn sign(c: char) -> bool {
    let mut b = [0u16; 2];
    let [u] = c.encode_utf16(&mut b) else { return false };
    let k = unsafe { VkKeyScanExW(*u, typed_into()) };
    let (vk, with) = (k as u16 & 0xff, (k as u16) >> 8);
    if k == -1 || with > 1 {
        return false;
    }
    let shift = (VK_SHIFT.0, with == 1);
    let all = [(shift.0, true), (vk, true), (vk, false), (shift.0, false)];
    keys(if shift.1 { &all } else { &all[1..3] });
    true
}
/// A key of a real keyboard goes down or comes up.
pub fn press(k: keys::Key, down: bool) {
    let second = k.place & 0xff00 == keys::SECOND;
    let mut f = if down { KEYBD_EVENT_FLAGS(0) } else { KEYEVENTF_KEYUP };
    // The keyboard at the other end is another one: what the key means there counts, wherever that is here. And one key has no place of its own that Windows would take.
    const PAUSE: u16 = 0x45;
    if let Some(vk) = k.means.or((k.place == PAUSE).then_some(VK_PAUSE.0)) {
        let scan = unsafe { MapVirtualKeyExW(vk as u32, MAPVK_VK_TO_VSC, Some(typed_into())) } as u16;
        if second || keys::extended(vk) {
            f |= KEYEVENTF_EXTENDEDKEY;
        }
        return send(&[key(vk, scan, f)]);
    }
    if second {
        f |= KEYEVENTF_EXTENDEDKEY;
    }
    send(&[key(0, k.place & 0xff, f | KEYEVENTF_SCANCODE)]);
}
/// Brings the two locks into this state.
pub fn locks(caps: bool, num: bool) {
    for (k, want) in [(VK_CAPITAL, caps), (VK_NUMLOCK, num)] {
        if (unsafe { GetKeyState(k.0 as i32) } & 1 != 0) != want {
            keys(&[(k.0, true), (k.0, false)]);
        }
    }
}

pub fn text(s: &str) {
    let mut v = Vec::with_capacity(s.len() * 2);
    for c in s.chars() {
        let (vk, scan) = match c {
            '\n' => (0x0d, 0x1c),
            '\t' => (0x09, 0x0f),
            '\r' => continue,
            _ => (0, 0),
        };
        if vk != 0 {
            v.push(key(vk, scan, KEYBD_EVENT_FLAGS(0)));
            v.push(key(vk, scan, KEYEVENTF_KEYUP));
            continue;
        }
        let mut b = [0u16; 2];
        for u in c.encode_utf16(&mut b) {
            v.push(key(0, *u, KEYEVENTF_UNICODE));
            v.push(key(0, *u, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP));
        }
    }
    // Long pastes go in pieces, so slower programs keep up and other input can come between.
    for c in v.chunks(400) {
        send(c);
        if v.len() > 400 {
            std::thread::sleep(std::time::Duration::from_millis(4));
        }
    }
}

pub fn touch_ready() -> bool {
    static OK: OnceLock<bool> = OnceLock::new();
    *OK.get_or_init(|| unsafe { InitializeTouchInjection(10, TOUCH_FEEDBACK_DEFAULT).is_ok() || InitializeTouchInjection(10, TOUCH_FEEDBACK_NONE).is_ok() })
}

pub fn touch(c: &[Contact]) -> Result<(), u32> {
    if !touch_ready() {
        return Err(1);
    }
    let v: Vec<POINTER_TOUCH_INFO> = c
        .iter()
        .map(|c| {
            let f = match c.phase {
                Phase::Down => POINTER_FLAG_INRANGE | POINTER_FLAG_INCONTACT | POINTER_FLAG_DOWN,
                Phase::Move => POINTER_FLAG_INRANGE | POINTER_FLAG_INCONTACT | POINTER_FLAG_UPDATE,
                Phase::Up => POINTER_FLAG_UP,
                Phase::Cancel => POINTER_FLAG_UP | POINTER_FLAG_CANCELED,
            };
            POINTER_TOUCH_INFO {
                pointerInfo: POINTER_INFO { pointerType: PT_TOUCH, pointerId: c.id, pointerFlags: f, ptPixelLocation: POINT { x: c.x, y: c.y }, ..Default::default() },
                touchFlags: TOUCH_FLAG_NONE,
                touchMask: TOUCH_MASK_CONTACTAREA | TOUCH_MASK_ORIENTATION | TOUCH_MASK_PRESSURE,
                rcContact: RECT { left: c.x - 2, top: c.y - 2, right: c.x + 2, bottom: c.y + 2 },
                orientation: 90,
                pressure: 32000,
                ..Default::default()
            }
        })
        .collect();
    unsafe { InjectTouchInput(&v) }.map_err(|e| (e.code().0 as u32) & 0xffff)
}
