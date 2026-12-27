//! What each phone has open of the remotes, and telling it when something about that changes: another program is in front, the slides have begun.
//! The windows are only looked at while somebody sees a remote or the menu.
use super::{all, find, Program};
use crate::app::app;
use crate::geom::Open;
use crate::plat;
use crate::session::Session;
use crate::util::Lock;
use serde_json::{json, Value};
use std::sync::{Condvar, Mutex};
use std::time::Duration;

/// How often there is a look at the windows.
const EVERY: Duration = Duration::from_millis(400);

/// What one phone has open.
#[derive(Default)]
pub struct Mine(Mutex<State>);
#[derive(Default)]
struct State {
    lang: String,
    /// The remote that it shows, and the program that somebody has chosen for it.
    id: String,
    chosen: String,
    /// The menu can be seen.
    menu: bool,
    /// What it was told last, about the remote and about what fits right now.
    said: String,
    fits: Value,
}
impl Mine {
    /// It speaks this language from now on, and wants to know what there is.
    pub fn speak(&self, s: &Session, lang: &str) {
        let lang = crate::lang::known(lang).unwrap_or("en");
        {
            let mut m = self.0.get();
            m.lang = lang.into();
            m.said.clear();
        }
        s.out.json(&json!({"t": "boards", "l": super::list(lang)}));
        soon();
    }
    /// The list has changed.
    pub fn again(&self, s: &Session) {
        let lang = self.0.get().lang.clone();
        if !lang.is_empty() {
            self.speak(s, &lang);
        }
    }
    /// It shows this one now, or none.
    pub fn show(&self, s: &Session, id: &str, chosen: &str) {
        if id == "files" {
            super::folders_shown(s);
        }
        let mut m = self.0.get();
        m.id = find(id).map(|b| b.id.clone()).unwrap_or_default();
        m.chosen = chosen.into();
        m.said.clear();
        drop(m);
        soon();
    }
    pub fn menu(&self, open: bool) {
        let mut m = self.0.get();
        m.menu = open;
        m.fits = Value::Null;
        drop(m);
        soon();
    }
    pub fn chosen(&self, id: &str) -> String {
        let m = self.0.get();
        if m.id == id { m.chosen.clone() } else { String::new() }
    }
    pub fn lang(&self) -> String {
        self.0.get().lang.clone()
    }
    fn wants(&self) -> bool {
        let m = self.0.get();
        m.menu || !m.id.is_empty()
    }
    fn tell(&self, s: &Session, windows: &[Open]) {
        let mut m = self.0.get();
        if let Some(b) = find(&m.id) {
            let v = b.describe(s, windows, &m.chosen, &m.lang);
            let text = v.to_string();
            if text != m.said {
                s.out.text(&text);
                m.said = text;
            }
        }
        if m.menu {
            let v = fits(windows);
            if v != m.fits {
                s.out.json(&v);
                m.fits = v;
            }
        }
    }
}

/// The remote for what is in front right now. What is known by its title is more to the point than the browser that it runs in.
fn fits(windows: &[Open]) -> Value {
    let Some(w) = windows.iter().find(|w| w.front) else { return json!({"t": "fits"}) };
    let of = |p: &&Program| p.is(w);
    let own = super::own::all();
    let l: Vec<(&str, &Program)> = own.iter().map(|b| &**b).chain(all()).filter_map(|b| Some((b.id.as_str(), b.programs.iter().find(of)?))).collect();
    let best = l.iter().find(|x| !x.1.title.is_empty()).or(l.first());
    match best {
        Some((id, p)) => json!({"t": "fits", "id": id, "name": p.name}),
        None => json!({"t": "fits"}),
    }
}

/// Whether somebody looks at the windows already, and whether there is a reason to do it at once.
static WATCH: Mutex<(bool, bool)> = Mutex::new((false, false));
static BELL: Condvar = Condvar::new();
/// Something may have changed.
pub fn soon() {
    let mut w = WATCH.get();
    w.1 = true;
    BELL.notify_one();
    if !w.0 {
        let run = || {
            if std::panic::catch_unwind(watch).is_err() {
                WATCH.get().0 = false;
            }
        };
        w.0 = std::thread::Builder::new().name("boards".into()).stack_size(512 << 10).spawn(run).is_ok();
    }
}
/// Until nobody sees a remote any more.
fn watch() {
    loop {
        let mut w = WATCH.get();
        if !w.1 {
            w = BELL.wait_timeout(w, EVERY).unwrap_or_else(|e| e.into_inner()).0;
        }
        w.1 = false;
        drop(w);
        let l: Vec<_> = app().phones().into_iter().filter(|s| s.board.wants()).collect();
        if !l.is_empty() {
            let windows = plat::open_programs();
            l.iter().for_each(|s| s.board.tell(s, &windows));
            continue;
        }
        let mut w = WATCH.get();
        // Somebody may have come in this moment.
        if !w.1 {
            w.0 = false;
            return;
        }
    }
}
