//! A PC gets permission to come to another one. One shows its number and its password and the other one types them, once, and after that whoever typed can come to the one that showed them.
//! Not the other way round: for that the other PC has to type the number and the password of this one as well. (Six digits, as long as the introduction service gives out no numbers.)
//!
//! It begins like a phone that has typed the same: with an ordinary invitation and an encrypted connection. But that connection is there for this conversation alone, nobody can control
//! anything through it. It only comes about once the PC with the number has let the other one in: by the password, by being in the same house with the six digits, or because somebody there
//! has compared the four digits on both screens.
//!
//!     typed (web/window/add.js)       shown (here)
//!     card: name, hub, key       →
//!                                ←    card: name, at
//!                                ←    keep       write it down
//!     kept                       →    it is written down here as well
//!                                ←    done
//!
//! Until "keep" nothing is written down anywhere, so nothing is left if the connection breaks or a window is closed. If it breaks right after that, the other PC may have written it down
//! and this one has not: then this one says "off the list" the next time it is asked, for 90 days, and the other one forgets it.
//!
//! Up to the second pre-release of 3.3 one conversation made both ways at once. PCs that were paired like that stay as they are.
use super::hpke::{self, About};
use super::{Far, Kind, Pair, Remote, Tell};
use crate::app::app;
use crate::log;
use crate::link::{Msg, Out};
use crate::mates::{Home, Mate, TALK};
use crate::plat;
use crate::util::{base64url, unbase64url, unix_ms, Lock};
use serde_json::{json, Value};
use std::net::{IpAddr, SocketAddrV4};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// So long may a message take.
const SOON: Duration = Duration::from_secs(12);

/// Our web server as the other PC finds it at home.
pub fn own_places() -> Vec<String> {
    let port = app().ports.get().last().copied().unwrap_or(80);
    plat::addresses().iter().filter(|a| a.is_private()).map(|a| format!("{a}:{port}")).take(4).collect()
}
/// Where the other one is, if that is in this house: its own word for the addresses counts only then, and only for those in the same house. Otherwise it could send us anywhere.
pub fn home_of(at: Option<IpAddr>, says: &Value) -> Home {
    let Some(net) = at.and_then(|a| app().nets.router_of(a)) else { return Home::default() };
    Home { at: says.as_array().into_iter().flatten().filter_map(|a| place(a.as_str()?)).filter(|a| near(a, &net)).take(4).collect(), net }
}
fn near(at: &str, net: &str) -> bool {
    at.parse::<SocketAddrV4>().is_ok_and(|a| app().nets.router_of(IpAddr::V4(*a.ip())).as_deref() == Some(net))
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
/// The public key of a PC is no secret. So whoever comes with one shows that the private one is there as well: with a letter to us, from that key, about the keys of this very connection.
const PROOF: About = About { info: b"cookimote pair", aad: b"card", psk: (&[], &[]) };
fn proven(r: &Remote, slot: &str, key: &str, card: &Value) -> bool {
    let who = r.s.get().invites.iter().find_map(|i| i.asked.as_ref().filter(|a| a.slot == slot).map(|a| a.who.key));
    let letter = card["proof"].as_str().and_then(unbase64url).unwrap_or_default();
    let said = app().cfg.get().remote.pair().and_then(|me| hpke::open(&me, &super::public(key)?, &PROOF, &letter));
    who.is_some_and(|w| said.is_some_and(|s| s == w))
}

/// What was said on the way to a pair, on this side.
pub struct Talk {
    pub slot: String,
    pub out: Arc<dyn Out>,
    pub heard: Receiver<Msg>,
    /// The other one had the password of this PC, so nobody has been asked here.
    pub known: bool,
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
                if self.known { r.came_with_password(&id, &name) } else { app().event("pc-new", &[&name]) }
                app().windows_say(&json!({"t": "mated", "id": id, "by": true}));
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
        let (Some(key), Some(hub)) = (word(&card, "pc", KEY), word(&card, "hub", ID)) else { return Err(End::Lost) };
        if !proven(r, &self.slot, &key, &card) {
            return Err(End::Lost);
        }
        self.say(json!({"name": plat::pc_name(), "at": own_places()}));
        self.say(json!({"keep": true}));
        let end = Instant::now() + SOON;
        loop {
            match self.next(end) {
                Ok(Some(v)) if v["kept"] == true => break,
                Ok(Some(_)) => {}
                Ok(None) | Err(_) => return Err(End::Half),
            }
        }
        r.paired(&self.slot, Mate::who_comes(&key, &hub), card["name"].as_str().unwrap_or_default()).ok_or(End::Half)
    }
}

impl Remote {
    /// Whether whoever came with this slot is a PC.
    pub(super) fn is_mate(&self, slot: &str) -> bool {
        self.s.get().invites.iter().any(|i| i.asked.as_ref().is_some_and(|a| a.slot == slot && a.v["mate"].is_u64()))
    }
    /// The other one has written it down. Gives the place on the list.
    fn paired(&self, slot: &str, mate: Mate, name: &str) -> Option<String> {
        let who = {
            let mut s = self.s.get();
            let i = s.invites.iter().position(|i| i.asked.as_ref().is_some_and(|a| a.slot == slot))?;
            s.invites.remove(i).asked?.who
        };
        let far = Far { slot: slot.into(), key: base64url(&who.key), used: unix_ms(), last: who.n, untried: false };
        let id = app().add_pc(name, Some(far), mate);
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
}
impl Remote {
    /// Our card and the keys with which we shall come to the PC that has shown the digits.
    pub fn begin(&self, window: usize, hub: &str, key: &str) -> Option<Value> {
        let (me, own) = (Pair::new()?, app().cfg.get().remote.pair()?);
        let proof = hpke::seal(&own, &super::public(key)?, &PROOF, &me.public)?;
        let card = json!({"name": plat::pc_name(), "hub": self.hub_name()?, "pc": base64url(&own.public), "proof": base64url(&proof)});
        let keys = super::jwk(&me);
        let mut s = self.s.get();
        s.begun.retain(|b| b.window != window);
        s.begun.push(Begun { window, hub: hub.into(), key: key.into(), me });
        Some(json!({"me": keys, "card": card, "mate": TALK}))
    }
    /// The other PC lets this one in. `v` is the card of the other one, `slot` our place there, `n` the number of our last letter and `at` where it is.
    pub fn keep(&self, window: usize, v: &Value, slot: &str, n: u64, at: Option<IpAddr>) -> Option<String> {
        let slot = &word(&json!({"slot": slot}), "slot", ID)?;
        let b = {
            let mut s = self.s.get();
            let i = s.begun.iter().position(|b| b.window == window)?;
            s.begun.remove(i)
        };
        let mate = Mate { last: n, home: home_of(at, &v["at"]), ..Mate::new(&b.me, &b.key, &b.hub, slot) };
        let id = app().add_pc(v["name"].as_str().unwrap_or_default(), None, mate);
        let name = app().device(&id).map(|d| d.name).unwrap_or_default();
        self.tell(Tell::Slots(None));
        app().event("pc-new", &[&name]);
        Some(id)
    }
    pub fn give_up(&self, window: usize) {
        self.s.get().begun.retain(|b| b.window != window);
    }
}

/// Only what somebody has typed brings two PCs together: a link can get into anybody's hands.
pub(super) fn may_begin(k: &Kind) -> bool {
    matches!(k, Kind::Code(_) | Kind::Password)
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
