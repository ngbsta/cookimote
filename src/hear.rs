//! The sound of this PC, for whoever wants to hear it elsewhere. It is taken where it goes to the speakers, so nothing changes for somebody who sits here, and no microphone is touched.
//! In the same house it goes as it is. From afar it is packed first, and a Windows without anything to pack it with has to stay silent. See "Sound" in docs/protocol.md.
use crate::link::Road;
use crate::session::Session;
use crate::{log, plat};
use serde_json::json;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// So many values a second, in each of the two channels.
pub const RATE: usize = 48_000;
/// So many go into one packet as they are: 5 ms, which is what fits into a packet of the network.
const PLAIN: usize = 240;
/// After so much silence nothing goes out any more, until there is something to hear again.
const TAIL: usize = RATE * 3 / 10;
/// If nothing has come from the speakers for so long, nothing plays. Before that it is only late.
const IDLE: Duration = Duration::from_millis(60);

/// Somebody hears it for as long as this is kept.
pub struct Heard(Arc<AtomicBool>);
impl Drop for Heard {
    fn drop(&mut self) {
        self.0.store(true, Relaxed);
    }
}
pub fn begin(to: Arc<Session>) -> Heard {
    let over = Arc::new(AtomicBool::new(false));
    let o = over.clone();
    let _ = std::thread::Builder::new().name("hear".into()).stack_size(512 << 10).spawn(move || run(&to, &|| o.load(Relaxed) || to.out.dead()));
    Heard(over)
}

/// Another output may be chosen at any time, or the last one unplugged. Then it goes on with the next one.
fn run(to: &Session, over: &dyn Fn() -> bool) {
    let mut strip = Strip::new(to);
    let mut why = String::new();
    while !over() {
        let e = match plat::Ear::open() {
            Ok(mut ear) => strip.follow(&mut ear, over),
            Err(e) => Err(e),
        };
        let Err(e) = e else { return };
        if e != why {
            log::line("sound", &format!("{e}; it is tried again"));
            why = e;
        }
        std::thread::sleep(Duration::from_millis(300));
    }
}

/// What goes out, one piece after the other.
struct Strip<'a> {
    to: &'a Session,
    /// Counts up whenever the other end has to get ready for something else.
    turn: u8,
    far: Option<bool>,
    packer: Option<plat::Packer>,
    /// It would have to be packed, and nothing here can do that.
    mute: bool,
    since: Instant,
    /// How many values there have been before the next one, silence included: what comes in here, and what comes out of the packer.
    at: u64,
    out: u64,
    /// What does not fill a packet yet.
    rest: Vec<i16>,
    silent: usize,
}
impl Strip<'_> {
    fn new(to: &Session) -> Strip<'_> {
        Strip { to, turn: 0, far: None, packer: None, mute: false, since: Instant::now(), at: 0, out: 0, rest: Vec::new(), silent: TAIL }
    }
    /// How it goes over. As it is it takes ten times as much, which a long way does not always have.
    fn begin(&mut self, far: bool) {
        self.turn = self.turn.wrapping_add(1);
        self.far = Some(far);
        self.packer = if far { plat::Packer::new() } else { None };
        self.mute = far && self.packer.is_none();
        self.rest.clear();
        self.out = self.at;
        if self.mute {
            log::line("sound", "not sent: this Windows has nothing to pack it with");
            return self.to.out.json(&json!({"t": "sound", "no": "pack"}));
        }
        let mut v = json!({"t": "sound", "n": self.turn, "codec": "pcm-s16", "rate": RATE, "ch": 2});
        if self.packer.is_some() {
            // What is in the packets, as the head of an MP4 file would say it: AAC-LC, 48 kHz, two channels.
            (v["codec"], v["d"]) = (json!("mp4a.40.2"), json!("EZA"));
        }
        self.to.out.json(&v);
    }
    fn size(&self) -> usize {
        if self.packer.is_some() { plat::Packer::SIZE } else { PLAIN }
    }
    fn follow(&mut self, ear: &mut plat::Ear, over: &dyn Fn() -> bool) -> Result<(), String> {
        let mut new = Vec::new();
        let mut last = Instant::now();
        while !over() {
            let far = self.to.road() == Road::Far;
            if self.far != Some(far) {
                self.begin(far);
            }
            new.clear();
            ear.next(&mut new)?;
            if new.is_empty() {
                if last.elapsed() < IDLE {
                    continue;
                }
                new.resize(2 * (last.elapsed().as_micros() as usize * RATE / 1_000_000), 0);
            }
            last = Instant::now();
            self.take(&new);
        }
        Ok(())
    }
    fn take(&mut self, new: &[i16]) {
        if self.mute {
            return;
        }
        let rested = self.silent >= TAIL;
        self.silent = if new.iter().all(|v| *v == 0) { self.silent + new.len() / 2 } else { 0 };
        if self.silent >= TAIL {
            self.rest.clear();
            return;
        }
        if rested {
            self.at = self.at.max((self.since.elapsed().as_secs_f64() * RATE as f64) as u64);
            self.out = self.at;
        }
        self.rest.extend_from_slice(new);
        let size = self.size();
        while self.rest.len() >= 2 * size {
            let piece: Vec<i16> = self.rest.drain(..2 * size).collect();
            self.at += size as u64;
            self.send(&piece);
        }
    }
    fn send(&mut self, piece: &[i16]) {
        let (to, turn, out) = (self.to, self.turn, &mut self.out);
        // One of them may get lost, so each says where it belongs.
        let mut say = |b: &[u8], n: usize| {
            to.out.sound(&[&[turn][..], &(*out as u32).to_be_bytes(), b].concat());
            *out += n as u64;
        };
        match &mut self.packer {
            Some(p) => p.put(piece, &mut |b| say(b, plat::Packer::SIZE)),
            None => say(&piece.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>(), piece.len() / 2),
        }
    }
}
