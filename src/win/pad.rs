//! A gamepad that Windows shows to games like a real one, by its own InputInjector. No driver is brought along or installed.
//!
//! Each pad lives in a small process of its own, this very program started once more. That is not for show: now and then InputInjector takes the process down with it while a pad is being made
//! (seen on Windows 11, when another one had just been taken away), and that must never be the one with everything in it. And a pad is only gone for good when its process is. It ends by itself when nobody holds the other end of its line.

use crate::geom::PadState;
use crate::util::Lock;
use std::io::{BufRead, Write};
use std::os::windows::process::CommandExt;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::Gaming::Input::GamepadButtons;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
use windows::Win32::System::Threading::CREATE_NO_WINDOW;
use windows::Win32::UI::Input::XboxController::{XInputGetState, XINPUT_STATE};
use windows::UI::Input::Preview::Injection::{InjectedInputGamepadInfo, InputInjector};

const ARG: &str = "--pad";
/// So often it is tried again when Windows takes one down, and so long one may take until it can be seen.
const TRIES: usize = 12;
const COMES: Duration = Duration::from_secs(3);

pub struct Pad(Arc<Line>);
struct Line {
    state: Mutex<PadState>,
    /// Whoever has the pad has let go of it.
    over: AtomicBool,
    to: Mutex<Option<ChildStdin>>,
}
impl Pad {
    /// It is there a moment later. Until then it only remembers what it is told.
    pub fn new() -> Option<Pad> {
        let l = Arc::new(Line { state: Mutex::default(), over: AtomicBool::new(false), to: Mutex::new(None) });
        let own = l.clone();
        std::thread::Builder::new().name("pad".into()).stack_size(128 << 10).spawn(move || own.keep()).ok()?;
        Some(Pad(l))
    }
    pub fn set(&self, s: &PadState) {
        *self.0.state.get() = *s;
        self.0.say();
    }
}
impl Drop for Pad {
    fn drop(&mut self) {
        self.0.over.store(true, Relaxed);
        // The other end hears that nobody is there any more.
        *self.0.to.get() = None;
    }
}
impl Line {
    fn say(&self) {
        let s = *self.state.get();
        let mut to = self.to.get();
        if let Some(t) = to.as_mut() {
            if writeln!(t, "{} {} {} {} {}", s.buttons, s.lx, s.ly, s.rx, s.ry).and_then(|_| t.flush()).is_err() {
                *to = None;
            }
        }
    }
    /// As long as somebody wants it there is one.
    fn keep(&self) {
        let mut left = TRIES;
        while left > 0 && !self.over.load(Relaxed) {
            left -= 1;
            let Some((mut c, seen)) = make() else { return };
            if seen {
                left = TRIES;
                let to = c.stdin.take();
                if self.over.load(Relaxed) {
                    drop(to);
                } else {
                    *self.to.get() = to;
                    self.say();
                }
            }
            end(c, seen);
            *self.to.get() = None;
        }
    }
}
/// Starts one. Whether games can see it, it says itself.
fn make() -> Option<(Child, bool)> {
    let mut c = Command::new(std::env::current_exe().ok()?).arg(ARG).creation_flags(CREATE_NO_WINDOW.0).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let mut word = String::new();
    let seen = c.stdout.take().is_some_and(|o| std::io::BufReader::new(o).read_line(&mut word).is_ok()) && word.trim() == "here";
    Some((c, seen))
}
/// Waits for one that is in use. One that is of no use is asked to go: if it is just taken away, Windows is not done with its pad for a while, and the next one falls over it.
fn end(mut c: Child, wanted: bool) {
    if !wanted {
        drop(c.stdin.take());
        let t0 = Instant::now();
        while t0.elapsed() < COMES && matches!(c.try_wait(), Ok(None)) {
            std::thread::sleep(Duration::from_millis(20));
        }
        let _ = c.kill();
    }
    let _ = c.wait();
}

// ---- whether this PC can do it. That is only known once it has worked ----

/// 0: nobody has tried. 1: somebody is trying. 2: no. 3: yes.
static KNOWN: AtomicU8 = AtomicU8::new(0);
/// null as long as it is not known.
pub fn pads() -> Option<bool> {
    match KNOWN.load(Relaxed) {
        2 => Some(false),
        3 => Some(true),
        _ => None,
    }
}
pub fn try_pads() {
    if KNOWN.compare_exchange(0, 1, Relaxed, Relaxed).is_err() {
        return;
    }
    let find = || {
        let ok = (0..TRIES).any(|_| match make() {
            Some((c, seen)) => {
                end(c, false);
                seen
            }
            None => false,
        });
        crate::log::line("gamepad", if ok { "Windows can show games a pad" } else { "Windows cannot show games a pad" });
        KNOWN.store(if ok { 3 } else { 2 }, Relaxed);
        crate::gamepad::known();
    };
    if std::thread::Builder::new().name("pads".into()).stack_size(128 << 10).spawn(find).is_err() {
        KNOWN.store(0, Relaxed);
    }
}

// ---- the process with the pad ----

pub fn helper(args: &[String]) -> bool {
    let is = args.first().is_some_and(|a| a == ARG);
    if is {
        let _ = run();
        std::process::exit(0);
    }
    is
}
/// How many pads games can see.
fn count() -> usize {
    (0..4).filter(|i| unsafe { XInputGetState(*i, &mut XINPUT_STATE::default()) } == 0).count()
}
fn run() -> windows::core::Result<()> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    let before = count();
    let i = InputInjector::TryCreate()?;
    i.InitializeGamepadInjection()?;
    let t0 = Instant::now();
    loop {
        i.InjectGamepadInput(&InjectedInputGamepadInfo::new()?)?;
        if count() > before {
            break;
        }
        if t0.elapsed() > COMES {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(30));
    }
    println!("here");
    for l in std::io::stdin().lock().lines() {
        let Ok(l) = l else { break };
        let n: Vec<f64> = l.split(' ').filter_map(|x| x.parse().ok()).collect();
        if let &[b, lx, ly, rx, ry] = n.as_slice() {
            let p = InjectedInputGamepadInfo::new()?;
            let b = b as u16;
            let on = |i: u16| (b >> i & 1) as f64;
            p.SetButtons(buttons(b))?;
            p.SetLeftTrigger(on(6))?;
            p.SetRightTrigger(on(7))?;
            // Windows counts upwards.
            p.SetLeftThumbstickX(lx)?;
            p.SetLeftThumbstickY(-ly)?;
            p.SetRightThumbstickX(rx)?;
            p.SetRightThumbstickY(-ry)?;
            i.InjectGamepadInput(&p)?;
        }
    }
    Ok(())
}
fn buttons(b: u16) -> GamepadButtons {
    use GamepadButtons as G;
    // In the order of gamepad::BUTTONS. The two triggers are no buttons.
    let l = [G::A, G::B, G::X, G::Y, G::LeftShoulder, G::RightShoulder, G::None, G::None, G::LeftThumbstick, G::RightThumbstick, G::View, G::Menu, G::DPadUp, G::DPadRight, G::DPadDown, G::DPadLeft];
    l.iter().enumerate().filter(|(i, _)| b >> i & 1 != 0).fold(G::None, |a, (_, x)| a | *x)
}
