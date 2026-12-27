//! iTunes: made to be steered by other programs, through COM. It is let go after every question, because as long as somebody holds on
//! to it, it warns when it is closed. And it is only asked while its window is there, because asking would open it.
use super::*;
use std::sync::mpsc;
use crate::plat::ole::{call, get, number, text};
use windows::Win32::System::Com::*;
use windows::Win32::System::Variant::VARIANT;

pub static CARDS: &[Card] = &[Card { name: "iTunes", exes: &["itunes"], meet: Some(|| Box::new(ITunes::new())), ..CARD }];

fn look() -> Option<Show> {
    unsafe {
        let id = CLSIDFromProgID(windows::core::w!("iTunes.Application")).ok()?;
        let i: IDispatch = CoCreateInstance(&id, None, CLSCTX_LOCAL_SERVER).ok()?;
        let t = get(&i, "CurrentTrack").and_then(|v| IDispatch::try_from(&v).ok())?;
        let dur = number(&t, "Duration") * 1000;
        Some(Show {
            title: text(&t, "Name"), artist: text(&t, "Artist"), album: text(&t, "Album"), playing: number(&i, "PlayerState") == 1, pos: number(&i, "PlayerPosition") * 1000, dur, rate: 1.0,
            can_seek: dur > 0, can_next: true, can_prev: true, ..Default::default()
        })
    }
}
fn act(c: &Cmd) -> Option<()> {
    unsafe {
        let id = CLSIDFromProgID(windows::core::w!("iTunes.Application")).ok()?;
        let i: IDispatch = CoCreateInstance(&id, None, CLSCTX_LOCAL_SERVER).ok()?;
        let go = |n: &str| call(&i, n, DISPATCH_METHOD, None).map(drop);
        let place = |ms: i64| call(&i, "PlayerPosition", DISPATCH_PROPERTYPUT, Some(VARIANT::from((ms.max(0) / 1000) as i32))).map(drop);
        match c {
            Cmd::Toggle => go("PlayPause"),
            Cmd::Next => go("NextTrack"),
            Cmd::Prev => go("BackTrack"),
            Cmd::Seek(to) => place(*to),
            Cmd::Skip(d) => place(number(&i, "PlayerPosition") * 1000 + d),
            _ => None,
        }
    }
}

type Job = Box<dyn FnOnce() + Send>;
/// It can keep one waiting for as long as it likes, for example while it shows a question. So it is spoken to on a thread of its own.
struct ITunes {
    jobs: mpsc::Sender<Job>,
    late: Option<mpsc::Receiver<Option<Show>>>,
}
impl ITunes {
    fn new() -> Self {
        let (jobs, rx) = mpsc::channel::<Job>();
        let _ = std::thread::Builder::new().name("itunes".into()).stack_size(256 << 10).spawn(move || {
            let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
            rx.into_iter().for_each(|j| j());
        });
        ITunes { jobs, late: None }
    }
}
impl Talk for ITunes {
    fn look(&mut self, _: &Win) -> Look {
        let rx = self.late.take().unwrap_or_else(|| {
            let (tx, rx) = mpsc::channel();
            let _ = self.jobs.send(Box::new(move || {
                let _ = tx.send(look());
            }));
            rx
        });
        match rx.recv_timeout(Duration::from_millis(350)) {
            Ok(Some(s)) => Look::On(s),
            Ok(None) => Look::Nothing,
            Err(_) => {
                self.late = Some(rx);
                Look::Quiet
            }
        }
    }
    fn act(&mut self, _: &Win, c: &Cmd) -> bool {
        let c = c.clone();
        self.jobs.send(Box::new(move || {
            act(&c);
        })).is_ok()
    }
}
