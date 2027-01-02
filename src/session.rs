//! One connected phone, or another PC: its messages become input on this one, whatever way they came.
use crate::app::app;
use crate::config::{clean_favs, Fav};
use crate::geom::Aim;
use crate::link::{self, In, Msg, Out, Road};
use crate::media::{Cmd, Pick};
use crate::touch::touch;
use crate::util::{clip, cover, hex, random, same, Lock};
use crate::{boards, keys, log, plat, power, send, stream};
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::io;
use std::net::IpAddr;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicU8, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub struct Session {
    pub id: u64,
    pub out: Arc<dyn Out>,
    /// Its place on the list of devices. Empty for a page of an older version, which still comes with the key that all phones shared.
    pub device: String,
    /// Lets this phone fetch covers and send files over plain HTTP requests. Dies with the connection.
    pub token: String,
    /// Known to both ends and never sent: covers what nobody else on the network may read. Empty where everything is encrypted anyway.
    cover: String,
    road: AtomicU8,
    /// Where it speaks from.
    at: Mutex<Option<IpAddr>>,
    /// When it did something on this PC last.
    used: AtomicU64,
    /// It came with the invitation for an icon and has not said yet that it is one: the slot it came through. Until then nothing it says counts.
    icon: Mutex<Option<String>>,
    pub ms: AtomicU32,
    pub mon: AtomicUsize,
    held: Mutex<Vec<char>>,
    /// The keys that are down, if it has a real keyboard, and how Caps Lock and Num Lock are over there.
    keys: Mutex<Vec<keys::Key>>,
    locks: Mutex<Option<(bool, bool)>>,
    /// The window of an administrator that this phone tried to use last.
    barred: Mutex<Option<u64>>,
    since: Instant,
    pc: bool,
    /// What it was told last about the lock screen, see `shut`.
    shut: Mutex<&'static str>,
    pub view: stream::View,
    /// Whether it hears of every change of the keyboard's layout.
    tells: AtomicBool,
    /// Moments that it wants to come back to, by numbers of its own, and how often the clipboard had changed by then.
    marks: Mutex<VecDeque<(u64, u32)>>,
    /// It has said goodbye.
    leaves: AtomicBool,
    /// It is there for files and gets nothing else.
    carries: AtomicBool,
    /// What it has open of the remotes.
    pub board: boards::Mine,
}
/// Left, right, middle, back and forward.
const BUTTONS: &str = "lrmxy";

/// Whose request this is. Who has been put out is nobody any more, however long the end of the connection takes. And a token is only good at the
/// address of the phone that got it: at home it goes over plain HTTP, and somebody else may have heard it.
pub fn by_token(t: &str, ip: IpAddr) -> Option<Arc<Session>> {
    app().sessions.get().iter().find(|s| same(&s.token, t)).filter(|s| !s.out.dead() && s.at() == Some(ip)).cloned()
}

struct Leave(Arc<Session>);
impl Drop for Leave {
    fn drop(&mut self) {
        let s = &self.0;
        s.release();
        stream::stop(s);
        s.out.kill();
        app().sessions.get().retain(|x| x.id != s.id);
        send::dropped(s.id);
        app().media.wake();
        app().desk.left(s.id);
        if s.pc {
            sign();
        }
        log::line("phone", &format!("{} is gone after {} s, last {} ms there and back", log::who(&s.device), s.since.elapsed().as_secs(), s.ms.load(Ordering::Relaxed)));
        app().event(if s.pc { "pc-off" } else { "phone-off" }, &[&s.name()]);
    }
}

/// From the moment on in which a phone has proved who it is until it is gone. `last` is asked once more, under the lock under which keys
/// are taken back, whether it may still come in; `ok` is what the way it came has to say in the greeting.
pub fn serve(ses: Arc<Session>, r: &mut dyn In, last: impl FnOnce() -> bool, ok: Value) -> io::Result<()> {
    let _leave = Leave(ses.clone());
    // The place of a PC may have been given to another one while it was on its way.
    if ses.pc && !app().desk.begun(&ses.device, ses.id) {
        ses.dismiss("busy");
        return Ok(());
    }
    if !app().welcome(&ses, last, ok) {
        ses.dismiss("gone");
        return Ok(());
    }
    {
        let mut c = app().cfg.get();
        if !std::mem::replace(&mut c.paired, true) {
            drop(c);
            app().save();
        }
    }
    log::line("phone", &format!("{} is in, {}", log::who(&ses.device), ses.road().name()));
    app().event(match ses.road() {
        _ if ses.pc => "pc-on",
        Road::Far => "phone-far",
        _ => "phone-on",
    }, &[&ses.name()]);
    app().media.hello();
    ses.shut();
    // Whoever looks at this PC from another one cannot wake it, and somebody who sits here has to see that it is controlled.
    let _awake = ses.pc.then(plat::Awake::new);
    if ses.pc {
        sign();
    }
    send::first(&ses.device);
    // The phone speaks every second. Silence means nothing may stay pressed.
    r.patience(Duration::from_millis(3000))?;
    let mut quiet = 0;
    let mut out: Option<Instant> = None;
    loop {
        // Who has been put out has a moment to hear why. It cannot stay by going on talking.
        if ses.out.dead() && out.get_or_insert_with(Instant::now).elapsed() > Duration::from_secs(2) {
            return Ok(());
        }
        match r.next() {
            Ok(Some(Msg::Text(t))) => {
                quiet = 0;
                ses.handle(&t);
                if ses.leaves.load(Ordering::Relaxed) {
                    return Ok(());
                }
            }
            Ok(Some(_)) => quiet = 0,
            Ok(None) => return Ok(()),
            Err(e) if link::quiet(&e) => {
                ses.release();
                quiet += 1;
                if quiet > 7 || ses.out.dead() {
                    return Ok(());
                }
            }
            Err(_) => return Ok(()),
        }
    }
}

/// Another PC is connected for nothing but files. It hears what there is for it, and may hand something in: see files.rs and send.rs.
pub fn carry(ses: Arc<Session>, r: &mut dyn In, last: impl FnOnce() -> bool, ok: Value) -> io::Result<()> {
    struct Leave(Arc<Session>);
    impl Drop for Leave {
        fn drop(&mut self) {
            self.0.out.kill();
            app().carriers.get().retain(|x| x.id != self.0.id);
            send::dropped(self.0.id);
        }
    }
    {
        // From here on it hears of every change, so nothing may change in between. And no key is taken back.
        let _turn = app().turn();
        if !last() {
            return Ok(ses.dismiss("gone"));
        }
        ses.carries.store(true, Ordering::Relaxed);
        app().carriers.get().push(ses.clone());
        let mut v = json!({"t": "ok", "pc": plat::pc_name(), "addr": app().addresses(), "files": send::list(&ses)});
        if let (Some(v), Value::Object(ok)) = (v.as_object_mut(), ok) {
            v.extend(ok);
        }
        ses.out.json(&v);
    }
    let _leave = Leave(ses.clone());
    let _awake = plat::Awake::new();
    log::line("phone", &format!("{} is here for files, {}", log::who(&ses.device), ses.road().name()));
    r.patience(Duration::from_secs(20))?;
    while let Some(m) = r.next()? {
        let Msg::Text(t) = m else { continue };
        if ses.out.dead() || t == r#"{"t":"leave"}"# {
            break;
        }
        if t.starts_with('p') {
            ses.out.text(&t);
        } else if let Some(v) = serde_json::from_str::<Value>(&t).ok().filter(|v| v["t"] == "file") {
            send::said(&ses, v["id"].as_str().unwrap_or(""), v["do"].as_str().unwrap_or(""));
        }
    }
    Ok(())
}
/// Shows on this PC which other one controls it.
fn sign() {
    let name = app().desk.by().and_then(|id| app().device(&id)).map(|d| d.name);
    plat::sign(name.as_deref());
}
/// That one is called something else now, or this PC speaks another language or wears another theme.
pub fn sign_anew() {
    if app().desk.by().is_some() {
        sign();
    }
}

fn nums<const N: usize>(s: &str) -> Option<[f64; N]> {
    let mut o = [0.0; N];
    let mut i = s.split(',');
    for x in o.iter_mut() {
        *x = i.next()?.trim().parse::<f64>().ok().filter(|v| v.is_finite())?;
    }
    Some(o)
}

impl Session {
    /// It may no longer be here: it hears why, and then the connection ends.
    pub fn dismiss(&self, why: &str) {
        self.out.json(&json!({"t": "no", "why": why}));
        self.out.close();
    }
    /// The same, because of somebody else.
    pub fn dismiss_for(&self, why: &str, who: &str) {
        self.out.json(&json!({"t": "no", "why": why, "who": who}));
        self.out.close();
    }
    pub fn new(out: Arc<dyn Out>, device: &str, token: String, cover: String) -> Arc<Session> {
        Arc::new(Session { id: app().id(), out, device: device.into(), token, cover, road: AtomicU8::new(0), icon: Mutex::default(), at: Mutex::default(), used: AtomicU64::new(0), ms: AtomicU32::new(0), mon: AtomicUsize::new(0), held: Mutex::default(), keys: Mutex::default(), locks: Mutex::default(), barred: Mutex::default(), since: Instant::now(), pc: app().device(device).is_some_and(|d| d.pc.is_some()), shut: Mutex::default(), view: Default::default(), tells: AtomicBool::new(false), marks: Mutex::default(), leaves: AtomicBool::new(false), carries: AtomicBool::new(false), board: Default::default() })
    }
    /// Whether it is another PC.
    pub fn is_pc(&self) -> bool {
        self.pc
    }
    pub fn carries(&self) -> bool {
        self.carries.load(Ordering::Relaxed)
    }
    /// What it is called right now: names can change while it is connected.
    pub fn name(&self) -> String {
        app().device(&self.device).map_or_else(|| "Phone".into(), |d| d.name)
    }
    pub fn road(&self) -> Road {
        [Road::Home, Road::Near, Road::Far][self.road.load(Ordering::Relaxed) as usize]
    }
    pub fn untried(&self, slot: Option<String>) {
        *self.icon.get() = slot;
    }
    pub fn is_untried(&self) -> bool {
        self.icon.get().is_some()
    }
    /// True if that is something new.
    pub fn set_road(&self, r: Road) -> bool {
        self.road.swap(r as u8, Ordering::Relaxed) != r as u8
    }
    /// Taken off the list while something of it was still on its way.
    pub fn removed(&self) -> bool {
        self.out.dead() && app().device(&self.device).is_none()
    }
    pub fn at(&self) -> Option<IpAddr> {
        *self.at.get()
    }
    pub fn set_at(&self, a: Option<IpAddr>) {
        *self.at.get() = a;
    }
    /// Whether it came past the web server, with a page that is not from here.
    pub fn apart(&self) -> bool {
        self.cover.is_empty()
    }
    pub fn used(&self) -> u64 {
        self.used.load(Ordering::Relaxed)
    }
    /// Something only this phone may read, and the number that belongs to it. Where everything is encrypted it goes as it is, without a number.
    pub fn covered(&self, what: &str, about: &str) -> (String, String) {
        if self.cover.is_empty() {
            return (what.into(), String::new());
        }
        let n = hex(&random::<12>());
        (cover(what.as_bytes(), &self.cover, &format!("{about}:{n}")), n)
    }
    /// Hands this phone an invitation to the page that works everywhere: "https://…#i=" and what only it may read.
    pub fn invite(&self, address: &str) {
        let Some((page, text)) = address.split_once("#i=") else { return };
        let (i, n) = self.covered(text, "invite");
        self.out.json(&json!({"t": "invite", "u": page, "n": n, "i": i}));
    }
    /// Number of the monitor this phone looks at and points on: the one it chose, or the main one if that is gone.
    pub fn screen(&self) -> usize {
        Some(self.mon.load(Ordering::Relaxed)).filter(|i| *i < plat::monitors().len()).unwrap_or(0)
    }
    fn monitor(&self) -> Option<plat::Monitor> {
        plat::monitors().get(self.screen()).cloned()
    }
    /// Let go of anything this phone may be holding.
    pub fn release(&self) {
        let held = std::mem::take(&mut *self.held.get());
        for b in held {
            plat::button(b, false);
        }
        self.release_keys();
        crate::gamepad::dropped(self);
        touch().release(self.id);
    }
    fn release_keys(&self) {
        let l = std::mem::take(&mut *self.keys.get());
        if l.iter().any(|k| keys::opens_menu(k.place)) {
            plat::keys(&[(keys::NOTHING, true), (keys::NOTHING, false)]);
        }
        l.iter().rev().for_each(|k| plat::press(*k, false));
    }
    /// A key down and up again, with others held. The media keys go to the player that the phone shows, not to the one Windows would choose.
    pub fn tap(&self, mods: &str, key: &str) {
        match (mods, key) {
            ("", "play") => app().media.send(Cmd::Toggle),
            ("", "next") => app().media.send(Cmd::Next),
            ("", "prev") => app().media.send(Cmd::Prev),
            _ => plat::keys(&keys::tap(mods, key)),
        }
    }
    /// A key of a real keyboard goes down or comes up. One that is held comes again and again.
    fn key(&self, code: &str, down: bool, means: Option<u16>) {
        let Some(place) = keys::place(code) else { return };
        let k = {
            let mut l = self.keys.get();
            match (l.iter().position(|k| k.place == place), down) {
                (Some(i), true) => l[i],
                (Some(i), false) => l.remove(i),
                (None, true) => {
                    l.push(keys::Key { place, means });
                    keys::Key { place, means }
                }
                (None, false) => return,
            }
        };
        // Somebody at this PC may have touched them since.
        if let Some((caps, num)) = self.locks.get().filter(|_| down) {
            plat::locks(caps, num);
        }
        plat::press(k, down);
        if down {
            self.barred(Aim::Keys);
        }
    }
    /// How it is with the clipboard right now, to say later whether something has been copied since.
    fn mark(&self, n: u64) {
        let mut l = self.marks.get();
        l.push_back((n, plat::clip_number()));
        if l.len() > 8 {
            l.pop_front();
        }
    }
    pub fn marked(&self, n: u64) -> Option<u32> {
        self.marks.get().iter().find(|m| m.0 == n).map(|m| m.1)
    }
    /// Which layout the keyboard has in the window that is in front, now and whenever that changes. Whoever has a real keyboard wants to know what its keys write here.
    fn tell_keyboard(&self) {
        let me = app().phones().into_iter().find(|s| s.id == self.id);
        let Some(me) = me.filter(|s| !s.tells.swap(true, Ordering::Relaxed)) else { return };
        let _ = crate::util::forever("keyboard", 256, move || {
            let mut last = None;
            while !me.out.dead() {
                let now = plat::keyboard();
                if last.as_ref() != Some(&now) {
                    me.out.json(&json!({"t": "keyboard", "v": now}));
                    last = Some(now);
                }
                std::thread::sleep(Duration::from_millis(200));
            }
        });
    }
    fn button(&self, b: char, down: bool) {
        let mut h = self.held.get();
        if down == h.contains(&b) {
            return;
        }
        if down {
            h.push(b);
        } else {
            h.retain(|x| *x != b);
        }
        plat::button(b, down);
    }
    fn handle(&self, t: &str) {
        // It has to go: whatever it still says, before it has noticed or because it does not want to, does not count.
        if self.out.dead() {
            return;
        }
        let Some(op) = t.chars().next() else { return };
        if self.is_untried() && !matches!(op, 'p' | '{') {
            return;
        }
        let a = &t[op.len_utf8()..];
        if !matches!(op, 'p' | 'f' | '{') {
            self.used.store(crate::util::unix_ms(), Ordering::Relaxed);
        }
        match op {
            'm' => {
                if let Some([x, y]) = nums(a) {
                    plat::move_by(x.clamp(-4000.0, 4000.0), y.clamp(-4000.0, 4000.0));
                }
            }
            'a' => {
                if let (Some([x, y]), Some(m)) = (nums(a), self.monitor()) {
                    let p = m.at(x, y);
                    plat::move_to(p.0, p.1);
                }
            }
            'w' => {
                if let Some([y, x]) = nums(a) {
                    plat::wheel(y.clamp(-2400.0, 2400.0) as i32, x.clamp(-2400.0, 2400.0) as i32);
                }
            }
            'c' => {
                if let Some(b) = a.chars().next().filter(|b| BUTTONS.contains(*b)) {
                    self.button(b, false);
                    plat::button(b, true);
                    plat::button(b, false);
                    self.barred(Aim::Pointer);
                }
            }
            'b' => {
                let mut c = a.chars();
                if let (Some(b), Some(d)) = (c.next().filter(|b| BUTTONS.contains(*b)), c.next()) {
                    self.button(b, d == '1');
                    self.barred(Aim::Pointer);
                }
            }
            'T' => {
                let Some(m) = self.monitor() else { return };
                let ev: Vec<(char, u8, i32, i32)> = a
                    .split(';')
                    .take(10)
                    .filter_map(|e| {
                        let k = e.chars().next()?;
                        let [s, x, y] = nums(&e[k.len_utf8()..])?;
                        let p = m.at(x, y);
                        Some((k, s.clamp(0.0, 9.0) as u8, p.0, p.1))
                    })
                    .collect();
                touch().apply(self.id, &ev);
                if let Some(e) = ev.iter().find(|e| e.0 == 'd') {
                    self.barred(Aim::At(e.2, e.3));
                }
            }
            'k' => {
                if let Some((m, k)) = a.split_once(',') {
                    self.tap(m, k);
                    self.barred(Aim::Keys);
                }
            }
            'G' if !self.is_pc() => crate::gamepad::state(self, a),
            'B' if !self.is_pc() => boards::press(self, a),
            'K' => {
                let mut l = a.split(',');
                match (l.next().unwrap_or(""), l.next()) {
                    ("", _) => self.release_keys(),
                    (code, down) => self.key(code, down == Some("1"), l.next().and_then(|n| n.parse().ok()).filter(|n| (1..255).contains(n))),
                }
            }
            'L' => {
                let (caps, num) = (a.starts_with('1'), a.ends_with('1'));
                *self.locks.get() = Some((caps, num));
                plat::locks(caps, num);
            }
            't' => {
                plat::text(a);
                self.barred(Aim::Keys);
            }
            'r' => {
                // An address bar may have completed what was typed; one more character makes it drop its suggestion first.
                if let Some((n, s)) = a.split_once(',') {
                    let n = n.parse::<usize>().unwrap_or(0).min(2000);
                    if n > 0 {
                        plat::text("x");
                        plat::keys(&[(8, true), (8, false)].repeat(n + 1));
                    }
                    plat::text(s);
                    self.barred(Aim::Keys);
                }
            }
            'p' => {
                self.out.text(t);
                // Whoever waits for the lock screen to go does nothing meanwhile that would tell.
                if !self.shut.get().is_empty() {
                    self.shut();
                }
                if let Some(ms) = a.split_once(',').and_then(|x| x.1.parse::<u32>().ok()) {
                    self.ms.store(ms, Ordering::Relaxed);
                }
            }
            'f' => stream::seen(self, a.parse().unwrap_or(0)),
            'V' => match a {
                "m" => app().media.send(Cmd::Mute),
                _ => {
                    if let Some([v]) = nums(a) {
                        app().media.send(Cmd::Volume(v.clamp(0.0, 100.0) as u8));
                    }
                }
            },
            'P' => {
                let (c, x) = a.split_once(',').unwrap_or((a, ""));
                let n = x.parse::<f64>().unwrap_or(0.0);
                app().media.send(match c {
                    "play" => Cmd::Toggle,
                    "next" => Cmd::Next,
                    "prev" => Cmd::Prev,
                    "seek" => Cmd::Seek(n.max(0.0) as i64),
                    "skip" => Cmd::Skip(n as i64),
                    "src" => Cmd::Source(x.to_string()),
                    "outs" => Cmd::Outputs,
                    "out" => Cmd::Output(x.to_string()),
                    "mix" => Cmd::Shuffle(x == "1"),
                    "loop" => Cmd::Repeat(n.clamp(0.0, 2.0) as u8),
                    "rate" => Cmd::Rate(n.clamp(0.25, 4.0)),
                    "full" => Cmd::Full,
                    "intro" => Cmd::Intro,
                    "page" => Cmd::Page(x.to_string()),
                    "sub" | "lang" => match Pick::read(x) {
                        Some(p) if c == "sub" => Cmd::Subs(p),
                        Some(p) => Cmd::Lang(p),
                        None => return,
                    },
                    // The volume of one program: how loud, and which.
                    "app" => match x.split_once(',') {
                        Some(("m", id)) => Cmd::ProgramMute(id.into()),
                        Some((v, id)) => Cmd::Program(id.into(), v.parse::<f64>().ok().filter(|v| v.is_finite()).unwrap_or(0.0).clamp(0.0, 100.0) as u8),
                        None => return,
                    },
                    _ => return,
                });
            }
            '{' => {
                if let Ok(v) = serde_json::from_str::<Value>(t) {
                    self.command(&v);
                }
            }
            _ => {}
        }
    }
    /// The open windows, the one in front first.
    /// Windows quietly drops what is meant for a program that runs as administrator. The phone hears of it, once for every such window.
    pub fn barred(&self, aim: Aim) {
        self.shut();
        let id = plat::barred(aim);
        let old = std::mem::replace(&mut *self.barred.get(), id);
        if id.is_some() && id != old {
            self.out.json(&json!({"t": "barred"}));
        }
    }
    /// While the lock screen or the question for an administrator's permission is there, Windows takes nothing from any program. The phone hears of it once.
    pub fn shut(&self) {
        let now = plat::shut();
        if std::mem::replace(&mut *self.shut.get(), now) != now {
            self.out.json(&json!({"t": "shut", "v": now}));
        }
    }
    fn command(&self, v: &Value) {
        let text = |k: &str| v[k].as_str().unwrap_or("");
        if self.is_untried() {
            if text("t") != "agent" {
                return;
            }
            let slot = self.icon.get().clone().unwrap_or_default();
            if !app().remote.tried(&slot, v["home"] == true) {
                return self.dismiss("gone");
            }
            self.untried(None);
        }
        match text("t") {
            "mon" => {
                self.release();
                self.mon.store(v["i"].as_u64().unwrap_or(0) as usize, Ordering::Relaxed);
                stream::refresh(self);
            }
            "view" => stream::configure(self, v),
            // They are there for hands that hold a phone. Another PC has the mouse and the keys of this one, and nothing here that could tell it what is on the disk.
            "boards" | "own" | "board" | "menu" if self.is_pc() => {}
            // The phone as a gamepad: what its buttons press.
            "pad" if self.is_pc() => {}
            "pad" => crate::gamepad::speak(self, v),
            // The remotes: which there are, in its language; the one it shows now; the menu is open or not.
            "boards" => self.board.speak(self, text("lang")),
            // One that somebody makes, changes or throws away.
            "own" => {
                if boards::speak_own(v, |v| self.out.json(&v)) {
                    app().phones().iter().for_each(|s| s.board.again(s));
                }
            }
            "board" => self.board.show(self, text("id"), text("to")),
            "menu" => self.board.menu(v["v"] == true),
            "keyboard" => self.tell_keyboard(),
            "mark" => self.mark(v["n"].as_u64().unwrap_or(0)),
            "leave" => self.leaves.store(true, Ordering::Relaxed),
            "open" => {
                let f = app().cfg.get().favs.get(v["i"].as_u64().unwrap_or(99) as usize).cloned();
                if let Some(f) = f {
                    let ok = plat::open(&f.url);
                    app().event(if ok { "opened" } else { "open-failed" }, &[&f.name]);
                    self.out.json(&json!({"t": "opened", "ok": ok, "name": f.name}));
                }
            }
            "lang" => app().speak(text("v")),
            "skin" => app().wear(text("v")),
            "name" => app().rename(&self.device, text("v")),
            "favs" => {
                if let Ok(l) = serde_json::from_value::<Vec<Fav>>(v["l"].clone()) {
                    let l = clean_favs(l);
                    app().cfg.get().favs = l.clone();
                    app().save();
                    app().tell_phones(|| json!({"t": "favs", "l": app().cfg.get().favs}));
                }
            }
            "link" => {
                let u = text("u").trim();
                let web = ["http://", "https://"].iter().any(|p| u.len() > p.len() && u.get(..p.len()).is_some_and(|x| x.eq_ignore_ascii_case(p)));
                let ok = web && u.len() < 4000 && plat::open(u);
                app().event(if ok { "link" } else { "open-failed" }, &[clip(u.split('/').nth(2).unwrap_or(u), 60), &self.name()]);
                self.out.json(&json!({"t": "opened", "ok": ok, "name": ""}));
            }
            // The list of paired devices, also on a phone: another one may be lost or stolen.
            "devs" | "remove" if app().device(&self.device).is_some() => {
                if text("t") == "remove" {
                    app().forget(text("id"));
                }
                self.out.json(&json!({"t": "devs", "l": app().device_list(), "me": self.device}));
            }
            // It uses the address in this network, and wants to go on where it works from everywhere.
            "wider" if self.road() == Road::Home => app().remote.hand(self),
            "home" if self.road() != Road::Home => self.out.json(&json!({"t": "home", "k": app().home_key(&self.device)})),
            "move" if self.road() != Road::Home => self.out.json(&json!({"t": "move", "i": app().remote.moving(&self.device, true)})),
            "icon" if self.road() != Road::Home => self.out.json(&json!({"t": "icon", "i": app().remote.moving(&self.device, false)})),
            // What the phone says about itself, and what went wrong on it, also while there was no connection.
            "agent" => {
                if v["home"] == true && self.road() != Road::Home {
                    app().came_as_icon(&self.device);
                }
                log::line("phone", &format!("{} is {}{}", log::who(&self.device), log::browser(text("v")), if v["home"] == true { ", from its home screen" } else { "" }));
            }
            "oops" => {
                for x in v["l"].as_array().into_iter().flatten().take(12) {
                    log::line("phone", &format!("{}, {} s ago: {}", log::who(&self.device), x[0].as_u64().unwrap_or(0), log::harmless(x[1].as_str().unwrap_or(""))));
                }
            }
            // About something the PC has for it: "got", "back" (not now after all) or "no".
            "file" => send::said(self, text("id"), text("do")),
            "power" => power::ask(text("do"), v["min"].as_u64().unwrap_or(60)),
            _ => {}
        }
    }
}
