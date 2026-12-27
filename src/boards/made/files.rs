//! The shared folders. A phone walks through them and has a file opened here. It says a number for the folder that it sees and one for the thing in it, never a name or a path (see shares.rs).
//! Where it is stays known when the line breaks or the phone sleeps. What is on the disk is only looked at when somebody opens a folder, and never on the thread that moves the mouse.
use super::{Made, Words};
use crate::app::app;
use crate::session::Session;
use crate::shares::{self, Item, Share};
use crate::util::Lock;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::ffi::OsString;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// So many go to the phone at once, the rest when somebody comes near the end.
const PIECE: usize = 120;
/// How long is spent on saying how much is in each folder.
const COUNTS: Duration = Duration::from_millis(250);
const FULL: usize = 1000;
/// Who has not looked for so long begins at the top again.
const FORGET: Duration = Duration::from_secs(30 * 60);

/// Where somebody is: one of the shared folders, and the way from there. None: all of them.
type At = Option<(String, Vec<OsString>)>;
struct Row {
    item: Item,
    /// For a list of the shared folders themselves.
    share: String,
    holds: Option<usize>,
}
struct List {
    /// The number that the phone gets for it. A list that has changed has another one.
    no: u64,
    at: At,
    rows: Vec<Row>,
}
#[derive(Default)]
struct Place {
    list: Option<Arc<List>>,
    /// The one that is being looked for. Only that counts when it comes.
    turn: u64,
    used: Option<Instant>,
}
static PLACES: Mutex<Option<HashMap<String, Place>>> = Mutex::new(None);
static COUNTER: AtomicU64 = AtomicU64::new(1);
/// A disk that does not answer must not cost more than a few threads.
static BUSY: AtomicUsize = AtomicUsize::new(0);
const THREADS: usize = 8;

fn place<T>(who: &str, f: impl FnOnce(&mut Place) -> T) -> T {
    let mut l = PLACES.get();
    let l = l.get_or_insert_with(HashMap::new);
    l.retain(|k, p| k == who || p.used.is_some_and(|t| t.elapsed() < FORGET));
    let p = l.entry(who.into()).or_default();
    p.used = Some(Instant::now());
    f(p)
}
fn aside(f: impl FnOnce() + Send + 'static) {
    if BUSY.fetch_add(1, Relaxed) >= THREADS {
        BUSY.fetch_sub(1, Relaxed);
        return;
    }
    struct Done;
    impl Drop for Done {
        fn drop(&mut self) {
            BUSY.fetch_sub(1, Relaxed);
        }
    }
    let done = Done;
    let _ = std::thread::Builder::new().name("folders".into()).stack_size(512 << 10).spawn(move || {
        let _done = done;
        f();
    });
}

/// Looks for what is there and shows it as soon as it is known.
fn go(who: &str, at: At) {
    let turn = COUNTER.fetch_add(1, Relaxed);
    place(who, |p| p.turn = turn);
    let who = who.to_string();
    aside(move || {
        // A folder that is gone or closed leads back to the start.
        let rows = at.as_ref().and_then(|(id, way)| look(&shares::open(id)?, way));
        let at = if rows.is_some() { at } else { None };
        let rows = rows.unwrap_or_else(top);
        place(&who, |p| {
            if p.turn != turn {
                return;
            }
            let same = |l: &List| l.at == at && l.rows.len() == rows.len() && l.rows.iter().zip(&rows).all(|(a, b)| a.item == b.item && a.share == b.share && a.holds == b.holds);
            if !p.list.as_deref().is_some_and(same) {
                p.list = Some(Arc::new(List { no: COUNTER.fetch_add(1, Relaxed), at, rows }));
            }
        });
        super::super::seen::soon();
    });
}
fn top() -> Vec<Row> {
    let t0 = Instant::now();
    let open = shares::all().into_iter().filter(|s| s.on);
    open.map(|s| Row { holds: holds(&s, &[], t0), item: Item { name: s.name.into(), folder: true, size: 0 }, share: s.id }).collect()
}
fn look(s: &Share, way: &[OsString]) -> Option<Vec<Row>> {
    let l = shares::list(s, way)?;
    let t0 = Instant::now();
    let holds = |i: &Item| if i.folder { holds(s, &[way, std::slice::from_ref(&i.name)].concat(), t0) } else { None };
    Some(l.into_iter().map(|item| Row { holds: holds(&item), item, share: String::new() }).collect())
}
fn holds(s: &Share, way: &[OsString], since: Instant) -> Option<usize> {
    if since.elapsed() < COUNTS { shares::count(s, way, FULL) } else { None }
}

/// The shared folders are others now. Whoever is in one that was closed does not see it any more, from this moment on.
pub fn changed() {
    let mut out = Vec::new();
    if let Some(l) = PLACES.get().as_mut() {
        for (who, p) in l.iter_mut() {
            let shut = p.list.as_ref().is_none_or(|l| l.at.as_ref().is_none_or(|a| shares::open(&a.0).is_none()));
            if shut {
                p.list = None;
                out.push(who.clone());
            }
        }
    }
    out.iter().for_each(|w| go(w, None));
    super::super::seen::soon();
}
/// Somebody looks at it, again perhaps: it may have changed meanwhile.
pub fn shown(s: &Session) {
    let who = who(s);
    let at = place(&who, |p| p.list.as_ref().and_then(|l| l.at.clone()));
    go(&who, at);
}
/// Devices from before 3.0 have no name of their own.
fn who(s: &Session) -> String {
    if s.device.is_empty() { format!("#{}", s.id) } else { s.device.clone() }
}

fn row(l: &List, i: usize, w: &Words) -> Value {
    let r = &l.rows[i];
    let name = r.item.name.to_string_lossy();
    let text = if shares::READY.contains(&r.share.as_str()) { w.say(&r.share) } else { name.to_string() };
    let small = match r.holds {
        Some(n) if n >= FULL => w.fill("items", &[&format!("{}+", FULL - 1)]),
        Some(1) => w.say("item1"),
        Some(n) => w.fill("items", &[&n.to_string()]),
        None if r.item.folder => String::new(),
        None => size(r.item.size, w),
    };
    json!({"id": "open", "v": format!("{}.{i}", l.no), "text": text, "small": small, "icon": if r.item.folder { "folder" } else { shares::kind(&name).unwrap_or("file") }, "go": r.item.folder})
}
fn size(bytes: u64, w: &Words) -> String {
    let kb = bytes as f64 / 1024.0;
    if kb < 1000.0 { w.fill("kb", &[&format!("{:.0}", kb.ceil())]) } else { w.size(bytes) }
}
fn rows(l: &List, from: usize, w: &Words) -> Vec<Value> {
    (from..l.rows.len().min(from + PIECE)).map(|i| row(l, i, w)).collect()
}
pub fn made(s: &Session, w: &Words) -> Made {
    let Some(l) = place(&who(s), |p| p.list.clone()) else { return Made { rows: vec![super::text(w.say("lookingF"))], ..Made::default() } };
    let head = l.at.as_ref().map(|(id, way)| match way.last() {
        Some(n) => n.to_string_lossy().to_string(),
        None if shares::READY.contains(&id.as_str()) => w.say(id),
        None => shares::open(id).map(|s| s.name).unwrap_or_default(),
    });
    let rows = match (l.rows.is_empty(), &l.at) {
        (true, None) => vec![super::text(w.say("noFolder"))],
        (true, _) => vec![super::text(w.say("emptyFolder"))],
        _ => vec![json!({"row": "list", "of": l.no, "all": l.rows.len(), "items": rows(&l, 0, w)})],
    };
    Made { rows, back: head.is_some(), head, ..Made::default() }
}

pub fn press(s: &Session, button: &str, arg: &str) {
    let who = who(s);
    let Some(l) = place(&who, |p| p.list.clone()) else { return };
    let up = || l.at.clone().and_then(|(id, mut way)| way.pop().map(|_| (id, way)));
    // Which list, and which thing in it. A list that is gone does not count any more.
    let which = || arg.split_once('.').filter(|x| x.0.parse() == Ok(l.no)).and_then(|x| x.1.parse::<usize>().ok());
    match button {
        "up" => go(&who, up()),
        "top" => go(&who, None),
        "more" => {
            if let Some(from) = which() {
                let w = Words::of(&s.board.lang());
                s.out.json(&json!({"t": "items", "id": "files", "of": l.no, "from": from, "items": rows(&l, from, &w)}));
            }
        }
        "open" => {
            let Some(r) = which().and_then(|i| l.rows.get(i)) else { return };
            let (id, mut way) = l.at.clone().unwrap_or((r.share.clone(), Vec::new()));
            if l.at.is_some() {
                way.push(r.item.name.clone());
            }
            if r.item.folder {
                return go(&who, Some((id, way)));
            }
            let (out, name) = (s.out.clone(), r.item.name.to_string_lossy().to_string());
            aside(move || {
                let ok = shares::open(&id).is_some_and(|s| shares::show(&s, &way));
                app().event(if ok { "opened" } else { "open-failed" }, &[&name]);
                out.json(&json!({"t": "opened", "ok": ok, "name": name}));
            });
        }
        _ => {}
    }
}
