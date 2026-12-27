//! What PowerPoint says about the slide that it shows. Nothing is changed in it, and it is only asked while a phone shows the remote for it.
use super::ole::{call, get, number, text};
use crate::geom::Slide;
use crate::util::Lock;
use std::sync::{mpsc, Mutex};
use std::time::Duration;
use windows::core::Interface;
use windows::Win32::System::Com::*;
use windows::Win32::System::Ole::GetActiveObject;
use windows::Win32::System::Variant::VARIANT;

unsafe fn part(d: &IDispatch, name: &str) -> Option<IDispatch> {
    unsafe { get(d, name) }.and_then(|v| IDispatch::try_from(&v).ok())
}
unsafe fn item(d: &IDispatch, n: i32) -> Option<IDispatch> {
    unsafe { call(d, "Item", DISPATCH_METHOD | DISPATCH_PROPERTYGET, Some(VARIANT::from(n))) }.and_then(|v| IDispatch::try_from(&v).ok())
}
/// What is written in a frame on a slide, in one line for each paragraph.
unsafe fn words(shape: &IDispatch) -> Option<String> {
    unsafe {
        let t = text(&part(&part(shape, "TextFrame")?, "TextRange")?, "Text");
        Some(t.replace(['\r', '\u{b}'], "\n").trim().to_string())
    }
}
fn look() -> Option<Slide> {
    unsafe {
        let id = CLSIDFromProgID(windows::core::w!("PowerPoint.Application")).ok()?;
        let mut there = None;
        // One that runs already. It is never started for this.
        GetActiveObject(&id, None, &mut there).ok()?;
        let p: IDispatch = there?.cast().ok()?;
        let show = item(&part(&p, "SlideShowWindows")?, 1)?;
        let of = number(&part(&part(&show, "Presentation")?, "Slides")?, "Count") as u32;
        let slide = part(&part(&show, "View")?, "Slide")?;
        let shapes = part(&slide, "Shapes");
        let title = shapes.filter(|s| number(s, "HasTitle") != 0).and_then(|s| words(&part(&s, "Title")?)).unwrap_or_default();
        // The second frame of the page for notes is the one with the notes.
        let note = part(&slide, "NotesPage").and_then(|n| item(&part(&part(&n, "Shapes")?, "Placeholders")?, 2)).and_then(|s| words(&s)).unwrap_or_default();
        let short = |s: String, n| crate::util::clip(&s, n).to_string();
        Some(Slide { n: number(&slide, "SlideIndex") as u32, of, title: short(title.replace('\n', " "), 120), note: short(note, 3000) })
    }
}

type Answer = mpsc::Sender<Option<Slide>>;
/// It keeps one waiting while it shows a question, so it is asked on a thread of its own, and what it said last counts meanwhile.
static ASKS: Mutex<Option<mpsc::Sender<Answer>>> = Mutex::new(None);
static LATE: Mutex<(Option<mpsc::Receiver<Option<Slide>>>, Option<Slide>)> = Mutex::new((None, None));
pub fn slide() -> Option<Slide> {
    let ask = ASKS
        .get()
        .get_or_insert_with(|| {
            let (tx, rx) = mpsc::channel::<Answer>();
            let _ = std::thread::Builder::new().name("slides".into()).stack_size(512 << 10).spawn(move || {
                let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
                for to in rx {
                    let _ = to.send(look());
                }
            });
            tx
        })
        .clone();
    let mut l = LATE.get();
    let rx = l.0.take().unwrap_or_else(|| {
        let (tx, rx) = mpsc::channel();
        let _ = ask.send(tx);
        rx
    });
    match rx.recv_timeout(Duration::from_millis(250)) {
        Ok(s) => l.1 = s,
        Err(mpsc::RecvTimeoutError::Timeout) => l.0 = Some(rx),
        Err(_) => l.1 = None,
    }
    l.1.clone()
}
