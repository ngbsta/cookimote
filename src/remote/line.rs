//! Letters without a phone: how a window of our own reaches another PC, and how letters come in over the home network.
//!
//! Our page speaks to this program as if it were the introduction service, and the program carries its letters: at home straight to the web server of the other PC, and otherwise, or
//! if nobody answers there, to the service. So two PCs in one house find each other without the internet too. A letter is sealed in either case, and whoever answers shows by that
//! that he is the right one: neither an address nor a name does.
//!
//! The door for letters from the home network is part of today's web server. It takes no more than the service does, answers nobody whose letter does not open, and is shut on
//! a network that is not trusted. No browser can knock there: a page cannot ask for this kind of connection.
use super::{places, post, Remote, Tell};
use crate::app::app;
use crate::link::{In, Msg, Out};
use crate::local::ws::{Outbox, Reader};
use crate::local::{self, mdns, Request};
use crate::nets::Verdict;
use crate::plat::{self, Wire};
use crate::util::{base64url, unix_ms, Lock};
use serde_json::{json, Value};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{IpAddr, Shutdown, SocketAddr, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The same limits as at the service, see signal/worker.js.
const LETTERS: usize = 12;
const LONGEST: u64 = 16_000;
/// Lines at the same time, in all and from one address.
const LINES: (usize, usize) = (8, 4);
/// How we call this kind of connection.
const KIND: &str = "cookimote";
/// Somebody at the PC may be asked. A line does not wait for longer than that.
const PATIENCE: Duration = Duration::from_secs(340);
/// Until its first letter has got an answer. Whoever has nothing to say must not keep a line from others.
const FIRST: Duration = Duration::from_secs(20);
/// Whoever is there answers a first letter within this time. After that it goes the other way as well.
const HOME: Duration = Duration::from_millis(900);

// ---- letters that come in ----

struct Knock {
    from: String,
    ip: IpAddr,
    s: TcpStream,
    /// It has got an answer: so a letter of it could be opened.
    known: Arc<AtomicBool>,
}
/// A line that ends at a certain moment, however slowly something still comes.
struct Until {
    s: TcpStream,
    from: Instant,
    known: Arc<AtomicBool>,
}
impl Read for Until {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        loop {
            let all = if self.known.load(Relaxed) { PATIENCE } else { FIRST };
            let left = all.checked_sub(self.from.elapsed()).filter(|l| !l.is_zero()).ok_or(io::ErrorKind::TimedOut)?;
            self.s.set_read_timeout(Some(left))?;
            match self.s.read(b) {
                Err(e) if matches!(e.kind(), io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock) => {}
                r => return r,
            }
        }
    }
}
/// The lines from this house that are open right now.
#[derive(Default)]
pub struct Lines(Mutex<Vec<Knock>>);
impl Lines {
    fn add(&self, ip: IpAddr, s: TcpStream, known: Arc<AtomicBool>) -> Option<String> {
        let mut l = self.0.get();
        let room = l.len() < LINES.0 && l.iter().filter(|x| x.ip == ip).count() < LINES.1;
        let from = format!("home-{}", app().id());
        room.then(|| l.push(Knock { from: from.clone(), ip, s, known })).map(|_| from)
    }
    fn drop(&self, from: &str) {
        self.0.get().retain(|l| l.from != from);
    }
    /// Sends an answer if this is where the letter came from.
    pub fn answer(&self, to: &str, m: &str) -> bool {
        let l = self.0.get();
        let Some(l) = l.iter().find(|l| l.from == to) else { return false };
        l.known.store(true, Relaxed);
        let _ = (&l.s).write_all(format!("{m}\n").as_bytes());
        true
    }
}

/// Whether somebody asks for the door.
pub fn is_letter(q: &Request) -> bool {
    q.path.starts_with("/letters/") && q.h("upgrade") == KIND
}
pub fn take_in(mut s: TcpStream, rest: Vec<u8>, q: &Request) -> io::Result<()> {
    let r = &app().remote;
    let mut to = q.path.split('/').skip(2);
    let (hub, slot) = (to.next().unwrap_or_default(), to.next().unwrap_or_default().to_string());
    // Whoever is not meant, or stands in a strange network, does not learn that there is such a door.
    let open = r.is_on() && r.hub_name().is_some_and(|h| h == hub) && app().nets.verdict(s.local_addr()?.ip()) == Verdict::Yes;
    let known = Arc::new(AtomicBool::new(false));
    let Some(from) = open.then(|| r.lines.add(q.ip, s.try_clone().ok()?, known.clone())).flatten() else {
        return local::reply(&mut s, 404, "text/plain", b"", "", true);
    };
    struct Leave(String);
    impl Drop for Leave {
        fn drop(&mut self) {
            app().remote.lines.drop(&self.0);
        }
    }
    let _leave = Leave(from.clone());
    write!(s, "HTTP/1.1 101 Switching Protocols\r\nUpgrade: {KIND}\r\nConnection: Upgrade\r\n\r\n")?;
    let mut lines = BufReader::new(rest.chain(Until { s, from: Instant::now(), known }));
    for _ in 0..LETTERS {
        let Some(m) = one(&mut lines)? else { return Ok(()) };
        r.letter(&from, &slot, &m);
    }
    // It has said all that it may. The answers may still be on their way.
    let _ = one(&mut lines)?;
    Ok(())
}
/// The next letter: one in each line.
fn one(r: &mut impl BufRead) -> io::Result<Option<String>> {
    let mut t = String::new();
    let n = r.take(LONGEST + 1).read_line(&mut t)?;
    if n as u64 > LONGEST {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(t.strip_suffix('\n').map(String::from))
}
trait Chained: Sized {
    fn chain(self, s: Until) -> io::Chain<io::Cursor<Vec<u8>>, Until>;
}
impl Chained for Vec<u8> {
    fn chain(self, s: Until) -> io::Chain<io::Cursor<Vec<u8>>, Until> {
        Read::chain(io::Cursor::new(self), s)
    }
}

// ---- letters that go out ----

enum Way {
    Home(TcpStream),
    Hub(Wire),
}
impl Way {
    fn say(&self, m: &str) {
        match self {
            Way::Home(s) => drop((&*s).write_all(format!("{m}\n").as_bytes())),
            Way::Hub(w) => drop(w.send(&json!({"t": "letter", "m": m}).to_string())),
        }
    }
}
impl Drop for Way {
    fn drop(&mut self) {
        if let Way::Home(s) = self {
            let _ = s.shutdown(Shutdown::Both);
        }
    }
}
/// To the PC itself, at one of the addresses where it was last. If it is not there any more, it is asked for by its name: the router has given it another address, and the port is still the same.
fn home(hub: &str, slot: &str, heard: &mpsc::Sender<Tell>) -> Option<Way> {
    let to = app().mate_by_hub(hub)?.home;
    if to.at.is_empty() || !app().nets.is_here(&to.net) {
        return None;
    }
    let last: Vec<SocketAddr> = to.at.iter().filter_map(|a| a.parse().ok()).collect();
    let open = |a: &SocketAddr| knock(*a, hub, slot).ok();
    let moved = || mdns::find(&mdns::own_name(hub)).into_iter().filter_map(|ip| Some(SocketAddr::new(ip.into(), last.first()?.port()))).collect::<Vec<_>>();
    let found = last.iter().find_map(open).or_else(|| moved().iter().find_map(open))?;
    let (mut lines, s) = found;
    let heard = heard.clone();
    let _ = std::thread::Builder::new().name("letters".into()).stack_size(256 << 10).spawn(move || {
        while let Ok(Some(m)) = one(&mut lines) {
            if heard.send(Tell::Heard(Some(json!({"t": "letter", "m": m}).to_string()))).is_err() {
                return;
            }
        }
        let _ = heard.send(Tell::Heard(None));
    });
    Some(Way::Home(s))
}
fn knock(at: SocketAddr, hub: &str, slot: &str) -> io::Result<(BufReader<TcpStream>, TcpStream)> {
    // They come from the other PC, and nothing of that may turn into a request of its own.
    if [hub, slot].iter().any(|w| w.is_empty() || !w.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let mut s = TcpStream::connect_timeout(&at, Duration::from_millis(500))?;
    s.set_nodelay(true)?;
    s.set_read_timeout(Some(Duration::from_millis(700)))?;
    write!(s, "GET /letters/{hub}/{slot} HTTP/1.1\r\nHost: {at}\r\nUpgrade: {KIND}\r\nConnection: Upgrade\r\n\r\n")?;
    let mut r = BufReader::new(s.try_clone()?);
    let mut first = true;
    loop {
        let mut l = String::new();
        if (&mut r).take(2000).read_line(&mut l)? == 0 || (first && !l.contains(" 101 ")) {
            return Err(io::ErrorKind::NotFound.into());
        }
        first = false;
        if l == "\r\n" {
            break;
        }
    }
    s.set_read_timeout(None)?;
    Ok((r, s))
}
fn service(hub: &str, slot: &str, heard: &mpsc::Sender<Tell>) -> Option<Way> {
    outside(&format!("/1/{hub}/{slot}"), heard)
}
fn outside(path: &str, heard: &mpsc::Sender<Tell>) -> Option<Way> {
    let p = places().filter(|_| app().remote.is_on())?;
    Wire::open(&p.signal, path, "", heard.clone()).ok().map(Way::Hub)
}

/// A line to another PC, and what is said on it in either direction.
pub struct Line {
    way: Way,
    tx: mpsc::Sender<Tell>,
    rx: mpsc::Receiver<Tell>,
}
pub fn open(hub: &str, slot: &str) -> Option<Line> {
    let (tx, rx) = mpsc::channel();
    let way = home(hub, slot, &tx).or_else(|| service(hub, slot, &tx))?;
    Some(Line { way, tx, rx })
}
/// To the PC that has this number. Only the introduction service knows which one that is.
pub fn dial(number: &str) -> Option<Line> {
    let (tx, rx) = mpsc::channel();
    let way = crate::access::is_number(number).then(|| outside(&format!("/2/{number}"), &tx)).flatten()?;
    Some(Line { way, tx, rx })
}
/// Whether that PC is in this house and answers. Nobody else is asked for that.
pub fn is_home(hub: &str, slot: &str) -> bool {
    home(hub, slot, &mpsc::channel().0).is_some()
}
/// The page of one of our windows writes to another PC.
pub fn relay(s: TcpStream, rest: Vec<u8>, to: (&str, &str), line: Line) -> io::Result<()> {
    s.set_read_timeout(None)?;
    let page = Outbox::start(s.try_clone()?)?;
    // It ends when everything has gone out. The last word is often the only one: that nobody is there.
    struct Leave(Arc<Outbox>);
    impl Drop for Leave {
        fn drop(&mut self) {
            self.0.close();
        }
    }
    let _leave = Leave(page.clone());
    let (mut r, says) = (Reader::new(s, page.clone(), rest), line.tx.clone());
    std::thread::Builder::new().name("line".into()).stack_size(256 << 10).spawn(move || {
        while let Ok(Some(Msg::Text(t))) = r.next() {
            let v: Value = serde_json::from_str(&t).unwrap_or_default();
            if v["t"] == "letter" && says.send(Tell::Say(v["m"].as_str().unwrap_or_default().into())).is_err() {
                return;
            }
        }
        let _ = says.send(Tell::Off);
    })?;
    carry(to, line, |t| page.text(t));
    Ok(())
}
/// Carries letters there and back until one of the two has enough. What comes back is said in the words of the service.
fn carry((hub, slot): (&str, &str), line: Line, back: impl Fn(&str)) {
    let Line { mut way, tx, rx } = line;
    let (mut said, mut heard): (Vec<String>, bool) = (Vec::new(), false);
    let mut first: Option<Instant> = None;
    let end = Instant::now() + PATIENCE;
    // Nobody answers at home, or not any more: everything goes to the service once more.
    let other = |said: &[String]| {
        let w = service(hub, slot, &tx)?;
        said.iter().for_each(|m| w.say(m));
        Some(w)
    };
    while Instant::now() < end {
        match rx.recv_timeout(Duration::from_millis(150)) {
            Ok(Tell::Say(m)) => {
                if m.len() as u64 > LONGEST || said.len() >= LETTERS {
                    return;
                }
                way.say(&m);
                said.push(m);
                first.get_or_insert_with(Instant::now);
            }
            Ok(Tell::Heard(Some(t))) => {
                heard = true;
                back(&t);
            }
            Ok(Tell::Heard(None)) => {
                if heard || matches!(way, Way::Hub(_)) {
                    return;
                }
                let Some(w) = other(&said) else { return };
                (way, heard) = (w, true);
            }
            Err(RecvTimeoutError::Timeout) => {}
            _ => return,
        }
        if !heard && matches!(way, Way::Home(_)) && first.is_some_and(|t| t.elapsed() > HOME) {
            heard = true;
            if let Some(w) = other(&said) {
                way = w;
            }
        }
    }
}

/// Says one thing to a paired PC, without a window and without waiting for an answer: that it is off the list.
pub fn tell(d: &crate::devices::Device, what: Value) {
    let Some((m, me)) = d.pc.clone().and_then(|m| Some((m.pair()?, m))).map(|(p, m)| (m, p)) else { return };
    let _ = std::thread::Builder::new().name("tell".into()).stack_size(512 << 10).spawn(move || {
        let n = unix_ms().max(m.last + 1);
        let Some(letter) = letter(&m, &me, n, what) else { return };
        let to = (m.hub.as_str(), m.slot.as_str());
        let Some(line) = open(to.0, to.1) else { return };
        let say = line.tx.clone();
        let _ = say.send(Tell::Say(letter));
        // It is still on its way when nobody has anything more to say.
        let _ = std::thread::Builder::new().name("tell-end".into()).stack_size(64 << 10).spawn(move || {
            std::thread::sleep(Duration::from_secs(3));
            let _ = say.send(Tell::Off);
        });
        carry(to, line, |_| {});
    });
}
fn letter(m: &crate::mates::Mate, me: &super::Pair, n: u64, what: Value) -> Option<String> {
    let Value::Object(mut o) = what else { return None };
    o.insert("v".into(), json!(post::SPOKEN));
    o.insert("min".into(), json!(post::OLDEST));
    o.insert("n".into(), json!(n));
    let to = super::public(&m.key)?;
    Some(base64url(&post::Place { hub: &m.hub, slot: &m.slot }.ask(me, &to, &Value::Object(o))?))
}

impl Remote {
    pub fn hub_name(&self) -> Option<String> {
        app().cfg.get().remote.hub().map(|k| post::hub_of(&k))
    }
    /// What is in the way if no line can be opened: this PC has no internet, or the introduction service does not answer.
    pub fn missing(&self) -> &'static str {
        if self.up() || places().is_some_and(|p| plat_knows(&p.signal)) { "hub" } else { "net" }
    }
}
/// Whether the name of a place on the internet can be looked up right now.
fn plat_knows(host: &str) -> bool {
    let host = if host.contains(':') { host.to_string() } else { format!("{host}:443") };
    !plat::addresses().is_empty() && std::net::ToSocketAddrs::to_socket_addrs(&host).is_ok_and(|mut l| l.next().is_some())
}
