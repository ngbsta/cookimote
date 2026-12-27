//! Two PCs become each other's. One shows six digits and the other one types them, once, and after that each of them can come to the other.
//!
//! It begins like a phone that has typed the digits: with an ordinary invitation and an encrypted connection. But that connection is there for this conversation alone, nobody can
//! control anything through it. Each side makes a pair of keys for its own way to the other, and only the public ones are handed over. In the end both have to have said yes:
//! by being in the same house, each found out for itself, or because somebody has compared the four digits on both screens. If either is not sure, both ask.
//!
//!     typed (web/window/add.js)                  shown (here)
//!     card: name, hub, key, slot, at, sure  →
//!                                           ←    card: name, key, at, sure
//!     yes                                   →
//!                                           ←    yes, keep       both have said yes: write it down
//!     kept                                  →    it is written down here as well
//!                                           ←    done
//!
//! Until "keep" nothing is written down anywhere, so nothing is left if the connection breaks or a window is closed. If it breaks right after that, the other PC may have written it down
//! and this one has not: then this one says "off the list" the next time it is asked, for 90 days, and the other one forgets it.
use super::{Far, Kind, Pair, Remote, Stage, Tell};
use crate::app::app;
use crate::log;
use crate::link::{Msg, Out};
use crate::mates::{Home, Mate, TALK};
use crate::plat;
use crate::util::{base64url, random, unix_ms, Lock};
use serde_json::{json, Value};
use std::net::{IpAddr, SocketAddrV4};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// So long may a message take that nobody has to think about, and so long the question.
const SOON: Duration = Duration::from_secs(12);
const QUESTION: Duration = Duration::from_secs(150);

/// Our web server as the other PC finds it at home.
pub fn own_places() -> Vec<String> {
    let port = app().ports.get().last().copied().unwrap_or(80);
    plat::addresses().iter().filter(|a| a.is_private()).map(|a| format!("{a}:{port}")).take(4).collect()
}
/// Where the other one is, if that is in this house: its own word for the addresses counts only then.
pub fn home_of(at: Option<IpAddr>, says: &Value) -> Home {
    let Some(net) = at.and_then(|a| app().nets.router_of(a)) else { return Home::default() };
    Home { net, at: says.as_array().into_iter().flatten().filter_map(|a| place(a.as_str()?)).take(4).collect() }
}
/// An address at home. Phones hear of the same one as "http://192.168.1.5".
fn place(s: &str) -> Option<String> {
    let s = s.strip_prefix("http://").unwrap_or(s);
    let a: SocketAddrV4 = s.parse().or_else(|_| format!("{s}:80").parse()).ok()?;
    a.ip().is_private().then(|| a.to_string())
}
/// One of the public parts that come from the other side.
fn word(v: &Value, k: &str, n: usize) -> Option<String> {
    v[k].as_str().filter(|s| s.len() == n && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')).map(String::from)
}
const KEY: usize = 87;
const ID: usize = 22;

/// What was said on the way to a pair, on this side.
pub struct Talk {
    pub slot: String,
    pub out: Arc<dyn Out>,
    pub heard: Receiver<Msg>,
    /// Somebody at this PC has said yes to the question in the window.
    pub yes: Receiver<()>,
    /// It was found out that the other one is in this house. Otherwise somebody has said yes already.
    pub sure: bool,
    pub at: Option<IpAddr>,
}
enum End {
    /// The other side said no, or somebody here.
    No,
    Lost,
    /// It is not certain that nothing was written down there.
    Half,
}
impl Talk {
    /// The next message of the other one, or None if it only took too long.
    fn next(&self, until: Instant) -> Result<Option<Value>, End> {
        match self.heard.recv_timeout(until.saturating_duration_since(Instant::now())) {
            Ok(Msg::Text(t)) => {
                let v: Value = serde_json::from_str(&t).unwrap_or_default();
                if v["no"].is_string() { Err(End::No) } else { Ok(Some(v)) }
            }
            Ok(_) => Ok(Some(Value::Null)),
            Err(RecvTimeoutError::Timeout) => Ok(None),
            Err(RecvTimeoutError::Disconnected) => Err(End::Lost),
        }
    }
    fn say(&self, v: Value) {
        let Value::Object(mut o) = v else { return };
        o.insert("t".into(), json!("mate"));
        self.out.json(&Value::Object(o));
    }
    /// The whole conversation. Whatever comes out of it, the connection is over then.
    pub fn run(self) {
        let r = &app().remote;
        let done = self.talk(r);
        match done {
            Ok(id) => {
                self.say(json!({"done": true}));
                let name = app().device(&id).map(|d| d.name).unwrap_or_default();
                app().event("pc-new", &[&name]);
                app().windows_say(&json!({"t": "mated", "id": id}));
            }
            Err(e) => {
                log::line("remote", match e {
                    End::No => "two PCs were not paired: somebody said no",
                    End::Lost => "two PCs were not paired: the connection broke",
                    End::Half => "two PCs were not paired: the connection broke at the last moment",
                });
                r.unpair_half(&self.slot, matches!(e, End::Half));
            }
        }
        self.out.close();
    }
    fn talk(&self, r: &Remote) -> Result<String, End> {
        let card = self.next(Instant::now() + SOON)?.ok_or(End::Lost)?;
        let (Some(key), Some(hub), Some(slot)) = (word(&card, "pc", KEY), word(&card, "hub", ID), word(&card, "slot", ID)) else { return Err(End::Lost) };
        let me = Pair::new().ok_or(End::Lost)?;
        self.say(json!({"name": plat::pc_name(), "key": base64url(&me.public), "at": own_places(), "sure": self.sure}));
        // They ask over there. So it is asked here as well, unless that has happened already.
        let mut ours = !self.sure || card["sure"] == true;
        if !ours {
            r.question(&self.slot);
        }
        let (mut theirs, end) = (false, Instant::now() + QUESTION);
        while !(ours && theirs) {
            ours |= self.yes.try_recv().is_ok();
            if Instant::now() > end || r.refused(&self.slot) {
                self.say(json!({"no": if Instant::now() > end { "late" } else { "refused" }}));
                return Err(End::No);
            }
            if let Some(v) = self.next(Instant::now() + Duration::from_millis(200))? {
                theirs |= v["yes"] == true;
            }
        }
        self.say(json!({"keep": true}));
        let end = Instant::now() + SOON;
        loop {
            match self.next(end) {
                Ok(Some(v)) if v["kept"] == true => break,
                Ok(Some(_)) => {}
                Ok(None) | Err(_) => return Err(End::Half),
            }
        }
        let mate = Mate { home: home_of(self.at, &card["at"]), ..Mate::new(&me, &key, &hub, &slot) };
        r.paired(&self.slot, mate, card["name"].as_str().unwrap_or_default()).ok_or(End::Half)
    }
}

impl Remote {
    /// Whether whoever came with this slot is a PC.
    pub(super) fn is_mate(&self, slot: &str) -> bool {
        self.s.get().invites.iter().any(|i| i.asked.as_ref().is_some_and(|a| a.slot == slot && a.v["mate"].is_u64()))
    }
    /// It is asked in the window, because the other PC asks as well.
    fn question(&self, slot: &str) {
        let name = {
            let mut s = self.s.get();
            let Some(a) = s.invites.iter_mut().filter_map(|i| i.asked.as_mut()).find(|a| a.slot == slot) else { return };
            a.stage = Stage::Ask;
            super::name_in(&a.v)
        };
        app().windows_changed();
        plat::notify("far-asks", &[&name]);
    }
    /// Somebody in the window has said no: then the invitation is gone.
    fn refused(&self, slot: &str) -> bool {
        !self.s.get().invites.iter().any(|i| i.asked.as_ref().is_some_and(|a| a.slot == slot))
    }
    /// Both have said yes and the other one has written it down. Gives the place on the list.
    fn paired(&self, slot: &str, mate: Mate, name: &str) -> Option<String> {
        let who = {
            let mut s = self.s.get();
            let i = s.invites.iter().position(|i| i.asked.as_ref().is_some_and(|a| a.slot == slot))?;
            s.invites.remove(i).asked?.who
        };
        let far = Far { slot: slot.into(), key: base64url(&who.key), used: unix_ms(), last: who.n, untried: false };
        let id = app().add_pc(name, far, mate);
        self.code_worked();
        self.tell(Tell::Slots(None));
        app().windows_changed();
        Some(id)
    }
    /// It came to nothing. `half`: the other one may have written it down all the same.
    fn unpair_half(&self, slot: &str, half: bool) {
        let who = {
            let mut s = self.s.get();
            let at = s.invites.iter().position(|i| i.asked.as_ref().is_some_and(|a| a.slot == slot));
            at.and_then(|i| s.invites.remove(i).asked).map(|a| a.who)
        };
        if let Some(w) = who.filter(|_| half) {
            app().cfg.get().remote.bury(None, &[Far { slot: slot.into(), key: base64url(&w.key), used: unix_ms(), last: w.n, untried: false }]);
            app().save();
        }
        self.tell(Tell::Slots(None));
        app().windows_changed();
    }
}

// ---- on the PC where the digits were typed ----

/// What a window of ours has begun. It is worth nothing once that window is closed.
pub struct Begun {
    window: usize,
    hub: String,
    key: String,
    me: Pair,
    slot: String,
}
impl Remote {
    /// Our card and the keys with which we shall come to the PC that has shown the digits.
    pub fn begin(&self, window: usize, hub: &str, key: &str) -> Option<Value> {
        let (me, own) = (Pair::new()?, app().cfg.get().remote.own_key());
        let slot = base64url(&random::<16>());
        let card = json!({"name": plat::pc_name(), "hub": self.hub_name()?, "pc": own, "slot": slot, "at": own_places()});
        let keys = super::jwk(&me);
        let mut s = self.s.get();
        s.begun.retain(|b| b.window != window);
        s.begun.push(Begun { window, hub: hub.into(), key: key.into(), me, slot });
        Some(json!({"me": keys, "card": card, "mate": TALK}))
    }
    /// Both have said yes. `v` is the card of the other one, `slot` our place there, `n` the number of our last letter and `at` where it is.
    pub fn keep(&self, window: usize, v: &Value, slot: &str, n: u64, at: Option<IpAddr>) -> Option<String> {
        let b = {
            let mut s = self.s.get();
            let i = s.begun.iter().position(|b| b.window == window)?;
            s.begun.remove(i)
        };
        let mate = Mate { last: n, home: home_of(at, &v["at"]), ..Mate::new(&b.me, &b.key, &b.hub, slot) };
        let far = Far { slot: b.slot, key: word(v, "key", KEY)?, used: unix_ms(), last: 0, untried: false };
        let id = app().add_pc(v["name"].as_str().unwrap_or_default(), far, mate);
        let name = app().device(&id).map(|d| d.name).unwrap_or_default();
        self.tell(Tell::Slots(None));
        app().event("pc-new", &[&name]);
        Some(id)
    }
    pub fn give_up(&self, window: usize) {
        self.s.get().begun.retain(|b| b.window != window);
    }
}

/// Only the digits bring two PCs together: a link can get into anybody's hands.
pub(super) fn may_begin(k: &Kind) -> bool {
    matches!(k, Kind::Code(_))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_at_home() {
        assert_eq!(place("192.168.1.5:8080").as_deref(), Some("192.168.1.5:8080"));
        assert_eq!(place("http://192.168.1.5").as_deref(), Some("192.168.1.5:80"));
        assert_eq!(place("http://10.0.0.7:2720").as_deref(), Some("10.0.0.7:2720"));
        for s in ["http://office.local", "http://8.8.8.8", "8.8.8.8:80", "", "http://192.168.1.5/x", "https://192.168.1.5"] {
            assert_eq!(place(s), None, "{s}");
        }
    }
}
