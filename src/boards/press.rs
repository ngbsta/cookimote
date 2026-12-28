//! What a button does. In the files a step is written like this:
//!
//! | Step | What happens |
//! | --- | --- |
//! | `c,v` | A key, with Ctrl (`c`), Alt (`a`), Shift (`s`) or the Windows key (`w`) held. The names of the keys stand in src/keys.rs. |
//! | `=Numpad7` | The key in this place of a real keyboard, by the name that web standards have for it. |
//! | `'%` | Writes what follows. |
//! | `{}` | Writes what somebody has typed on the phone. |
//! | `!https://…` | Opens an address, a file or a program on the PC. Only remotes that somebody has made for himself have that. |
//! | `@outs` | Opens something on the phone, and does nothing here. |
use super::{find, made, seen, Does, Goes};
use crate::geom::Aim;
use crate::keys::{self, Key};
use crate::plat;
use crate::session::Session;
use serde_json::json;
use std::thread::sleep;
use std::time::Duration;

#[derive(Debug, PartialEq)]
pub(super) enum Step<'a> {
    Tap(&'a str, &'a str),
    Place(u16),
    Write(&'a str),
    Typed,
    Start(&'a str),
    Opens(&'a str),
}
/// None if nobody understands it.
fn step(s: &str) -> Option<Step<'_>> {
    Some(match s.chars().next()? {
        '@' => Step::Opens(&s[1..]),
        '\'' => Step::Write(&s[1..]),
        '!' => Step::Start(&s[1..]),
        '=' => Step::Place(keys::place(&s[1..])?),
        '{' => (s == "{}").then_some(Step::Typed)?,
        _ => {
            let (mods, key) = s.split_once(',')?;
            keys::vk(key)?;
            Step::Tap(mods, key)
        }
    })
}
/// The steps one after the other. None if one of them makes no sense.
pub(super) fn does(d: &Does) -> Option<Vec<Step<'_>>> {
    match d {
        Does::One(s) => Some(vec![step(s)?]),
        Does::More(l) => l.iter().map(|s| step(s)).collect(),
    }
}
/// What of the phone's own it opens, or nothing.
pub(super) fn opens(d: &Does) -> &str {
    match d {
        Does::One(s) => s.strip_prefix('@').unwrap_or(""),
        Does::More(_) => "",
    }
}

/// A button was pressed: "board,button", and whatever was typed into a field after that.
pub fn press(s: &Session, what: &str) {
    let mut l = what.splitn(3, ',');
    let (id, button, typed) = (l.next().unwrap_or(""), l.next().unwrap_or(""), l.next().unwrap_or(""));
    let Some(board) = find(id) else { return };
    if let Some(which) = board.made() {
        return made::press(which, s, button, typed);
    }
    if button == "+" {
        let ok = super::own::start(&board, typed);
        s.out.json(&json!({"t": "started", "ok": ok}));
        return seen::soon();
    }
    let windows = plat::open_programs();
    let goes = board.goes(&windows, &s.board.chosen(id));
    let Some(steps) = board.does_in(&goes).get(button).and_then(does) else { return };
    if let Goes::To(p, w) = goes {
        // Never into another program. Whoever looks at the phone would not notice.
        if !w.front && !plat::bring(w.id) {
            s.out.json(&json!({"t": "missed", "name": p.name}));
            return;
        }
    }
    for (i, step) in steps.iter().enumerate() {
        if i > 0 {
            sleep(Duration::from_millis(40));
        }
        take(s, step, typed);
    }
    s.barred(Aim::Keys);
    seen::soon();
}
fn take(s: &Session, step: &Step, typed: &str) {
    match step {
        Step::Tap(mods, key) => s.tap(mods, key),
        Step::Place(place) => {
            let k = Key { place: *place, means: None };
            plat::press(k, true);
            plat::press(k, false);
        }
        Step::Write(t) => plat::text(t),
        Step::Typed => plat::text(typed),
        Step::Start(what) => {
            let ok = plat::open(what);
            s.out.json(&json!({"t": "started", "ok": ok}));
        }
        Step::Opens(_) => {}
    }
}
