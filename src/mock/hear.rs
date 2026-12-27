//! A pretend loudspeaker: a tone as long as a test wants one. What packs it does not listen to it, but hands out a real recording of the same length, piece by piece.
use crate::hear::RATE;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::time::{Duration, Instant};

/// How high the tone is, 0 for none, and which loudspeaker is in use, 0 for none.
pub static TONE: AtomicU32 = AtomicU32::new(0);
pub static SPEAKER: AtomicU32 = AtomicU32::new(1);
/// Windows hands out the sound of 10 ms at a time.
const TURN: u32 = 10;

pub struct Ear {
    speaker: u32,
    next: Instant,
    /// Where in its wave the tone is.
    at: f64,
}
impl Ear {
    pub fn open() -> Result<Ear, String> {
        match SPEAKER.load(Relaxed) {
            0 => Err("there is no output".into()),
            speaker => Ok(Ear { speaker, next: Instant::now(), at: 0.0 }),
        }
    }
    /// Adds what has come since the last time, and waits a moment for it. If nothing plays there is nothing.
    pub fn next(&mut self, to: &mut Vec<i16>) -> Result<(), String> {
        if SPEAKER.load(Relaxed) != self.speaker {
            return Err("another output".into());
        }
        self.next += Duration::from_millis(TURN as u64);
        std::thread::sleep(self.next.saturating_duration_since(Instant::now()));
        let tone = TONE.load(Relaxed) as f64;
        if tone == 0.0 {
            return Ok(());
        }
        for _ in 0..RATE as u32 * TURN / 1000 {
            let v = ((self.at * std::f64::consts::TAU).sin() * 12_000.0) as i16;
            to.extend([v, v]);
            self.at = (self.at + tone / RATE as f64).fract();
        }
        Ok(())
    }
}

/// `COOKIMOTE_AAC` is a recording in packets with a head each (ADTS). Without it this PC has nothing to pack with.
pub struct Packer(Vec<Vec<u8>>, usize);
impl Packer {
    pub const SIZE: usize = 1024;
    pub fn new() -> Option<Packer> {
        let all = std::fs::read(std::env::var("COOKIMOTE_AAC").ok()?).ok()?;
        let (mut l, mut rest) = (Vec::new(), &all[..]);
        while rest.len() > 7 {
            let n = (rest[3] as usize & 3) << 11 | (rest[4] as usize) << 3 | rest[5] as usize >> 5;
            let (one, more) = rest.split_at_checked(n)?;
            l.push(one[7..].to_vec());
            rest = more;
        }
        (!l.is_empty()).then_some(Packer(l, 0))
    }
    pub fn put(&mut self, _: &[i16], each: &mut dyn FnMut(&[u8])) {
        each(&self.0[self.1 % self.0.len()]);
        self.1 += 1;
    }
}
