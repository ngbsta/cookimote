//! What is running: every program with a window, how much it asks of the PC, and what can be done with it.
use super::{key, Made, Words};
use crate::geom::{Load, Task};
use crate::plat;
use crate::session::Session;
use crate::util::Lock;
use serde_json::{json, Value};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const EVERY: Duration = Duration::from_secs(1);
static LAST: Mutex<Option<(Instant, Load)>> = Mutex::new(None);

/// Once a second at most, however many look.
fn load() -> Load {
    let mut l = LAST.get();
    match &*l {
        Some((t, v)) if t.elapsed() < EVERY => v.clone(),
        _ => {
            let v = plat::load();
            *l = Some((Instant::now(), v.clone()));
            v
        }
    }
}

fn size(bytes: u64, point: &str) -> (String, &'static str) {
    let mb = bytes as f64 / 1048576.0;
    if mb < 1000.0 { (format!("{mb:.0}"), "mb") } else { (format!("{:.1}", mb / 1024.0).replace('.', point), "gb") }
}
pub fn made(w: &Words) -> Made {
    let l = load();
    let several = plat::monitors().len() > 1;
    let items: Vec<Value> = l.tasks.iter().map(|t| item(t, several, w)).collect();
    let mut rows = vec![json!({"row": "meters", "items": [{"text": w.say("cpu"), "v": l.cpu}, {"text": w.say("memory"), "v": l.memory}]})];
    rows.push(json!({"row": "list", "items": items, "none": w.say("noWindow")}));
    Made { rows, ..Made::default() }
}
fn item(t: &Task, several: bool, w: &Words) -> Value {
    let (n, unit) = size(t.memory, &w.say("point"));
    let says = if t.stuck { w.say("stuck") } else { w.fill("uses", &[&t.cpu.to_string(), &w.fill(unit, &[&n])]) };
    let more: Vec<Value> = t
        .windows
        .iter()
        .map(|x| {
            let id = x.id.to_string();
            let mut l = vec![("front", !x.front || x.small), ("min", !x.small && !x.admin), ("move", several && !x.admin && !x.small), ("close", !x.admin)];
            l.retain(|b| b.1);
            let mut keys: Vec<Value> = l.iter().map(|b| key(b.0, w.say(b.0))).collect();
            if t.stuck && t.own {
                keys.push(json!({"id": "end", "text": w.say("end"), "look": "bad", "hold": w.say("endHold")}));
            }
            json!({"v": id, "text": if t.windows.len() > 1 { x.title.as_str() } else { "" }, "small": if x.admin { w.say("byAdmin") } else { String::new() }, "buttons": keys})
        })
        .collect();
    json!({"v": t.id, "text": t.name, "small": says, "letter": t.name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default(), "bad": t.stuck, "more": more})
}
pub fn press(s: &Session, button: &str, arg: &str) {
    let Ok(id) = arg.parse() else { return };
    let ok = match button {
        "front" | "min" | "close" | "move" => plat::window(id, button),
        // Only what hangs, and only what belongs to the person who sits here.
        "end" => plat::load().tasks.iter().find(|t| t.stuck && t.own && t.windows.iter().any(|w| w.id == id)).is_some_and(|t| plat::end(&t.id)),
        _ => return,
    };
    *LAST.get() = None;
    if !ok {
        s.out.json(&json!({"t": "win", "ok": false, "do": button}));
    }
}
