//! A pretend clipboard, and what a program does with it when somebody presses Ctrl+C or Ctrl+V.
use super::PC;
use crate::clip::Content;
use crate::keys::Key;
use crate::util::Lock;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::Mutex;
use std::time::Duration;

/// "text", "png" or "files" (one in a line), and whether it is marked as secret.
pub type Clip = (&'static str, Vec<u8>, bool);
static NUMBER: AtomicU32 = AtomicU32::new(1);
/// What is chosen in the program in front, and how many ms that takes to copy it.
static CHOSEN: Mutex<Option<(Clip, u64)>> = Mutex::new(None);

pub fn number() -> u32 {
    NUMBER.load(Relaxed)
}
pub fn read() -> (Content, bool) {
    let p = PC.get();
    let what = match p.clip.0 {
        "text" => Content::Text(String::from_utf8_lossy(&p.clip.1).into()),
        "png" => Content::Picture(p.clip.1.clone()),
        "files" => Content::Files(String::from_utf8_lossy(&p.clip.1).lines().map(PathBuf::from).collect()),
        _ => Content::Nothing,
    };
    (what, p.clip.2)
}
pub fn write(what: &Content, secret: bool) -> bool {
    let new = match what {
        Content::Text(t) => ("text", t.clone().into_bytes(), secret),
        Content::Picture(b) if b.starts_with(b"\x89PNG") => ("png", b.clone(), secret),
        _ => return false,
    };
    PC.get().note(json!("clip"));
    set(new);
    true
}
pub fn set(c: Clip) {
    PC.get().clip = c;
    NUMBER.fetch_add(1, Relaxed);
}
/// As a test says it.
pub fn made_of(x: &Value) -> Clip {
    let secret = x["secret"] == true;
    if let Some(t) = x["text"].as_str() {
        ("text", t.repeat(x["times"].as_u64().unwrap_or(1) as usize).into_bytes(), secret)
    } else if let Some(f) = x["png"].as_str() {
        ("png", std::fs::read(f).unwrap_or_default(), secret)
    } else if let Some(l) = x["files"].as_array() {
        ("files", l.iter().filter_map(Value::as_str).collect::<Vec<_>>().join("\n").into_bytes(), secret)
    } else {
        ("", Vec::new(), secret)
    }
}
pub fn choose(x: &Value) {
    *CHOSEN.get() = x.is_object().then(|| (made_of(x), x["after"].as_u64().unwrap_or(0)));
}

/// A key went down while Ctrl is held.
pub fn pressed(k: Key) {
    let is = |place: u16, letter: char| k.means.map_or(k.place == place, |m| m == letter as u16);
    if is(0x2e, 'C') || is(0x2d, 'X') {
        let Some((c, after)) = CHOSEN.get().clone() else { return };
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(after));
            set(c);
        });
    }
    if is(0x2f, 'V') {
        let mut p = PC.get();
        let what = if p.clip.0 == "png" { json!(p.clip.1.len()) } else { json!(String::from_utf8_lossy(&p.clip.1).chars().take(200).collect::<String>()) };
        let v = json!({"pasted": [p.clip.0, what, p.clip.1.len()]});
        p.note(v);
    }
}
