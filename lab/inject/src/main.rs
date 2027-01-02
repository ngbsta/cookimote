use std::{thread::sleep, time::Duration};
use windows::{Gaming::Input::*, UI::Input::Preview::Injection::*, Win32::UI::Input::XboxController::*};
fn look(n: &str) {
    let mut l = Vec::new();
    for i in 0..4 { let mut s = XINPUT_STATE::default(); let r = unsafe { XInputGetState(i, &mut s) }; if r == 0 { l.push(format!("{i}: packet {} buttons {:x} lx {} ly {} rt {}", s.dwPacketNumber, s.Gamepad.wButtons.0, s.Gamepad.sThumbLX, s.Gamepad.sThumbLY, s.Gamepad.bRightTrigger)); } }
    let w = Gamepad::Gamepads().and_then(|g| g.Size());
    let r = Gamepad::Gamepads().and_then(|g| g.GetAt(0)).and_then(|g| g.GetCurrentReading()).map(|r| (r.Buttons.0, r.LeftThumbstickX));
    println!("{n}: XInput {l:?}; Windows.Gaming.Input {w:?} {r:?}");
}
fn main() {
    let a: Vec<String> = std::env::args().collect(); let sta = a.get(2).is_some_and(|x| x.contains('t'));
    unsafe { let _ = windows::Win32::System::Com::CoInitializeEx(None, if sta { windows::Win32::System::Com::COINIT_APARTMENTTHREADED } else { windows::Win32::System::Com::COINIT_MULTITHREADED }); } let what = a.get(1).map(String::as_str).unwrap_or("");
    if ["look", "late"].contains(&what) { let _ = Gamepad::Gamepads(); }
    let put = |i: &InputInjector, b: GamepadButtons, x: f64, t: f64| -> windows::core::Result<()> { let g = InjectedInputGamepadInfo::new()?; g.SetButtons(b)?; g.SetLeftThumbstickX(x)?; g.SetRightTrigger(t)?; i.InjectGamepadInput(&g) };
    match what {
        "look" => { sleep(Duration::from_millis(800)); look("look"); }
        "hold" => { use std::io::Write; let n: i32 = a[2].parse().unwrap(); let mut f = std::fs::File::create(std::env::temp_dir().join(format!("inject-{n}.txt"))).unwrap(); let mut log = |s: String| { let _ = writeln!(f, "{s}"); let _ = f.flush(); };
            let i = InputInjector::TryCreate(); log(format!("{n} created {:?}", i.as_ref().map(|_| ()))); let i = i.unwrap(); log(format!("{n} init {:?}", i.InitializeGamepadInjection())); for k in 0..160 { if let Err(e) = put(&i, GamepadButtons(1 << n), 0.1 * n as f64, 0.0) { log(format!("{n} FAIL {k} {e:?}")); break; } if k == 0 { log(format!("{n} put")); } sleep(Duration::from_millis(50)); } log(format!("{n} done")); }
        "try" => { let v = a[2].as_str(); let ms = |n| sleep(Duration::from_millis(n));
            let i = InputInjector::TryCreate().unwrap(); if v.contains('s') { ms(400); } let _ = i.InitializeGamepadInjection(); if v.contains('p') { ms(600); }
            if v.contains('k') { let g = InjectedInputGamepadInfo::new().unwrap(); for k in 0..150 { let _ = g.SetButtons(GamepadButtons(k % 2 * 4)); let _ = i.InjectGamepadInput(&g); ms(10); } } else { for k in 0..150 { let _ = put(&i, GamepadButtons(k % 2 * 4), 0.0, 0.0); ms(10); } }
            let mut s = XINPUT_STATE::default(); println!("fine {}", unsafe { XInputGetState(0, &mut s) }); }
        _ => {}
    }
}
