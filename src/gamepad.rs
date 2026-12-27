//! The phone as a gamepad. It sends the whole state of it, at most once for each picture of its screen and a few times a second while nothing changes, and here that becomes keys and the mouse, or
//! a pad that games take for a real one (plat::Pad).
//!
//! Nothing may stay pressed in a game when a phone falls silent, so everything is let go of after half a second without a word. While the right stick is held the mouse goes on by itself: the phone
//! only says where the stick is.
//!
//! What the buttons press, and how fast the mouse is, is kept in a file of its own beside the settings (versions before 3.3 throw away what they do not know in there).
use crate::app::app;
use crate::geom::{Aim, PadState};
use crate::keys::{self, Key};
use crate::session::Session;
use crate::util::Lock;
use crate::{config, log, plat};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

const FILE: &str = "gamepad.json";
/// Every button, in the order in which it stands in the letter from the phone, and what it presses at first. A key is called as web standards call its place on the keyboard, because that is
/// what games go by; a button of the mouse has an @ in front.
pub const BUTTONS: [(&str, &str); 16] = [
    ("A", "Space"), ("B", "KeyC"), ("X", "KeyR"), ("Y", "KeyF"), ("LB", "KeyQ"), ("RB", "KeyE"), ("LT", "@right"), ("RT", "@left"), ("L3", "ShiftLeft"), ("R3", "@middle"),
    ("View", "Tab"), ("Menu", "Escape"), ("up", "ArrowUp"), ("right", "ArrowRight"), ("down", "ArrowDown"), ("left", "ArrowLeft"),
];
/// The left stick, up, left, down and right.
const STICK: [&str; 4] = ["KeyW", "KeyA", "KeyS", "KeyD"];
/// So far a stick has to go before that counts as a key.
const FAR: f64 = 0.38;
/// Silence for so long: nothing is held any more. And for so long: it is no longer there.
const SILENT: Duration = Duration::from_millis(500);
const AWAY: Duration = Duration::from_secs(20);
const GIVES: Duration = Duration::from_secs(2);
/// While the mouse moves, and while there is only the time to watch.
const STEP: Duration = Duration::from_millis(8);
const WATCH: Duration = Duration::from_millis(60);
/// A wheel that is held turns so often.
const WHEEL: Duration = Duration::from_millis(110);
/// As many as Windows has places for.
const PLAYERS: usize = 4;

// ---- what the buttons press ----

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    keys: BTreeMap<String, String>,
    /// How fast the mouse is, 0 to 100.
    speed: u8,
}
impl Default for Kept {
    fn default() -> Self {
        Kept { keys: BUTTONS.iter().map(|b| (b.0.into(), b.1.into())).collect(), speed: 50 }
    }
}
impl Kept {
    /// Whatever makes no sense is as it was at first.
    fn repaired(mut self) -> Kept {
        self.speed = self.speed.min(100);
        self.keys = BUTTONS.iter().map(|b| (b.0.to_string(), self.keys.remove(b.0).filter(|k| k.is_empty() || Out::of(k).is_some()).unwrap_or(b.1.into()))).collect();
        self
    }
    fn outs(&self) -> [Option<Out>; 16] {
        BUTTONS.map(|b| self.keys.get(b.0).and_then(|k| Out::of(k)))
    }
}
/// Something that can be pressed.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Out {
    Key(u16),
    Mouse(char),
    /// Up is 1, down is -1.
    Wheel(i32),
}
impl Out {
    fn of(name: &str) -> Option<Out> {
        Some(match name {
            "@left" => Out::Mouse('l'),
            "@right" => Out::Mouse('r'),
            "@middle" => Out::Mouse('m'),
            "@up" => Out::Wheel(1),
            "@down" => Out::Wheel(-1),
            _ => Out::Key(keys::place(name)?),
        })
    }
    fn press(self, down: bool) {
        match self {
            Out::Key(place) => plat::press(Key { place, means: None }, down),
            Out::Mouse(b) => plat::button(b, down),
            Out::Wheel(n) if down => plat::wheel(n * 120, 0),
            Out::Wheel(_) => {}
        }
    }
}

// ---- who plays ----

struct Hand {
    /// The device. A line that breaks and comes back is still the same player.
    who: String,
    seen: Instant,
    state: PadState,
    /// What is down for it right now.
    held: Vec<Out>,
    /// With a pad of its own: which one, counted from 0.
    pad: Option<(usize, plat::Pad)>,
    turned: Instant,
}
#[derive(Default)]
struct All {
    kept: Option<Kept>,
    outs: [Option<Out>; 16],
    hands: Vec<Hand>,
    runs: bool,
}
static ALL: Mutex<All> = Mutex::new(All { kept: None, outs: [None; 16], hands: Vec::new(), runs: false });
static BELL: Condvar = Condvar::new();

impl All {
    fn kept(&mut self) -> &mut Kept {
        if self.kept.is_none() {
            let k = std::fs::read(app().dir.join(FILE)).ok().and_then(|b| serde_json::from_slice::<Kept>(&b).ok()).unwrap_or_default().repaired();
            self.outs = k.outs();
            self.kept = Some(k);
        }
        self.kept.as_mut().unwrap()
    }
}
impl Hand {
    /// Everything that this state means is down now, and nothing else.
    fn hold(&mut self, outs: &[Option<Out>; 16]) -> bool {
        let s = &self.state;
        let mut want: Vec<Out> = Vec::new();
        if self.pad.is_none() {
            let sides = [s.ly < -FAR, s.lx < -FAR, s.ly > FAR, s.lx > FAR];
            let stick = STICK.iter().zip(sides).filter(|x| x.1).filter_map(|x| Out::of(x.0));
            for o in outs.iter().enumerate().filter(|(i, _)| s.buttons >> i & 1 != 0).filter_map(|(_, o)| *o).chain(stick) {
                if !want.contains(&o) {
                    want.push(o);
                }
            }
        }
        self.held.iter().filter(|o| !want.contains(o)).for_each(|o| o.press(false));
        let new: Vec<Out> = want.iter().filter(|o| !self.held.contains(o)).copied().collect();
        new.iter().for_each(|o| o.press(true));
        if new.iter().any(|o| matches!(o, Out::Wheel(_))) {
            self.turned = Instant::now();
        }
        self.held = want;
        !new.is_empty()
    }
    fn rest(&mut self, outs: &[Option<Out>; 16]) {
        self.state = PadState::default();
        self.hold(outs);
        if let Some((_, p)) = &self.pad {
            p.set(&self.state);
        }
    }
    fn moves(&self) -> bool {
        self.pad.is_none() && (self.state.rx != 0.0 || self.state.ry != 0.0 || self.held.iter().any(|o| matches!(o, Out::Wheel(_))))
    }
}

/// "k,BUTTONS,LX,LY,RX,RY": k for keys and mouse, x for a pad. The buttons are a number with a bit for each, the sticks go from -1000 to 1000, right and down. Nothing at all: it was put away.
pub fn state(s: &Session, letter: &str) {
    let who = who(s);
    let mut l = letter.split(',');
    let kind = l.next().unwrap_or("");
    if kind.is_empty() {
        return gone(&who);
    }
    let n: Vec<i32> = l.filter_map(|x| x.parse().ok()).collect();
    let &[buttons, lx, ly, rx, ry] = n.as_slice() else { return };
    let part = |v: i32| v.clamp(-1000, 1000) as f64 / 1000.0;
    let new = PadState { buttons: buttons as u16, lx: part(lx), ly: part(ly), rx: part(rx), ry: part(ry) };
    let mut all = ALL.get();
    all.kept();
    let outs = all.outs;
    let at = match all.hands.iter().position(|h| h.who == who && h.pad.is_some() == (kind == "x")) {
        Some(i) => i,
        None => {
            // It plays the other way from now on.
            if let Some(i) = all.hands.iter().position(|h| h.who == who) {
                all.hands.remove(i).rest(&outs);
            }
            // Whoever has the keyboard and says nothing any more does not keep it from others.
            if let Some(i) = all.hands.iter().position(|h| h.pad.is_none() && kind != "x" && h.seen.elapsed() > GIVES) {
                all.hands.remove(i).rest(&outs);
            }
            match join(&all, &who, kind == "x") {
                Ok(h) => {
                    s.out.json(&json!({"t": "pad", "on": kind, "n": h.pad.as_ref().map(|p| p.0 + 1)}));
                    all.hands.push(h);
                    all.hands.len() - 1
                }
                Err(why) => {
                    drop(all);
                    return s.out.json(&json!({"t": "pad", "no": why}));
                }
            }
        }
    };
    let h = &mut all.hands[at];
    h.seen = Instant::now();
    h.state = new;
    let pressed = h.hold(&outs);
    if let Some((_, p)) = &h.pad {
        p.set(&h.state);
    }
    let run = h.moves() || !all.runs;
    if !all.runs {
        all.runs = std::thread::Builder::new().name("gamepad".into()).stack_size(256 << 10).spawn(|| if std::panic::catch_unwind(watch).is_err() { ALL.get().runs = false }).is_ok();
    }
    drop(all);
    if run {
        BELL.notify_one();
    }
    if pressed {
        s.barred(Aim::Keys);
    }
}
fn join(all: &All, who: &str, pad: bool) -> Result<Hand, &'static str> {
    let pad = if pad {
        let n = (0..PLAYERS).find(|n| !all.hands.iter().any(|h| h.pad.as_ref().is_some_and(|p| p.0 == *n))).ok_or("full")?;
        Some((n, plat::Pad::new().ok_or("none")?))
    } else {
        // There is only one keyboard and one mouse.
        if all.hands.iter().any(|h| h.pad.is_none()) {
            return Err("taken");
        }
        None
    };
    Ok(Hand { who: who.into(), seen: Instant::now(), state: PadState::default(), held: Vec::new(), pad, turned: Instant::now() })
}
/// Devices from before 3.0 have no name of their own.
fn who(s: &Session) -> String {
    if s.device.is_empty() { format!("#{}", s.id) } else { s.device.clone() }
}
/// It was put away.
fn gone(who: &str) {
    let mut all = ALL.get();
    let outs = all.outs;
    if let Some(i) = all.hands.iter().position(|h| h.who == who) {
        all.hands.remove(i).rest(&outs);
    }
}
/// Its line is gone. It may come back in a moment, so the place stays, but nothing is held.
pub fn dropped(s: &Session) {
    let who = who(s);
    let mut all = ALL.get();
    let outs = all.outs;
    all.hands.iter_mut().filter(|h| h.who == who).for_each(|h| h.rest(&outs));
}
/// The program ends.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn over() {
    let mut all = ALL.get();
    let outs = all.outs;
    all.hands.drain(..).for_each(|mut h| h.rest(&outs));
}

/// Moves the mouse while a stick is held, and lets go of everything when nobody speaks any more.
fn watch() {
    let mut last = Instant::now();
    let mut all = ALL.get();
    loop {
        let now = Instant::now();
        let dt = (now - last).as_secs_f64().min(0.05);
        last = now;
        let outs = all.outs;
        let speed = all.kept().speed;
        for h in &mut all.hands {
            let quiet = now - h.seen;
            if quiet > SILENT && (!h.held.is_empty() || h.state != PadState::default()) {
                h.rest(&outs);
            }
            if h.pad.is_none() && (h.state.rx, h.state.ry) != (0.0, 0.0) {
                let (x, y) = pace(h.state.rx, h.state.ry, speed);
                plat::nudge(x * dt, y * dt);
            }
            if now - h.turned >= WHEEL {
                h.turned = now;
                h.held.iter().filter(|o| matches!(o, Out::Wheel(_))).for_each(|o| o.press(true));
            }
        }
        all.hands.retain(|h| now - h.seen < AWAY);
        if all.hands.is_empty() {
            all.runs = false;
            return;
        }
        if all.hands.iter().any(Hand::moves) {
            drop(all);
            std::thread::sleep(STEP);
            all = ALL.get();
        } else {
            all = BELL.wait_timeout(all, WATCH).unwrap_or_else(|e| e.into_inner()).0;
            last = Instant::now();
        }
    }
}
/// Points a second. A little way aims, all the way turns around.
fn pace(x: f64, y: f64, speed: u8) -> (f64, f64) {
    let far = x.hypot(y).min(1.0);
    if far < 0.04 {
        return (0.0, 0.0);
    }
    let most = 260.0 * 2f64.powf(speed as f64 / 100.0 * 4.0);
    let v = most * far.powf(1.8) / far;
    (x * v, y * v)
}

// ---- its settings ----

fn settings(all: &mut All) -> Value {
    let k = all.kept();
    json!({"t": "pad", "keys": k.keys, "speed": k.speed, "xbox": plat::pads()})
}
/// What a phone wants to know or to have otherwise.
pub fn speak(s: &Session, v: &Value) {
    let mut all = ALL.get();
    match v["do"].as_str().unwrap_or("") {
        "open" => {
            plat::try_pads();
            let v = settings(&mut all);
            return s.out.json(&v);
        }
        "keys" => {
            let new: BTreeMap<String, String> = serde_json::from_value(v["keys"].clone()).unwrap_or_default();
            let k = all.kept();
            k.keys.extend(new.into_iter().filter(|x| BUTTONS.iter().any(|b| b.0 == x.0) && (x.1.is_empty() || Out::of(&x.1).is_some())));
        }
        "reset" => all.kept().keys = Kept::default().keys,
        "speed" => all.kept().speed = v["v"].as_u64().unwrap_or(50).min(100) as u8,
        _ => return,
    }
    // Nothing may be left hanging that no button presses any more.
    let outs = all.outs;
    all.hands.iter_mut().filter(|h| h.pad.is_none()).for_each(|h| h.rest(&outs));
    all.outs = all.kept().outs();
    if config::write_as(&app().dir, FILE, &serde_json::to_vec_pretty(all.kept()).unwrap_or_default()).is_err() {
        log::line("gamepad", "the keys could not be written down");
    }
    let v = settings(&mut all);
    drop(all);
    app().tell_phones(|| v.clone());
}
/// Now it is known whether this PC has pads.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn known() {
    let v = settings(&mut ALL.get());
    app().tell_phones(|| v.clone());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_of_a_file() {
        assert!(BUTTONS.iter().all(|b| Out::of(b.1).is_some()) && STICK.iter().all(|k| Out::of(k).is_some()));
        let k: Kept = serde_json::from_str(r#"{"keys":{"A":"KeyJ","B":"","X":"nonsense","Q":"KeyA","RT":"@up"},"speed":200}"#).unwrap();
        let k = k.repaired();
        assert_eq!((k.keys["A"].as_str(), k.keys["B"].as_str(), k.keys["X"].as_str(), k.keys["RT"].as_str(), k.keys.len(), k.speed), ("KeyJ", "", "KeyR", "@up", 16, 100));
        assert_eq!((k.outs()[0], k.outs()[1], k.outs()[7]), (Some(Out::Key(0x24)), None, Some(Out::Wheel(1))));
    }
    #[test]
    fn faster_with_every_step() {
        let v = |x, s| pace(x, 0.0, s).0;
        assert!(v(0.02, 50) == 0.0 && v(0.3, 50) < v(1.0, 50) * 0.3 && v(1.0, 0) < v(1.0, 50) && v(1.0, 50) < v(1.0, 100) && v(-1.0, 50) == -v(1.0, 50));
        assert!((900.0..1200.0).contains(&v(1.0, 50)));
    }
}
