//! What only our own windows may ask for: the clipboard of this PC and files, on their way to another one or back. No browser has to ask anybody for that, because it is the program that reads and writes.
//! It is there on this PC alone (127.0.0.1), and whoever asks has to know the word that is new with every start. The same goes for the pages themselves, /pcws and /line.
use super::{reply, Request};
use crate::app::app;
use crate::asks::{Answer, Ask};
use crate::util::same;
use crate::{clip, files, plat, send};
use std::io::{self, Read, Write};

/// Whether this comes out of a window of ours. A web page from somewhere else may not use the browser it is open in as a bridge to us.
pub fn is_ours(q: &Request) -> bool {
    q.ip.is_loopback() && same(q.q("t"), &app().pc_token) && super::origin_ok(q.h("origin"))
}

/// What was looked at has this number, see `GetClipboardSequenceNumber`: it goes up with everything that is copied on this PC.
fn numbered(s: &mut impl Write, code: u16, n: u32, body: &[u8]) -> io::Result<()> {
    reply(s, code, "application/octet-stream", body, &format!("Number: {n}\r\nCache-Control: no-store\r\n"), false)
}

fn say(s: &mut impl Write, q: &Request, a: Answer) -> io::Result<()> {
    reply(s, a.code, a.kind, &a.body, "Cache-Control: no-store\r\n", q.method == "POST")
}

/// `body` is only there for what is handed in.
pub fn answer(s: &mut impl Write, q: &Request, body: Option<(&mut dyn Read, Option<u64>)>) -> io::Result<()> {
    match (q.path.as_str(), body) {
        // Only the number: whether anything has been copied since the last time.
        ("/own/clip", None) if q.q("look") == "1" => numbered(s, 204, plat::clip_number(), b""),
        ("/own/clip", None) => {
            // First the number: if something is copied in between, it is looked at once too often rather than not at all.
            let n = plat::clip_number();
            numbered(s, 200, n, &clip::mine(q.q("sure") == "1"))
        }
        // Unless somebody has copied something else since it had that number.
        ("/own/clip", Some((body, size))) => {
            let still = || q.q("was").parse().is_ok_and(|n: u32| n == plat::clip_number());
            say(s, q, clip::take(Ask { from: None, post: true, size, body, path: &q.path, query: &q.query }, still))
        }
        // A piece of something that was chosen here for another PC, and one of something that comes from there.
        ("/own/get", None) => say(s, q, send::mine(Ask { from: None, post: false, size: None, body: &mut io::empty(), path: &q.path, query: &q.query })),
        ("/own/in", None) => say(s, q, files::piece(q.q("pc"), Ask { from: None, post: false, size: None, body: &mut io::empty(), path: &q.path, query: &q.query }, &|| false)),
        ("/own/in", Some((body, size))) => {
            let gone = || app().device(q.q("pc")).is_none();
            say(s, q, files::piece(q.q("pc"), Ask { from: None, post: true, size, body, path: &q.path, query: &q.query }, &gone))
        }
        _ => reply(s, 404, "text/plain", b"", "", true),
    }
}
