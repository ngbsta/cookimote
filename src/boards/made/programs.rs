//! The programs of the Start menu, those from the Store too. The phone gets their names and a number for each; what is started stands only here.
use super::{Made, Words};
use crate::app::app;
use crate::config::{clean_favs, Fav, MAX_FAVS};
use crate::plat;
use crate::session::Session;
use crate::util::{hex, Lock};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Somebody may have installed something meanwhile.
const FRESH: Duration = Duration::from_secs(60);
/// What Windows starts a program from this list with.
pub const FROM: &str = "shell:AppsFolder\\";

pub struct App {
    pub key: String,
    pub name: String,
    /// Its name for Windows.
    pub id: String,
}
struct List {
    l: Option<Arc<Vec<App>>>,
    at: Option<Instant>,
    busy: bool,
}
static LIST: Mutex<List> = Mutex::new(List { l: None, at: None, busy: false });

/// What was found the last time. Looking takes a while, so it happens by the side, and the phone hears of it when it is done.
fn list() -> Option<Arc<Vec<App>>> {
    let mut l = LIST.get();
    if !l.busy && l.at.is_none_or(|t| t.elapsed() > FRESH) {
        l.busy = std::thread::Builder::new().name("programs".into()).stack_size(1 << 20).spawn(look).is_ok();
    }
    l.l.clone()
}
fn look() {
    let mut v: Vec<App> = plat::programs().into_iter().map(|(id, name)| App { key: hex(&sha1_smol::Sha1::from(&id).digest().bytes()[..6]), name, id }).collect();
    v.sort_by_cached_key(|a| a.name.to_lowercase());
    v.dedup_by(|a, b| a.id == b.id);
    let mut l = LIST.get();
    *l = List { l: Some(Arc::new(v)), at: Some(Instant::now()), busy: false };
    drop(l);
    super::super::seen::soon();
}
pub fn find(key: &str) -> Option<(String, String)> {
    LIST.get().l.as_ref()?.iter().find(|a| a.key == key).map(|a| (a.id.clone(), a.name.clone()))
}

pub fn made(w: &Words) -> Made {
    let rows = match list() {
        None => vec![super::text(w.say("looking"))],
        Some(l) => {
            let items: Vec<Value> = l.iter().map(|a| json!({"id": "open", "v": a.key, "text": a.name, "pic": a.key})).collect();
            vec![json!({"row": "search", "text": w.say("findProgram")}), json!({"row": "list", "items": items, "none": w.say("noProgram"), "keep": w.say("asFav")})]
        }
    };
    Made { rows, ..Made::default() }
}
pub fn press(s: &Session, button: &str, arg: &str) {
    let Some((id, name)) = find(arg) else { return };
    match button {
        "open" => {
            let ok = plat::open(&format!("{FROM}{id}"));
            app().event(if ok { "opened" } else { "open-failed" }, &[&name]);
            s.out.json(&json!({"t": "started", "ok": ok, "name": name}));
        }
        "fav" => {
            let new = {
                let mut c = app().cfg.get();
                let url = format!("{FROM}{id}");
                let new = c.favs.len() < MAX_FAVS && !c.favs.iter().any(|f| f.url == url);
                if new {
                    c.favs.push(Fav { name, icon: String::new(), url });
                    c.favs = clean_favs(std::mem::take(&mut c.favs));
                }
                new
            };
            if new {
                app().save();
                app().tell_phones(|| json!({"t": "favs", "l": app().cfg.get().favs}));
            }
            s.out.json(&json!({"t": "faved", "ok": new}));
        }
        _ => {}
    }
}
/// All of them, as a phone that chooses one needs it.
pub fn short() -> Value {
    list().map_or(Value::Null, |l| l.iter().map(|a| json!([a.key, a.name])).collect())
}
/// Its picture, for a phone that shows it right now.
pub fn icon(key: &str) -> Option<(&'static str, Vec<u8>)> {
    plat::program_icon(&find(key)?.0)
}
