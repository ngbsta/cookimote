//! A small sign above everything else, for as long as another PC controls this one: which one it is, and a button that ends it. Whoever sits here has to see that, and whoever is at
//! the other PC sees it in the picture as well. It never takes the keyboard away from anybody, and one can move it.
use super::ui::{frame, icon, paint_frame, run};
use crate::app::app;
use crate::util::Lock;
use std::cell::RefCell;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const CLASS: PCWSTR = w!("CookimoteSign");
/// So long it still says that it is over.
const OVER: u32 = 2600;
const T_OVER: usize = 1;
/// The mouse has left it. (Windows keeps this number with the controls, which nobody needs here.)
const WM_MOUSELEAVE: u32 = 0x2a3;
// At 100% scale: its height, what is free at its ends, the cookie, the button's height, and how wide it may be.
const HIGH: i32 = 42;
const PAD: i32 = 12;
const COOKIE: i32 = 20;
const BUTTON: i32 = 32;
const WIDEST: i32 = 620;

#[derive(Default)]
struct Sign {
    win: Option<HWND>,
    text: String,
    /// None once it is over.
    button: Option<String>,
    /// Where the button is, and what the mouse does with it.
    at: RECT,
    over: bool,
    down: bool,
    /// It is being moved: where in it the mouse has taken hold.
    held: Option<POINT>,
}
thread_local! { static SIGN: RefCell<Sign> = RefCell::default(); }

/// Who controls this PC now. None: nobody any more.
pub fn sign(name: Option<&str>) {
    let name = name.map(String::from);
    run(move || show(name));
}

fn say(k: &str, args: &[&str]) -> String {
    crate::lang::tray(app().lang(), k, args)
}
fn show(name: Option<String>) {
    let win = SIGN.with(|s| s.borrow().win);
    let Some(h) = win.or_else(|| name.as_ref().and_then(|_| make())) else { return };
    let over = name.is_none();
    if over && SIGN.with(|s| s.borrow().button.is_none()) {
        return;
    }
    let k = scale(h);
    let (text, button) = match &name {
        Some(n) => (shortened(n, k), Some(say("sign-cut", &[]))),
        None => (say("sign-over", &[]), None),
    };
    SIGN.with(|s| {
        let mut s = s.borrow_mut();
        (s.win, s.text, s.button, s.down) = (Some(h), text, button, false);
    });
    place();
    unsafe {
        let _ = KillTimer(Some(h), T_OVER);
        if over {
            SetTimer(Some(h), T_OVER, OVER, None);
        }
    }
}
fn scale(h: HWND) -> i32 {
    unsafe { GetDpiForWindow(h) }.max(96) as i32
}
fn make() -> Option<HWND> {
    unsafe {
        let h = CreateWindowExW(WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW, CLASS, w!("Cookimote"), WS_POPUP, 0, 0, 1, 1, None, None, None, None).ok()?;
        paint_frame(h);
        let round = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(h, DWMWA_WINDOW_CORNER_PREFERENCE, &round as *const _ as *const _, 4);
        Some(h)
    }
}
pub(super) unsafe fn register(inst: HINSTANCE) {
    unsafe {
        let c = WNDCLASSEXW { cbSize: size_of::<WNDCLASSEXW>() as u32, lpfnWndProc: Some(proc), hInstance: inst, lpszClassName: CLASS, hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(), ..Default::default() };
        RegisterClassExW(&c);
    }
}
/// Another theme.
pub(super) fn dress() {
    if let Some(h) = SIGN.with(|s| s.borrow().win) {
        paint_frame(h);
        let _ = unsafe { InvalidateRect(Some(h), None, true) };
    }
}

fn font(k: i32) -> HFONT {
    unsafe { CreateFontW(-15 * k / 96, 0, 0, 0, FW_SEMIBOLD.0 as i32, 0, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, DEFAULT_PITCH.0 as u32, w!("Segoe UI Variable Text")) }
}
fn width(s: &str, k: i32) -> i32 {
    unsafe {
        let dc = GetDC(None);
        let f = font(k);
        let old = SelectObject(dc, f.into());
        let mut z = SIZE::default();
        let _ = GetTextExtentPoint32W(dc, &s.encode_utf16().collect::<Vec<_>>(), &mut z);
        SelectObject(dc, old);
        let _ = DeleteObject(f.into());
        ReleaseDC(None, dc);
        z.cx
    }
}
/// A long name gets shorter until all of it fits: what the sign is about has to be read to the end.
fn shortened(name: &str, k: i32) -> String {
    let whole = say("sign", &[name]);
    let room = (WIDEST - 3 * PAD - COOKIE) * k / 96 - button_width(&say("sign-cut", &[]), k);
    let c: Vec<char> = name.chars().collect();
    (0..c.len().saturating_sub(4)).map(|n| if n == 0 { whole.clone() } else { say("sign", &[&format!("{}…", c[..c.len() - n].iter().collect::<String>().trim_end())]) }).find(|t| width(t, k) <= room).unwrap_or(whole)
}
fn button_width(s: &str, k: i32) -> i32 {
    width(s, k) + 28 * k / 96
}

/// As wide as what it says, and where it was the last time: at first in the middle of the upper edge.
pub(super) fn place() {
    let Some((h, text, button)) = SIGN.with(|s| { let s = s.borrow(); s.win.map(|h| (h, s.text.clone(), s.button.clone())) }) else { return };
    unsafe {
        let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let own = app().cfg.get().sign.map(|p| POINT { x: p[0], y: p[1] });
        let there = own.map(|p| MonitorFromPoint(POINT { x: p.x + 40, y: p.y + 20 }, MONITOR_DEFAULTTONULL)).filter(|m| !m.is_invalid());
        let _ = GetMonitorInfoW(there.unwrap_or_else(|| MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY)), &mut i);
        let a = i.rcMonitor;
        // Once on its screen, so that it has the scale of that.
        let _ = SetWindowPos(h, Some(HWND_TOPMOST), a.left, a.top, 1, 1, SWP_NOACTIVATE);
        let k = scale(h);
        let px = |v: i32| v * k / 96;
        let (high, wide) = (px(HIGH), px(PAD + COOKIE + 10) + width(&text, k));
        let b = button.as_ref().map_or(0, |b| button_width(b, k));
        let all = wide + if b > 0 { px(12) + b + px(5) } else { px(PAD + 4) };
        let own = own.filter(|_| there.is_some());
        let x = own.map_or(a.left + (a.right - a.left - all) / 2, |p| p.x.clamp(a.left, (a.right - all).max(a.left)));
        let y = own.map_or(a.top + px(10), |p| p.y.clamp(a.top, a.bottom - high));
        SIGN.with(|s| s.borrow_mut().at = RECT { left: all - px(5) - b, top: (high - px(BUTTON)) / 2, right: all - px(5), bottom: (high + px(BUTTON)) / 2 });
        let _ = SetWindowPos(h, Some(HWND_TOPMOST), x, y, all, high, SWP_NOACTIVATE | SWP_SHOWWINDOW);
        let _ = InvalidateRect(Some(h), None, true);
    }
}

/// So much of a colour towards white, in hundredths.
fn lighter(c: COLORREF, n: u32) -> COLORREF {
    let one = |v: u32| v + (255 - v) * n / 100;
    COLORREF(one(c.0 & 0xff) | one(c.0 >> 8 & 0xff) << 8 | one(c.0 >> 16 & 0xff) << 16)
}
/// A box with round corners and smooth edges. Windows' own drawing has no smooth ones.
unsafe fn round_box(px: &mut [u32], w: i32, r: RECT, radius: f32, c: COLORREF, on: COLORREF) {
    let (cx, cy) = ((r.left + r.right) as f32 / 2.0, (r.top + r.bottom) as f32 / 2.0);
    let (hx, hy) = ((r.right - r.left) as f32 / 2.0 - radius, (r.bottom - r.top) as f32 / 2.0 - radius);
    for y in r.top..r.bottom {
        for x in r.left..r.right {
            let (dx, dy) = (((x as f32 + 0.5 - cx).abs() - hx).max(0.0), ((y as f32 + 0.5 - cy).abs() - hy).max(0.0));
            let part = (radius - dx.hypot(dy) + 0.5).clamp(0.0, 1.0);
            let mix = |s: u32| ((c.0 >> s & 0xff) as f32 * part + (on.0 >> s & 0xff) as f32 * (1.0 - part)).round() as u32;
            if let Some(p) = px.get_mut((y * w + x) as usize) {
                *p = mix(0) << 16 | mix(8) << 8 | mix(16);
            }
        }
    }
}
unsafe fn paint(h: HWND) {
    unsafe {
        let mut p = PAINTSTRUCT::default();
        let to = BeginPaint(h, &mut p);
        let mut r = RECT::default();
        let _ = GetClientRect(h, &mut r);
        let (w, high, k) = (r.right, r.bottom, scale(h));
        let info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -high, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut bits = std::ptr::null_mut();
        let dc = CreateCompatibleDC(Some(to));
        if let Ok(b) = CreateDIBSection(Some(to), &info, DIB_RGB_COLORS, &mut bits, None, 0) {
            let old = SelectObject(dc, b.into());
            let [bar, line, letters] = frame();
            let px = std::slice::from_raw_parts_mut(bits as *mut u32, (w * high) as usize);
            px.fill((bar.0 & 0xff) << 16 | bar.0 & 0xff00 | bar.0 >> 16);
            SIGN.with(|s| {
                let s = s.borrow();
                if s.button.is_some() {
                    round_box(px, w, s.at, 10.0 * k as f32 / 96.0, lighter(line, if s.down { 30 } else if s.over { 16 } else { 0 }), bar);
                }
                let z = COOKIE * k / 96;
                let _ = DrawIconEx(dc, PAD * k / 96, (high - z) / 2, icon(z), z, z, 0, None, DI_NORMAL);
                let f = font(k);
                let before = SelectObject(dc, f.into());
                SetBkMode(dc, TRANSPARENT);
                SetTextColor(dc, lighter(letters, 55));
                let put = |t: &str, mut r: RECT, how: DRAW_TEXT_FORMAT| {
                    let mut t: Vec<u16> = t.encode_utf16().collect();
                    DrawTextW(dc, &mut t, &mut r, how | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX);
                };
                put(&s.text, RECT { left: (PAD + COOKIE + 10) * k / 96, top: 0, right: if s.button.is_some() { s.at.left } else { w }, bottom: high }, DT_LEFT);
                if let Some(b) = &s.button {
                    put(b, s.at, DT_CENTER);
                }
                SelectObject(dc, before);
                let _ = DeleteObject(f.into());
            });
            let _ = BitBlt(to, 0, 0, w, high, Some(dc), 0, 0, SRCCOPY);
            SelectObject(dc, old);
            let _ = DeleteObject(b.into());
        }
        let _ = DeleteDC(dc);
        let _ = EndPaint(h, &p);
    }
}

unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let at = POINT { x: l.0 as i16 as i32, y: (l.0 >> 16) as i16 as i32 };
    let inside = || SIGN.with(|s| s.try_borrow().is_ok_and(|s| s.button.is_some() && (s.at.left..s.at.right).contains(&at.x) && (s.at.top..s.at.bottom).contains(&at.y)));
    let change = |f: &dyn Fn(&mut Sign)| {
        SIGN.with(|s| f(&mut s.borrow_mut()));
        let _ = unsafe { InvalidateRect(Some(h), None, true) };
    };
    unsafe {
        match m {
            WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
            WM_ERASEBKGND => return LRESULT(1),
            WM_PAINT => paint(h),
            WM_LBUTTONDOWN => {
                SetCapture(h);
                let on = inside();
                change(&|s| (s.down, s.held) = (on, (!on).then_some(at)));
            }
            WM_MOUSEMOVE => {
                if let Some(from) = SIGN.with(|s| s.borrow().held) {
                    let mut r = RECT::default();
                    let _ = GetWindowRect(h, &mut r);
                    let _ = SetWindowPos(h, Some(HWND_TOPMOST), r.left + at.x - from.x, r.top + at.y - from.y, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE);
                    return LRESULT(0);
                }
                let on = inside();
                if SIGN.with(|s| s.borrow().over) != on {
                    change(&|s| s.over = on);
                    let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 };
                    let _ = TrackMouseEvent(&mut t);
                }
            }
            WM_MOUSELEAVE => change(&|s| s.over = false),
            WM_LBUTTONUP => {
                let _ = ReleaseCapture();
                let (cut, moved) = SIGN.with(|s| (s.borrow().down && inside(), s.borrow().held.is_some()));
                change(&|s| (s.down, s.held) = (false, None));
                if moved {
                    let mut r = RECT::default();
                    let _ = GetWindowRect(h, &mut r);
                    app().cfg.get().sign = Some([r.left, r.top]);
                    app().save();
                }
                if cut {
                    app().cut();
                }
            }
            WM_DPICHANGED => place(),
            WM_TIMER if w.0 == T_OVER => {
                let _ = KillTimer(Some(h), T_OVER);
                SIGN.with(|s| *s.borrow_mut() = Sign::default());
                let _ = DestroyWindow(h);
            }
            _ => return DefWindowProcW(h, m, w, l),
        }
    }
    LRESULT(0)
}
