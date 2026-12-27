//! The monitors: how bright they are, which of them show something, and switching them off.
use super::{key, text, Made, Words};
use crate::geom::Screens;
use crate::plat;
use crate::util::Lock;
use serde_json::{json, Value};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Asking a monitor how bright it is takes a while, and hardly anybody turns its own knobs.
const EVERY: Duration = Duration::from_secs(4);
static LAST: Mutex<Option<(Instant, Screens)>> = Mutex::new(None);
/// "Only the second monitor" may leave somebody without a picture. It stays only if a phone says so in time.
const TRY: Duration = Duration::from_secs(15);
static TRIES: Mutex<Option<(Instant, &'static str)>> = Mutex::new(None);

const WAYS: [(&str, &str); 4] = [("only", "monOnly"), ("same", "monSame"), ("more", "monMore"), ("second", "monSecond")];

fn screens() -> Screens {
    let mut l = LAST.get();
    match &*l {
        Some((t, v)) if t.elapsed() < EVERY => v.clone(),
        _ => {
            let v = plat::screens();
            *l = Some((Instant::now(), v.clone()));
            v
        }
    }
}
/// "Monitor 2" is the second one, in every language.
fn which(chosen: &str, all: usize) -> usize {
    chosen.rsplit(' ').next().and_then(|n| n.parse::<usize>().ok()).filter(|n| (1..=all).contains(n)).map_or(0, |n| n - 1)
}
pub fn made(chosen: &str, w: &Words) -> Made {
    let s = screens();
    let mut rows: Vec<Value> = Vec::new();
    let at = which(chosen, s.light.len());
    if let Some(v) = s.light.get(at) {
        rows.push(json!({"row": "slider", "id": "light", "icon": "sun", "text": w.say("light"), "v": v}));
    }
    if s.several {
        rows.push(json!({"row": "title", "text": w.say("monShow")}));
        rows.push(json!({"row": "keys", "wide": 2, "buttons": WAYS.iter().map(|x| json!({"id": x.0, "text": w.say(x.1), "on": s.way == x.0})).collect::<Vec<_>>()}));
    }
    if let Some((end, _)) = *TRIES.get() {
        rows.push(json!({"row": "text", "text": w.fill("monBack", &[&end.saturating_duration_since(Instant::now()).as_secs().to_string()])}));
        rows.push(json!({"row": "keys", "wide": 1, "buttons": [{"id": "stay", "text": w.say("monStay"), "look": "main"}]}));
    }
    if s.dark {
        rows.push(json!({"row": "gap"}));
        let mut b = key("dark", w.say("monDark"));
        b["icon"] = "power".into();
        b["look"] = "strong".into();
        rows.push(json!({"row": "keys", "wide": 1, "buttons": [b]}));
    }
    if rows.is_empty() {
        rows.push(text(w.say("monNone")));
    }
    let all: Vec<String> = if s.light.len() > 1 { (1..=s.light.len()).map(|n| format!("{} {n}", w.say("monitor"))).collect() } else { Vec::new() };
    Made { to: all.get(at).cloned().unwrap_or_default(), all, rows, ..Made::default() }
}
pub fn press(chosen: &str, button: &str, arg: &str) {
    match button {
        "light" => {
            let Ok(v) = arg.parse::<u8>().map(|v| v.min(100)) else { return };
            let s = screens();
            let i = which(chosen, s.light.len());
            if i < s.light.len() && plat::set_light(i, v) {
                if let Some(l) = LAST.get().as_mut().and_then(|l| l.1.light.get_mut(i)) {
                    *l = v;
                }
            }
        }
        "dark" if screens().dark => {
            plat::dark();
        }
        "stay" => {
            TRIES.get().take();
        }
        _ => {
            let Some(way) = WAYS.iter().map(|w| w.0).find(|w| *w == button) else { return };
            let was = screens();
            if was.several && was.way != way && plat::show_on(way) && way == "second" {
                try_out(was.way);
            } else {
                TRIES.get().take();
            }
            *LAST.get() = None;
        }
    }
}
/// Back to what it was, unless somebody has seen that it is good. That also helps when the phone has lost its connection meanwhile.
fn try_out(was: &'static str) {
    let end = Instant::now() + TRY;
    *TRIES.get() = Some((end, was));
    let _ = std::thread::Builder::new().name("monitor".into()).stack_size(256 << 10).spawn(move || {
        std::thread::sleep(TRY);
        let mine = {
            let mut t = TRIES.get();
            let mine = t.is_some_and(|t| t.0 == end);
            if mine {
                *t = None;
            }
            mine
        };
        if mine {
            plat::show_on(if was.is_empty() { "more" } else { was });
            *LAST.get() = None;
            super::super::seen::soon();
        }
    });
}
