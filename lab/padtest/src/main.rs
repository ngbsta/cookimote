//! src/win/pad.rs as it is, with nothing of the rest: on Windows 11 for ARM only a program made for that can use InputInjector.
#![allow(dead_code)]
mod util { use std::sync::{Mutex, MutexGuard}; pub trait Lock<T> { fn get(&self) -> MutexGuard<'_, T>; } impl<T> Lock<T> for Mutex<T> { fn get(&self) -> MutexGuard<'_, T> { self.lock().unwrap_or_else(|e| e.into_inner()) } } }
mod geom { #[derive(Clone, Copy, Default, PartialEq, Debug)] pub struct PadState { pub buttons: u16, pub lx: f64, pub ly: f64, pub rx: f64, pub ry: f64 } }
mod log { pub fn line(a: &str, b: &str) { println!("log {a}: {b}"); } }
mod gamepad { pub fn known() { println!("known: {:?}", crate::pad::pads()); } }

#[path = "../../../src/win/pad.rs"]
mod pad;
use geom::PadState;
use std::{thread::sleep, time::{Duration, Instant}};
use windows::Win32::UI::Input::XboxController::*;
fn all() -> Vec<XINPUT_GAMEPAD> { (0..4).filter_map(|i| { let mut s = XINPUT_STATE::default(); (unsafe { XInputGetState(i, &mut s) } == 0).then_some(s.Gamepad) }).collect() }
fn wait(f: impl Fn() -> bool, ms: u64) -> Option<f64> { let t = Instant::now(); while t.elapsed() < Duration::from_millis(ms) { if f() { return Some(t.elapsed().as_secs_f64() * 1000.0); } sleep(Duration::from_micros(200)); } None }
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect(); if pad::helper(&args) { return; }
    let show = || all().iter().map(|g| (g.wButtons.0, g.sThumbLX, g.sThumbRY)).collect::<Vec<_>>();
    if args[0] == "look" { sleep(Duration::from_millis(100)); println!("        another process sees {:?}", show()); return; }
    let look = || { let o = std::process::Command::new(std::env::current_exe().unwrap()).arg("look").output().unwrap(); print!("{}", String::from_utf8_lossy(&o.stdout)); };
    let many = |s: &str| args[0].contains(s);
    let mut bad = 0; let mut check = |n: &str, ok: bool, i: String| { println!("{} {n} {i}", if ok { "ok   " } else { "FAIL " }); bad += !ok as i32; };
    pad::try_pads(); let t = wait(|| pad::pads().is_some(), 60000); check("it is known whether there can be pads", pad::pads() == Some(true), format!("{t:?} ms")); wait(|| all().is_empty(), 4000);
    let (mut came, mut slow) = (0, 0.0f64);
    for k in 0..if many("a") || many("c") { 24 } else { 0 } { let p = pad::Pad::new().unwrap(); p.set(&PadState { buttons: 16, lx: 0.5, ry: -1.0, ..Default::default() }); let t = wait(|| all().iter().any(|g| g.wButtons.0 == 0x100 && (15000..18000).contains(&g.sThumbLX) && g.sThumbRY > 32000), 15000); if let Some(t) = t { came += 1; slow = slow.max(t); } else { println!("      {k}: {:?}", all().iter().map(|g| (g.wButtons.0, g.sThumbLX, g.sThumbRY)).collect::<Vec<_>>()); look(); } drop(p); if wait(|| all().is_empty(), 6000).is_none() { println!("      {k}: still there"); } if many("c") { sleep(Duration::from_secs(4)); } }
    check("it comes every time, with what it was told before it was there", came == if many("a") || many("c") { 24 } else { 0 }, format!("{came} of them, the slowest after {slow:.0} ms"));
    let l: Vec<_> = (0..4).map(|_| pad::Pad::new().unwrap()).collect(); let four = wait(|| all().len() == 4, 20000); for (i, p) in l.iter().enumerate() { p.set(&PadState { buttons: [16, 32, 256, 512][i], ..Default::default() }); } let own = wait(|| { let mut v: Vec<u16> = all().iter().map(|g| g.wButtons.0).collect(); v.sort(); v == [0x40, 0x80, 0x100, 0x200] }, 3000); check("four at once, each with its own buttons", four.is_some() && own.is_some(), format!("{four:?} {own:?} {:?}", all().iter().map(|g| g.wButtons.0).collect::<Vec<_>>())); look();
    let p = &l[0]; let mut d: Vec<f64> = (0..40).map(|_| { p.set(&PadState { buttons: 0x20, ..Default::default() }); let t = wait(|| all().iter().any(|g| g.wButtons.0 == 0x200), 1000).unwrap_or(1000.0); p.set(&PadState::default()); wait(|| !all().iter().any(|g| g.wButtons.0 == 0x200), 1000); t }).collect(); d.sort_by(f64::total_cmp); check("without delay", d[20] < 10.0, format!("{:.2} ms, the slowest {:.2}", d[20], d[39]));
    p.set(&PadState { buttons: 0x03f0, ..Default::default() }); check("every button and both triggers", wait(|| all().iter().any(|g| g.wButtons.0 == 0x3c0 && g.bLeftTrigger == 255 && g.bRightTrigger == 255), 1000).is_some(), format!("{:x?}", show())); drop(l); check("all of them gone", wait(|| all().is_empty(), 8000).is_some(), String::new());
    println!("{bad} failed");
}
