//! The windows with the screens of other PCs, one for each. The page in it says when there is something to see, and also draws the bar that would otherwise be the title of the window:
//! Windows lets it do that, and still moves, enlarges and snaps the window as any other. See web/remote.
use super::ui::{frame, paint_frame, run, window_icons};
use super::web::{Page, Web, MISSING};
use super::{shell, sys, wide};
use crate::app::app;
use crate::util::Lock;
use serde_json::{json, Map, Value};
use std::cell::RefCell;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const CLASS: PCWSTR = w!("CookimoteScreen");
/// At the top so much of the window is not the page's, at 100% scale. It looks like a part of the bar, and there the window can be made taller or lower.
const RIM: i32 = 5;
const T_END: usize = 1;
/// The bar of the page, with that.
const BAR: i32 = 44;
const STYLE: WINDOW_STYLE = WINDOW_STYLE(WS_OVERLAPPEDWINDOW.0 | WS_CLIPCHILDREN.0);

#[derive(Clone)]
struct Far {
    id: String,
    win: HWND,
    web: Web,
    /// It covers a whole screen, and this is where it was before.
    whole: Option<WINDOWPLACEMENT>,
    /// Nobody has ever said where it is to be.
    new: bool,
    /// How often its page had to be started again.
    tries: u32,
}
thread_local! { static ALL: RefCell<Vec<Far>> = const { RefCell::new(Vec::new()) }; }

fn by_id(id: &str) -> Option<Far> {
    ALL.with(|a| a.borrow().iter().find(|f| f.id == id).cloned())
}
fn by_window(h: HWND) -> Option<Far> {
    ALL.with(|a| a.try_borrow().ok()?.iter().find(|f| f.win == h).cloned())
}
fn change(id: &str, f: impl FnOnce(&mut Far)) {
    ALL.with(|a| a.borrow_mut().iter_mut().find(|x| x.id == id).map(f));
}
/// The windows are only ever touched on the thread that they belong to.
fn on(id: &str, f: impl FnOnce(&str) + Send + 'static) {
    let id = id.to_string();
    run(move || f(&id));
}

/// Opens one. Nobody sees it yet.
pub fn open_far(id: &str, take: bool) {
    on(id, move |id| open(id, take));
}
/// There is something to see, or somebody wants to go back to it.
pub fn show_far(id: &str) {
    on(id, |id| {
        let Some(f) = by_id(id) else { return };
        unsafe {
            if !IsWindowVisible(f.win).as_bool() {
                let large = kept(id)["large"] == true;
                let _ = ShowWindow(f.win, if large { SW_SHOWMAXIMIZED } else { SW_SHOWNORMAL });
            } else if IsIconic(f.win).as_bool() {
                let _ = ShowWindow(f.win, SW_RESTORE);
            }
            let _ = SetForegroundWindow(f.win);
        }
        f.web.focus();
    });
}
/// `now`: its page has nothing left to say. Otherwise it still tells the other PC that it goes, and nobody sees that.
pub fn close_far(id: &str, now: bool) {
    on(id, move |id| if now { close(id) } else { leave(id) });
}
fn leave(id: &str) {
    let Some(f) = by_id(id) else { return };
    remember(&f);
    unsafe {
        let _ = ShowWindow(f.win, SW_HIDE);
        SetTimer(Some(f.win), T_END, 500, None);
    }
    app().far_say(id, &json!({"t": "leave"}));
}
pub fn small_far(id: &str) {
    on(id, |id| {
        if let Some(f) = by_id(id) {
            let _ = unsafe { ShowWindow(f.win, SW_MINIMIZE) };
        }
    });
}
/// How large the screen over there is. A window that has no place yet is made to fit.
pub fn size_far(id: &str, w: u64, h: u64) {
    on(id, move |id| {
        if let Some(f) = by_id(id).filter(|f| f.new && w > 0 && h > 0) {
            fit(f.win, w as f64, h as f64);
            change(id, |f| f.new = false);
        }
    });
}
/// Another theme.
pub(super) fn dress() {
    for f in ALL.with(|a| a.borrow().clone()) {
        paint_frame(f.win);
        f.web.background();
        let _ = unsafe { InvalidateRect(Some(f.win), None, true) };
    }
}
/// Nobody is at this PC any more: it is locked, or goes to sleep.
pub(super) fn away(v: bool) {
    app().fars_say(&json!({"t": "away", "v": v}));
}

pub(super) unsafe fn register(inst: HINSTANCE) {
    unsafe {
        let c = WNDCLASSEXW { cbSize: size_of::<WNDCLASSEXW>() as u32, lpfnWndProc: Some(proc), hInstance: inst, lpszClassName: CLASS, hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(), ..Default::default() };
        RegisterClassExW(&c);
    }
}

/// What is remembered about this window.
fn kept(id: &str) -> Value {
    app().device(id).and_then(|d| d.pc).map(|m| m.window).unwrap_or_default()
}
fn keep(id: &str, l: &[(&str, Value)]) {
    let new: Map<String, Value> = l.iter().map(|(k, v)| (k.to_string(), v.clone())).collect();
    app().mate(id, |d| {
        if let Some(m) = &mut d.pc {
            m.keep(&new);
        }
    });
}

fn open(id: &str, take: bool) {
    if by_id(id).is_some() {
        return show_far(id);
    }
    let name = wide(&app().device(id).map(|d| d.name).unwrap_or_default());
    // Where it was the last time, if there still is a screen.
    let at = kept(id)["at"].as_array().map(|a| a.iter().filter_map(|v| v.as_i64().map(|v| v as i32)).collect::<Vec<_>>());
    let at = at.filter(|a| a.len() == 4 && a[2] > 0 && a[3] > 0).map(|a| RECT { left: a[0], top: a[1], right: a[0] + a[2], bottom: a[1] + a[3] }).filter(|r| !unsafe { MonitorFromRect(r, MONITOR_DEFAULTTONULL) }.is_invalid());
    let r = at.unwrap_or(RECT { left: CW_USEDEFAULT, top: 0, right: CW_USEDEFAULT, bottom: 0 });
    let (w, h) = if at.is_some() { (r.right - r.left, r.bottom - r.top) } else { (CW_USEDEFAULT, 0) };
    let Ok(win) = (unsafe { CreateWindowExW(WINDOW_EX_STYLE(0), CLASS, PCWSTR(name.as_ptr()), STYLE, r.left, r.top, w, h, None, None, None, None) }) else { return };
    ALL.with(|a| a.borrow_mut().push(Far { id: id.into(), win, web: Web::default(), whole: None, new: at.is_none(), tries: 0 }));
    if at.is_none() {
        fit(win, 16.0, 9.0);
    }
    // From now on it is known here, and Windows asks once more how much of it is a frame.
    let _ = unsafe { SetWindowPos(win, None, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED) };
    paint_frame(win);
    unsafe { window_icons(win) };
    load(id, take);
}
/// In the middle of the screen where the other windows are, and as large as it takes to show all of it without anything black around it.
fn fit(win: HWND, w: f64, h: f64) {
    unsafe {
        let mut p = POINT::default();
        let _ = GetCursorPos(&mut p);
        let mon = MonitorFromPoint(p, MONITOR_DEFAULTTOPRIMARY);
        let (mut dx, mut dy) = (96, 96);
        let _ = GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
        let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let _ = GetMonitorInfoW(mon, &mut i);
        let a = i.rcWork;
        let (aw, ah) = ((a.right - a.left) as f64, (a.bottom - a.top) as f64);
        let bar = (BAR * dx as i32 / 96) as f64;
        let k = (aw * 0.84 / w).min((ah * 0.88 - bar) / h).min(1.0);
        // The edges at the sides and below belong to Windows, and nobody sees them.
        let edge = edge(dx) as f64;
        let (fw, fh) = ((w * k).round() + edge * 2.0, (h * k).round() + bar + edge);
        let (x, y) = (a.left as f64 + (aw - fw) / 2.0, a.top as f64 + (ah - fh) / 2.0);
        let _ = SetWindowPos(win, None, x as i32, y as i32, fw as i32, fh as i32, SWP_NOZORDER | SWP_NOACTIVATE);
    }
}
fn edge(dpi: u32) -> i32 {
    unsafe { GetSystemMetricsForDpi(SM_CXSIZEFRAME, dpi) + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi) }
}

/// Puts the page into the window.
fn load(id: &str, take: bool) {
    let Some(f) = by_id(id) else { return };
    let url = format!("http://127.0.0.1:{}/far?t={}&far={id}{}", app().ports.get().last().copied().unwrap_or(80), app().pc_token, if take { "&take=1" } else { "" });
    let (me, tab) = (id.to_string(), url.clone());
    let web = Web::open(f.win, url, move |p| match p {
        Page::Shown => rim(&me),
        Page::Whole(v) => whole(&me, v),
        Page::Files(l) => shell::chosen_for(&me, l),
        Page::Title(t) => {
            if let Some(f) = by_id(&me).filter(|_| !t.is_empty()) {
                let t = wide(&t);
                let _ = unsafe { SetWindowTextW(f.win, PCWSTR(t.as_ptr())) };
            }
        }
        // The last one may still be closing, or Windows has just updated it: a moment later it works.
        Page::Failed(why) if why != MISSING && by_id(&me).is_some_and(|f| f.tries < 3) => {
            change(&me, |f| f.tries += 1);
            let id = me.clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(700));
                on(&id, move |id| {
                    if let Some(f) = by_id(id) {
                        f.web.close();
                        load(id, take);
                    }
                });
            });
        }
        // The same page works in the browser, as far as a browser allows.
        Page::Failed(why) => {
            app().event("no-webview", &[&why]);
            sys::open(&tab);
            close_far(&me, true);
        }
    });
    change(id, |f| f.web = web);
}

/// What is left free above the page right now. A window that is as large as the screen cannot be made larger at the top.
fn above(f: &Far) -> i32 {
    if f.whole.is_some() || unsafe { IsZoomed(f.win) }.as_bool() { 0 } else { RIM * unsafe { GetDpiForWindow(f.win) }.max(96) as i32 / 96 }
}
/// The page makes its bar lower by that.
fn rim(id: &str) {
    if let Some(f) = by_id(id) {
        let n = above(&f);
        f.web.resize(f.win, n);
        app().far_say(id, &json!({"t": "rim", "v": if n > 0 { RIM } else { 0 }}));
    }
}

/// The page has gone over the whole screen, or comes back from there.
fn whole(id: &str, on: bool) {
    let Some(f) = by_id(id).filter(|f| f.whole.is_some() != on) else { return };
    unsafe {
        if on {
            let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
            let _ = GetWindowPlacement(f.win, &mut p);
            change(id, |f| f.whole = Some(p));
            let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            let _ = GetMonitorInfoW(MonitorFromWindow(f.win, MONITOR_DEFAULTTONEAREST), &mut i);
            let r = i.rcMonitor;
            SetWindowLongW(f.win, GWL_STYLE, (WS_POPUP | WS_VISIBLE | WS_CLIPCHILDREN | WS_MINIMIZEBOX | WS_SYSMENU).0 as i32);
            let _ = SetWindowPos(f.win, Some(HWND_TOP), r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_FRAMECHANGED | SWP_NOOWNERZORDER);
        } else {
            let p = f.whole;
            change(id, |f| f.whole = None);
            SetWindowLongW(f.win, GWL_STYLE, (STYLE | WS_VISIBLE).0 as i32);
            if let Some(p) = p {
                let _ = SetWindowPlacement(f.win, &p);
            }
            let _ = SetWindowPos(f.win, None, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOOWNERZORDER | SWP_FRAMECHANGED);
        }
    }
    rim(id);
}

/// Writes down where the window is, for the next time.
fn remember(f: &Far) {
    let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
    if f.new || unsafe { !IsWindowVisible(f.win).as_bool() || GetWindowPlacement(f.win, &mut p).is_err() } {
        return;
    }
    let p = f.whole.unwrap_or(p);
    let mut r = p.rcNormalPosition;
    // Windows counts this from the corner that the taskbar leaves free, and everything else from the corner of the screen.
    let mut a = RECT::default();
    let _ = unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut a as *mut _ as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) };
    (r.left, r.right, r.top, r.bottom) = (r.left + a.left, r.right + a.left, r.top + a.top, r.bottom + a.top);
    let large = p.showCmd == SW_SHOWMAXIMIZED.0 as u32 || p.showCmd == SW_SHOWMINIMIZED.0 as u32 && p.flags.contains(WPF_RESTORETOMAXIMIZED);
    keep(&f.id, &[("at", json!([r.left, r.top, r.right - r.left, r.bottom - r.top])), ("large", json!(large))]);
}

/// Its browser ends with it and gives its memory back.
fn close(id: &str) {
    let Some(f) = by_id(id) else { return };
    remember(&f);
    ALL.with(|a| a.borrow_mut().retain(|x| x.id != id));
    f.web.close();
    let _ = unsafe { DestroyWindow(f.win) };
}

unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        let Some(f) = by_window(h) else { return DefWindowProcW(h, m, w, l) };
        match m {
            // Only the title goes away. The edges at the sides and below stay as Windows makes them: nobody sees them, but one can pull at them.
            WM_NCCALCSIZE if w.0 == 1 && f.whole.is_none() => {
                let p = l.0 as *mut NCCALCSIZE_PARAMS;
                let top = (*p).rgrc[0].top;
                let r = DefWindowProcW(h, m, w, l);
                (*p).rgrc[0].top = top + if IsZoomed(h).as_bool() { edge(GetDpiForWindow(h)) } else { 0 };
                return r;
            }
            WM_NCHITTEST => {
                let r = DefWindowProcW(h, m, w, l);
                let mut p = POINT { x: l.0 as i16 as i32, y: (l.0 >> 16) as i16 as i32 };
                let _ = ScreenToClient(h, &mut p);
                if r.0 != HTCLIENT as isize || p.y >= above(&f) {
                    return r;
                }
                let mut c = RECT::default();
                let _ = GetClientRect(h, &mut c);
                let corner = 3 * RIM * GetDpiForWindow(h).max(96) as i32 / 96;
                return LRESULT(if p.x < corner { HTTOPLEFT } else if p.x > c.right - corner { HTTOPRIGHT } else { HTTOP } as isize);
            }
            WM_ERASEBKGND => return LRESULT(1),
            WM_PAINT => {
                let mut p = PAINTSTRUCT::default();
                let dc = BeginPaint(h, &mut p);
                let mut r = RECT::default();
                let _ = GetClientRect(h, &mut r);
                let b = CreateSolidBrush(frame()[0]);
                FillRect(dc, &r, b);
                let _ = DeleteObject(b.into());
                let _ = EndPaint(h, &p);
            }
            // Nobody looks at what is only a button on the taskbar, so nothing has to be drawn. The page notices by itself.
            WM_SIZE if w.0 == SIZE_MINIMIZED as usize => f.web.visible(false),
            WM_SIZE => {
                f.web.back(h);
                rim(&f.id);
                let _ = InvalidateRect(Some(h), None, true);
            }
            WM_MOVE => f.web.moved(),
            WM_EXITSIZEMOVE => {
                change(&f.id, |f| f.new = false);
                if let Some(f) = by_window(h) {
                    remember(&f);
                }
            }
            WM_SETFOCUS => f.web.focus(),
            WM_GETMINMAXINFO => {
                let k = GetDpiForWindow(h).max(96) as i32;
                (*(l.0 as *mut MINMAXINFO)).ptMinTrackSize = POINT { x: 500 * k / 96, y: 320 * k / 96 };
            }
            WM_DPICHANGED if f.whole.is_none() => {
                let r = &*(l.0 as *const RECT);
                let _ = SetWindowPos(h, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE);
                window_icons(h);
            }
            // Alt and the space bar would open the menu of this window. They are meant for the other PC, and the page hears the end of them, see web/remote/keys.js.
            WM_SYSCOMMAND if w.0 as u32 & 0xfff0 == SC_KEYMENU && l.0 == b' ' as isize => {}
            WM_CLOSE => leave(&f.id),
            WM_TIMER if w.0 == T_END => close(&f.id),
            _ => return DefWindowProcW(h, m, w, l),
        }
    }
    LRESULT(0)
}
