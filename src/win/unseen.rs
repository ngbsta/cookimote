//! Pages that work where nobody sees them: one for each other PC that files go to while no window of ours shows its screen, see carry.rs.
use super::ui::run;
use super::web::{Page, Web};
use crate::app::app;
use crate::carry;
use crate::util::Lock;
use std::cell::RefCell;
use windows::core::w;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, WS_EX_TOOLWINDOW, WS_POPUP};

thread_local! { static ALL: RefCell<Vec<(String, HWND, Web)>> = const { RefCell::new(Vec::new()) }; }

pub fn open_unseen(id: &str) {
    let id = id.to_string();
    run(move || open(&id));
}
pub fn close_unseen(id: &str) {
    let id = id.to_string();
    run(move || close(&id));
}

fn open(id: &str) {
    if ALL.with(|a| a.borrow().iter().any(|x| x.0 == id)) {
        return;
    }
    // A page wants a window. This one is never shown.
    let Ok(win) = (unsafe { CreateWindowExW(WS_EX_TOOLWINDOW, w!("STATIC"), None, WS_POPUP, 0, 0, 16, 16, None, None, None, None) }) else { return carry::ends(id) };
    ALL.with(|a| a.borrow_mut().push((id.into(), win, Web::default())));
    let url = format!("http://127.0.0.1:{}/unseen?t={}&unseen={id}", app().ports.get().last().copied().unwrap_or(80), app().pc_token);
    let me = id.to_string();
    let web = Web::open(win, url, move |p| {
        if let Page::Failed(why) = p {
            crate::log::line("remote", &format!("the page for files did not work: {}", crate::log::harmless(&why)));
            close_unseen(&me);
            carry::ends(&me);
        }
    });
    ALL.with(|a| {
        if let Some(x) = a.borrow_mut().iter_mut().find(|x| x.0 == id) {
            x.2 = web;
        }
    });
}
fn close(id: &str) {
    let found = ALL.with(|a| {
        let mut a = a.borrow_mut();
        a.iter().position(|x| x.0 == id).map(|i| a.remove(i))
    });
    if let Some((_, win, web)) = found {
        web.close();
        let _ = unsafe { DestroyWindow(win) };
    }
}
