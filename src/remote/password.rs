//! The number of this PC and its password, for whoever has no camera at hand. Whoever has both gets in from anywhere, and nobody is asked.
//!
//! How that goes is called CPace, as with the six digits (code.rs). Both make the same starting point, here out of the number and the password, and from then on only things are sent on which
//! no list of passwords can be tried: not by somebody who listens, not by the introduction service, not later either. Only whoever talks to this PC has one guess with each attempt. So a wrong
//! one makes everybody wait who comes with the number, longer each time. Devices that are paired come another way and never notice.
//! The introduction service counts as well, but this PC does not have to believe it. The other end is web/core/code.js.
use super::code::{answer, start};
use super::hpke::Public;
use super::{Kind, Remote, Tell};
use crate::access::bare;
use crate::app::app;
use crate::log;
use crate::plat::{self, lock};
use crate::util::{base64url, same_bytes, unbase64url, Lock};
use hmac_sha256::HMAC;
use serde_json::{json, Value};
use std::sync::mpsc;
use std::time::{Duration, Instant};

const KIND: &str = "cookimote password 1";
const TALK: Duration = Duration::from_secs(12);
const TALKS: usize = 16;
/// So many seconds nobody may try after the first wrong one, the second one and so on. The same table is in signal/worker.js.
const AGAIN: [u64; 10] = [5, 15, 30, 60, 120, 240, 480, 960, 1920, 3600];
const FORGET: Duration = Duration::from_secs(24 * 3600);

#[derive(Default)]
pub struct Tries {
    wrong: usize,
    last: Option<Instant>,
    /// Who has begun, what he and this PC share if he knows the password, and since when.
    talks: Vec<(String, [u8; 32], Instant)>,
    /// The point that both begin with. Made once for each password: how long that takes says something about it.
    from: Option<(String, Public)>,
}
impl Tries {
    fn wait(&self) -> u64 {
        let (Some(last), Some(i)) = (self.last.filter(|t| t.elapsed() < FORGET), self.wrong.checked_sub(1)) else { return 0 };
        Duration::from_secs(AGAIN[i.min(AGAIN.len() - 1)]).saturating_sub(last.elapsed()).as_secs_f64().ceil() as u64
    }
    /// The end of everybody's talk, as each of them may be the same one with another guess.
    fn failed(&mut self) -> u64 {
        self.wrong = if self.last.is_some_and(|t| t.elapsed() < FORGET) { self.wrong + 1 } else { 1 };
        self.last = Some(Instant::now());
        self.talks.clear();
        self.wait()
    }
    fn begin(&mut self, who: &str, word: &str, theirs: &[u8]) -> Option<[u8; 32]> {
        if self.from.as_ref().is_none_or(|f| f.0 != word) {
            self.from = Some((word.into(), start(KIND, word)));
        }
        let (mine, key) = answer(KIND, "", &self.from.as_ref()?.1, theirs)?;
        self.talks.retain(|t| t.2.elapsed() < TALK && t.0 != who);
        if self.talks.len() >= TALKS {
            self.talks.remove(0);
        }
        self.talks.push((who.into(), key, Instant::now()));
        Some(mine)
    }
    fn end(&mut self, who: &str) -> Option<[u8; 32]> {
        let i = self.talks.iter().position(|t| t.0 == who && t.2.elapsed() < TALK)?;
        Some(self.talks.remove(i).1)
    }
}
/// What both have to know. The number is a part of it, so the same password on two PCs shows nowhere.
fn word(number: &str, password: &str) -> String {
    format!("{number}\n{}", bare(password))
}

impl Remote {
    /// The number of this PC, if the introduction service gives out numbers and somebody can come with it right now.
    pub fn number(&self) -> Option<String> {
        let numbered = self.s.get().numbered;
        if !numbered || !self.up() {
            return None;
        }
        let hub = self.hub_name()?;
        app().cfg.get().access.number(&hub)
    }
    /// Where a phone goes that has the number and the password, if they are good for anything right now. A page at the address at home cannot do it: no browser helps it with the keys.
    pub fn door(&self) -> Option<&'static str> {
        let open = !app().cfg.get().access.off;
        self.number().filter(|_| open).and_then(|_| super::places()).map(|p| p.door.as_str())
    }
    /// What the introduction service says of it. Empty if it knows no numbers.
    pub(super) fn numbered(&self, n: &str) {
        let new = self.hub_name().is_some_and(|h| app().cfg.get().access.got(&h, n));
        let changed = std::mem::replace(&mut self.s.get().numbered, !n.is_empty()) == n.is_empty();
        if new {
            app().save();
        }
        if new || changed {
            app().windows_changed();
        }
    }
    /// The password is another one, or nobody gets in with it any more. Whoever was about to use the old one has to begin anew.
    pub fn password_changed(&self) {
        self.s.get().tries.talks.clear();
        self.tell(Tell::Slots(None));
    }
    /// Whether the slot belongs to somebody who had the right password.
    pub(super) fn has_password(&self, slot: &str) -> bool {
        self.s.get().invites.iter().any(|i| i.kind == Kind::Password && i.asked.as_ref().is_some_and(|a| a.slot == slot))
    }
    /// Somebody has written who came by the number.
    pub(super) fn by_number(&self, who: &str, m: &str) {
        let say = |v: Value| self.tell(Tell::Say(json!({"t": "letter", "to": who, "m": v.to_string()}).to_string()));
        let v: Value = serde_json::from_str(m).unwrap_or_default();
        let bytes = |k: &str| v[k].as_str().and_then(unbase64url).unwrap_or_default();
        let (open, password) = {
            let c = app().cfg.get();
            (!c.access.off, c.access.password().to_string())
        };
        let Some(number) = self.number().filter(|_| open && !password.is_empty()) else { return say(json!({"no": "code"})) };
        let mut s = self.s.get();
        let wait = s.tries.wait();
        if wait > 0 {
            drop(s);
            return say(json!({"no": "wait", "s": wait}));
        }
        if v["a"].is_string() {
            let mine = s.tries.begin(who, &word(&number, &password), &bytes("a"));
            drop(s);
            return say(mine.map_or(json!({"no": "code"}), |m| json!({"b": base64url(&m)})));
        }
        // Somebody who has not begun, or whose talk has ended, has no guess.
        let Some(key) = s.tries.end(who) else {
            drop(s);
            return say(json!({"no": "code"}));
        };
        if !same_bytes(&bytes("p"), &HMAC::mac(b"phone", key)) {
            let (wait, n) = (s.tries.failed(), s.tries.wrong);
            drop(s);
            say(json!({"no": "code", "s": wait}));
            log::line("remote", &format!("somebody came with a wrong password, {n} in a row"));
            return app().event("wrong-key", &["internet"]);
        }
        (s.tries.wrong, s.tries.last) = (0, None);
        drop(s);
        let (tx, rx) = mpsc::channel();
        let text = self.for_code(Kind::Password, tx);
        let who = who.to_string();
        // The invitation goes out once the introduction service knows it. That it says on the line this came through, so nobody may wait for it here.
        let _ = std::thread::Builder::new().name("password".into()).stack_size(256 << 10).spawn(move || {
            let _ = rx.recv_timeout(Duration::from_secs(4));
            let (k, n) = (HMAC::mac(b"key", key), HMAC::mac(b"iv", key));
            let sealed = text.and_then(|i| lock(k.first_chunk()?, n.first_chunk()?, &[], json!({"i": i, "pc": plat::pc_name(), "mate": crate::mates::TALK}).to_string().as_bytes()));
            let v = sealed.map_or(json!({"no": "code"}), |s| json!({"i": base64url(&s)}));
            app().remote.tell(Tell::Say(json!({"t": "letter", "to": who, "m": v.to_string()}).to_string()));
            log::line("remote", "somebody has the password: that device has an invitation now");
        });
    }
    /// A device is in that nobody has been asked about. So everybody hears of it: this PC, the phones that are here, and the others as soon as they come.
    pub(super) fn came_with_password(&self, id: &str, name: &str) {
        app().event("by-password", &[name]);
        plat::notify("by-password", &[name]);
        let here: Vec<String> = app().phones().iter().map(|s| s.device.clone()).collect();
        let v = json!({"t": "came", "l": [{"name": name, "at": crate::util::unix_ms()}]});
        app().phones().iter().filter(|s| s.device != id && !s.is_pc()).for_each(|s| s.out.json(&v));
        let mut c = app().cfg.get();
        let later = c.devices.iter().filter(|d| d.pc.is_none() && d.id != id && !here.contains(&d.id)).map(|d| d.id.clone()).collect();
        c.access.tell_later(name, later);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::remote::code::shared;
    use crate::remote::curve::lift;
    use crate::remote::hpke::Pair;
    /// What the other end does, see web/core/code.js. Gives its half, and what it makes of the answer.
    fn other(w: &str) -> (Pair, [u8; 32]) {
        let me = Pair::new().unwrap();
        let mine = plat::p256_meet(&me.private, &me.public, &start(KIND, w)).unwrap();
        (me, mine)
    }
    fn key(me: &Pair, mine: &[u8], theirs: &[u8; 32]) -> [u8; 32] {
        shared(KIND, "", plat::p256_meet(&me.private, &me.public, &lift(theirs).unwrap()).unwrap(), mine, theirs)
    }
    #[test]
    fn number_and_password_have_to_be_right() {
        let mut t = Tries::default();
        let right = word("482913605", "Kv7m-Rq2x-9tBn");
        for (w, same) in [(word("482913605", "Kv7mRq2x 9tBn"), true), (word("482913605", "Kv7m-Rq2x-9tBm"), false), (word("482913606", "Kv7m-Rq2x-9tBn"), false)] {
            let (me, mine) = other(&w);
            let theirs = t.begin("a", &right, &mine).unwrap();
            assert_eq!(t.end("a").unwrap() == key(&me, &mine, &theirs), same, "{w}");
            assert!(t.end("a").is_none());
        }
        assert!(t.begin("a", &right, &[255; 32]).is_none() && t.begin("a", &right, &[1; 31]).is_none());
    }
    #[test]
    fn one_wrong_guess_ends_all_talks() {
        let mut t = Tries::default();
        let (_, mine) = other("x");
        (0..20).for_each(|i| assert!(t.begin(&i.to_string(), "x", &mine).is_some()));
        assert_eq!(t.talks.len(), TALKS);
        assert!(t.wait() == 0 && t.failed() == 5 && t.talks.is_empty());
        let l: Vec<u64> = (0..11).map(|_| t.failed()).collect();
        assert_eq!(l, [15, 30, 60, 120, 240, 480, 960, 1920, 3600, 3600, 3600]);
    }
}
