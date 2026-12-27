//! Remotes that somebody has made on a phone. They lie in a file of their own beside the settings (versions before 3.3 throw away what they do not know in there), and every paired phone sees them.
//! What the phone sends is checked here piece by piece. A remote that makes no sense, because somebody has changed the file by hand for example, is passed over; the others stay.
use super::made::{program, FROM};
use super::{Board, Button, Does, Program, Row, Words};
use crate::app::app;
use crate::keys;
use crate::log;
use crate::util::{clip, hex, random, Lock};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

const FILE: &str = "remotes.json";
/// So many remotes, so many buttons on one, and so long a name.
const MOST: usize = 24;
pub const BUTTONS: usize = 24;
const NAME: usize = 24;
const TEXT: usize = 2000;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Own {
    id: String,
    name: String,
    /// The program that it is offered for, and what that calls itself. Its keys go there and nowhere else. Empty: they go to whatever is in front.
    exe: String,
    app: String,
    buttons: Vec<Push>,
}
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Push {
    name: String,
    /// "keys", "text", "program", "file" or "page".
    kind: String,
    /// Keys as in a file of remotes/: "cs,p". A program as Windows knows it. Everything else as it was typed.
    what: String,
    /// What the program is called, so that a phone can say it.
    #[serde(skip_serializing_if = "String::is_empty")]
    says: String,
}
/// What is in the file, and what has become of it.
type List = Arc<Vec<(Own, &'static Board)>>;
static ALL: Mutex<Option<List>> = Mutex::new(None);

/// None if it is there and cannot be read right now. Then nothing is written over it either.
fn read() -> Option<Vec<Own>> {
    let b = match std::fs::read(app().dir.join(FILE)) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Some(Vec::new()),
        Err(_) => return None,
    };
    let l: Vec<Value> = serde_json::from_slice(&b).unwrap_or_default();
    let all = l.len();
    let l: Vec<Own> = l.into_iter().filter_map(|v| serde_json::from_value::<Own>(v).ok()).filter(|o| o.board().is_some()).take(MOST).collect();
    if l.len() < all {
        log::line("remotes", "some of the own remotes make no sense and are left out");
    }
    Some(l)
}
/// The boards live as long as the program: there are few of them, and hardly anybody changes one often.
fn known() -> Option<List> {
    let mut l = ALL.get();
    if l.is_none() {
        *l = read().map(|l| Arc::new(l.into_iter().filter_map(|o| o.board().map(|b| (o, &*Box::leak(Box::new(b))))).collect()));
    }
    l.clone()
}
fn list() -> List {
    known().unwrap_or_default()
}
pub fn all() -> Vec<&'static Board> {
    list().iter().map(|x| x.1).collect()
}

impl Push {
    fn does(&self) -> Option<Does> {
        let w = self.what.as_str();
        Some(Does::One(match self.kind.as_str() {
            "keys" => w.split_once(',').filter(|(m, k)| m.chars().all(|c| "casw".contains(c)) && keys::vk(k).is_some()).map(|_| w.to_string())?,
            "text" => format!("'{w}"),
            "program" => format!("!{FROM}{w}"),
            "file" | "page" => format!("!{w}"),
            _ => return None,
        }))
        .filter(|_| !w.is_empty())
    }
}
impl Own {
    /// As the menu and the buttons need it. None if something about it makes no sense.
    fn board(&self) -> Option<Board> {
        if !self.id.starts_with("own-") || self.id.contains(',') || self.name.trim().is_empty() || self.buttons.len() > BUTTONS {
            return None;
        }
        let id = |i: usize| format!("b{i}");
        let does = self.buttons.iter().enumerate().map(|(i, b)| Some((id(i), b.does()?))).collect::<Option<_>>()?;
        let buttons: Vec<Button> = self.buttons.iter().enumerate().map(|(i, b)| Button { id: id(i), text: b.name.clone(), look: "strong".into(), ..Default::default() }).collect();
        let row = Row { row: "keys".into(), when: String::new(), wide: 3, fill: false, text: String::new(), buttons };
        let (programs, does) = if self.exe.is_empty() {
            (Vec::new(), does)
        } else {
            (vec![Program { name: self.app.clone(), exe: vec![self.exe.clone()], title: Vec::new(), page: String::new(), at_it: String::new(), source: String::new(), like: String::new(), does }], Default::default())
        };
        Some(Board { id: self.id.clone(), name: self.name.clone(), icon: "keys".into(), group: "remotes".into(), place: 0, head: self.name.clone(), clock: false, own: true, programs, does, shows: vec![row] })
    }
}

/// What a phone wants with them. True if the list has changed.
pub fn speak(v: &Value, tell: impl Fn(Value)) -> bool {
    let id = v["id"].as_str().unwrap_or("");
    match v["do"].as_str().unwrap_or("") {
        // The whole of one, to change it.
        "read" => {
            if let Some(o) = list().iter().find(|x| x.0.id == id) {
                tell(json!({"t": "own", "b": o.0}));
            }
            false
        }
        // Programs that are open, for the one it is offered for.
        "open" => {
            let mut l: Vec<(String, String)> = Vec::new();
            for w in crate::plat::open_programs() {
                if !l.iter().any(|x| x.0 == w.exe) {
                    l.push((w.exe, w.name));
                }
            }
            tell(json!({"t": "own", "open": l}));
            false
        }
        "programs" => {
            tell(json!({"t": "own", "programs": super::made::programs()}));
            false
        }
        "save" => {
            let new = serde_json::from_value::<Own>(v["b"].clone()).ok().and_then(Own::tidy);
            let ok = new.is_some_and(put);
            tell(json!({"t": "own", "saved": ok}));
            ok
        }
        "remove" => change(|l| {
            let n = l.len();
            l.retain(|o| o.id != id);
            l.len() < n
        }),
        _ => false,
    }
}
impl Own {
    /// As it may be kept. A program comes as the number that the phone got for it, unless it stood there already.
    fn tidy(mut self) -> Option<Own> {
        let old = list().iter().find(|x| x.0.id == self.id).map(|x| x.0.clone());
        if old.is_none() {
            self.id = format!("own-{}", hex(&random::<5>()));
        }
        self.name = clip(self.name.trim(), NAME).to_string();
        self.exe = clip(self.exe.trim(), 200).to_lowercase();
        self.app = clip(self.app.trim(), 60).to_string();
        for b in &mut self.buttons {
            b.name = clip(b.name.trim(), NAME).to_string();
            b.what = clip(b.what.trim_matches(['\r', '\n', '\0']), TEXT).to_string();
            if b.kind == "program" {
                if let Some((id, name)) = program(&b.what) {
                    (b.what, b.says) = (id, name);
                } else if !old.as_ref().is_some_and(|o| o.buttons.iter().any(|x| x.kind == "program" && x.what == b.what)) {
                    return None;
                }
            }
            if b.name.is_empty() {
                return None;
            }
        }
        self.board().map(|_| self)
    }
}
fn put(o: Own) -> bool {
    change(|l| {
        match l.iter().position(|x| x.id == o.id) {
            Some(i) => l[i] = o,
            None if l.len() < MOST => l.push(o),
            None => return false,
        }
        true
    })
}
fn change(f: impl FnOnce(&mut Vec<Own>) -> bool) -> bool {
    let Some(old) = known() else { return false };
    let mut l: Vec<Own> = old.iter().map(|x| x.0.clone()).collect();
    if !f(&mut l) {
        return false;
    }
    let ok = crate::config::write_as(&app().dir, FILE, &serde_json::to_vec_pretty(&l).unwrap_or_default()).is_ok();
    if ok {
        *ALL.get() = None;
    } else {
        log::line("remotes", "the own remotes could not be written down");
    }
    ok
}

/// None of its programs is open: those that this PC has can be started.
pub(super) fn starters(b: &Board, w: &Words) -> Vec<Value> {
    let l: Vec<Value> = b.programs.iter().filter(|p| !p.page.is_empty() || p.exe.iter().any(|e| crate::plat::has_program(e))).map(|p| json!({"id": "+", "v": p.name, "text": w.fill("openIt", &[&p.name]), "look": "strong"})).collect();
    let mut rows = vec![json!({"row": "text", "text": w.fill(if b.programs.len() == 1 { "notOpen1" } else { "notOpen" }, &[&b.programs[0].name])})];
    if !l.is_empty() {
        rows.push(json!({"row": "keys", "wide": 1, "buttons": l}));
    }
    rows
}
pub(super) fn start(b: &Board, name: &str) -> bool {
    let Some(p) = b.programs.iter().find(|p| p.name == name) else { return false };
    match p.exe.iter().find(|e| crate::plat::has_program(e)) {
        Some(e) => crate::plat::start_program(e),
        None => !p.page.is_empty() && crate::plat::open(&p.page),
    }
}
