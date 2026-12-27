//! JRiver Media Center: steered by the small program that comes with it, with the numbers from wiki.jriver.com/index.php/Media_Center_Core_Commands.
//! It says nowhere outside of its own server how far it is, so the phone gets the title and the buttons, and Windows' mixer tells whether it plays.
use super::*;
use crate::media::{Pick, Tracks};
use std::os::windows::process::CommandExt;
use windows::Win32::System::Threading::CREATE_NO_WINDOW;

/// The number of the version is part of the name.
const EXES: &[&str] = &[
    "media center 24", "media center 25", "media center 26", "media center 27", "media center 28", "media center 29", "media center 30", "media center 31", "media center 32", "media center 33", "media center 34",
    "media center 35", "media center 36", "media center 37", "media center 38",
];
pub static CARDS: &[Card] = &[Card { name: "JRiver Media Center", exes: EXES, meet: Some(|| Box::new(JRiver { on: true })), window: |w| w.class == "MJFrame", by_ear: true, ..CARD }];

struct JRiver {
    on: bool,
}
/// "MC31.exe /MCC 10000" lies in the folder of Windows.
fn tell(w: &Win, what: &str) -> bool {
    let Some(n) = w.exe.rsplit(' ').next().filter(|n| n.bytes().all(|b| b.is_ascii_digit())) else { return false };
    let root = std::env::var("SystemRoot").unwrap_or_default();
    let exe = std::path::Path::new(&root).join("System32").join(format!("MC{n}.exe"));
    std::process::Command::new(exe).args(["/MCC", what]).creation_flags(CREATE_NO_WINDOW.0).spawn().is_ok()
}
impl Talk for JRiver {
    fn look(&mut self, w: &Win) -> Look {
        let name = before_name(&w.title);
        if name.is_empty() || name.to_lowercase().contains("media center") {
            return Look::Nothing;
        }
        Look::On(Show { title: name.into(), playing: self.on, rate: 1.0, can_next: true, can_prev: true, subs: Tracks::Step { off: false }, langs: Tracks::Step { off: false }, full: true, ..Default::default() })
    }
    fn act(&mut self, w: &Win, c: &Cmd) -> bool {
        tell(w, match c {
            Cmd::Toggle => {
                self.on = !self.on;
                "10000"
            }
            Cmd::Next => "10003",
            Cmd::Prev => "10004",
            Cmd::Subs(Pick::Next | Pick::Switch) => "10052,-1",
            Cmd::Lang(Pick::Next) => "10053,-1",
            Cmd::Full => "10012",
            _ => return false,
        })
    }
    fn heard(&mut self, on: bool) {
        self.on = on;
    }
}
