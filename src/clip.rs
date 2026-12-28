//! The clipboard, one way or the other, and only when somebody asks for it: with a button on a phone, or with Ctrl+C and Ctrl+V in the window of a PC that controls this one. Nothing of it is
//! kept or noted down: what comes goes straight to the clipboard of Windows, what leaves is read at that very moment.
use crate::app::app;
use crate::asks::{Answer, Ask, Keep};
use crate::session::Session;
use crate::plat;
use serde_json::json;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// More than this would make a phone or the program that pastes it freeze. In bytes.
pub const TEXT: usize = 1 << 20;
pub const PICTURE: usize = 20 << 20;

pub enum Content {
    Text(String),
    /// As a PNG.
    Picture(Vec<u8>),
    /// Copied in the Explorer. They take the other way, as files.
    Files(Vec<PathBuf>),
    Nothing,
}

/// A letter that says what it is, and the thing itself. A password manager marks what it copies as secret. Then only "s" goes out, until it is asked for once more by somebody who is `sure`.
/// `files` says what stands behind the letter if it is files.
fn letter(sure: bool, files: impl FnOnce(Vec<PathBuf>) -> String) -> Vec<u8> {
    let (what, secret) = plat::clip_read();
    let out = |kind: u8, b: &[u8], most: usize| if b.len() > most { format!("b{}", b.len()).into_bytes() } else { [&[kind], b].concat() };
    match what {
        Content::Nothing => b"n".to_vec(),
        Content::Files(l) => [&b"f"[..], files(l).as_bytes()].concat(),
        _ if secret && !sure => b"s".to_vec(),
        Content::Text(t) => out(b't', t.as_bytes(), TEXT),
        Content::Picture(p) => out(b'i', &p, PICTURE),
    }
}
/// The clipboard of this PC, for a window of our own on it.
pub fn mine(sure: bool) -> Vec<u8> {
    letter(sure, |_| String::new())
}

/// What a device gets that asks for the clipboard. Between two PCs that happens with every Ctrl+C, so it is not worth a line in the list of what has happened, and files take another way.
fn answer(to: &Session, sure: bool) -> Vec<u8> {
    let r = letter(sure, |l| if to.is_pc() { String::new() } else { crate::send::copied(to, l).unwrap_or_default() });
    if matches!(r[0], b't' | b'i') && !to.is_pc() {
        app().event("clip-out", &[&to.name()]);
    }
    r
}

/// Puts something on the clipboard. What was a secret where it comes from stays one here.
pub fn put(kind: &str, body: Vec<u8>, secret: bool) -> Result<(), &'static str> {
    let picture = kind == "i";
    if body.len() > if picture { PICTURE } else { TEXT } {
        return Err("big");
    }
    let what = if picture { Content::Picture(body) } else { Content::Text(String::from_utf8(body).map_err(|_| "failed")?) };
    if plat::clip_write(&what, secret) { Ok(()) } else { Err("failed") }
}

pub fn receive(from: &Arc<Session>, a: Ask) -> Answer {
    let r = take(a, || !from.removed());
    if r.code == 200 && !from.is_pc() {
        app().event("clip-in", &[&from.name()]);
    }
    r
}
/// `may` is asked once everything is here: something else may have happened meanwhile.
pub fn take(a: Ask, may: impl FnOnce() -> bool) -> Answer {
    let Some(size) = a.size else { return Answer::no(411, "") };
    if size > PICTURE as u64 {
        return Answer::no(413, "big");
    }
    let mut body = vec![0; size as usize];
    if a.body.read_exact(&mut body).is_err() {
        return Answer::no(500, "failed");
    }
    if !may() {
        return Answer::no(409, "other");
    }
    match put(a.q("k"), body, a.q("secret") == "1") {
        Ok(()) => Answer::json(200, json!({"n": plat::clip_number()})),
        Err(why) => Answer::no(if why == "big" { 413 } else { 500 }, why),
    }
}

/// So long somebody waits for a program that has been told to copy something. Not every key does that, and not everything can be copied.
const COPIES: Duration = Duration::from_secs(3);
/// A program may write several times in a row before it is done.
const CALM: Duration = Duration::from_millis(40);

pub fn give(to: &Arc<Session>, a: Ask) -> Answer {
    let body = match a.q("since").parse() {
        Ok(n) => (if changed(to, n, a.q("wait") == "1") { b"y" } else { b"n" }).to_vec(),
        Err(_) => answer(to, a.q("sure") == "1"),
    };
    Answer { code: 200, kind: "application/octet-stream", body, keep: Keep::Never }
}
/// Whether something else is there than at the moment that this device calls `n` (see `Session::mark`).
fn changed(to: &Session, n: u64, wait: bool) -> bool {
    let t0 = Instant::now();
    loop {
        let now = plat::clip_number();
        // The word about the moment comes on another way than this question, and may still be under way.
        let is = to.marked(n).map(|was| was != now);
        if is == Some(true) {
            let mut last = now;
            while wait && t0.elapsed() < COPIES {
                std::thread::sleep(CALM);
                if std::mem::replace(&mut last, plat::clip_number()) == last {
                    break;
                }
            }
            return true;
        }
        if t0.elapsed() > COPIES || is.is_some() && !wait || to.out.dead() {
            return false;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}
