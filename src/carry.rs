//! How files get to another PC: with whatever connection there is between the two. Where a window of ours shows its screen, the page in it takes them along; where that PC has such a window with ours, it
//! fetches them itself. If there is neither, a page that nobody sees makes a connection for nothing but that. It does not count as controlling the other PC, takes nobody's place there and ends with the last file.
//! See "Files between two PCs" in docs/protocol.md.
use crate::app::app;
use crate::link::Out;
use crate::local::ws::Outbox;
use crate::plat;
use crate::send;
use crate::util::Lock;
use serde_json::json;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// So long, in minutes, until it is tried again: that PC may be switched on at any time, but most of the time nobody does that. In the same house it is noticed earlier, see `again`.
const LATER: [u64; 5] = [1, 2, 5, 10, 15];
const STUCK: Duration = Duration::from_secs(60);

/// A page of ours that nobody sees, or the wait for the next one.
struct Way {
    device: String,
    tries: usize,
    /// When it is time for the next one, or when this one was opened.
    next: Instant,
    open: bool,
    /// The way to the page, once it is there, whether it has a connection, and whether anything has arrived by it.
    page: Option<Arc<Outbox>>,
    live: bool,
    moved: bool,
}
static WAYS: Mutex<Vec<Way>> = Mutex::new(Vec::new());

/// Whether there is a connection to it right now, whatever that is for.
pub fn is_near(device: &str) -> bool {
    app().phones().iter().any(|s| s.device == device) || has_window(device) || WAYS.get().iter().any(|w| w.device == device && w.live)
}
/// Whether a window of ours shows its screen.
fn has_window(device: &str) -> bool {
    app().desk.says(device)["on"] == "of"
}

/// Something waits for this device, or no longer, or it is connected in another way now.
pub fn look(device: &str) {
    if app().device(device).is_none_or(|d| d.pc.is_none()) {
        return;
    }
    let l = send::for_pc(device);
    let word = json!({"t": "sends", "l": l});
    app().far_say(device, &word);
    let page = WAYS.get().iter().find(|w| w.device == device).and_then(|w| w.page.clone());
    if let Some(p) = page {
        return p.json(&word);
    }
    // Whoever has a window with this PC fetches it. And our own window takes it along, as soon as it is connected.
    if l.is_empty() || has_window(device) || app().phones().iter().any(|s| s.device == device) {
        return;
    }
    // This PC cannot come to that one. So it waits until that one comes, and somebody here should know.
    if !app().device(device).and_then(|d| d.pc).is_some_and(|m| m.is_open()) {
        return;
    }
    let due = {
        let mut ways = WAYS.get();
        if !ways.iter().any(|w| w.device == device) {
            ways.push(Way { device: device.into(), tries: 0, next: Instant::now(), open: false, page: None, live: false, moved: false });
        }
        let Some(w) = ways.iter_mut().find(|w| w.device == device) else { return };
        let due = !w.open && w.next <= Instant::now();
        if due {
            (w.open, w.next) = (true, Instant::now());
        }
        due
    };
    if due {
        plat::open_unseen(device);
    }
}
/// Every now and then, as long as something waits.
pub fn again() {
    // A page that has not even begun after such a time never will.
    let stuck: Vec<String> = WAYS.get().iter().filter(|w| w.open && w.page.is_none() && w.next.elapsed() > STUCK).map(|w| w.device.clone()).collect();
    for d in stuck {
        plat::close_unseen(&d);
        ends(&d);
    }
    for d in send::wanted() {
        // In the same house it costs nobody anything to ask whether it is there.
        if waits(&d) && app().device(&d).and_then(|d| d.pc).is_some_and(|m| crate::remote::line::is_home(&m.hub, &m.slot)) {
            is_there(&d);
        } else {
            look(&d);
        }
    }
}
fn waits(device: &str) -> bool {
    WAYS.get().iter().any(|w| w.device == device && !w.open && w.next > Instant::now())
}
/// It has given a sign of life.
pub fn is_there(device: &str) {
    if let Some(w) = WAYS.get().iter_mut().find(|w| w.device == device && !w.open) {
        w.next = Instant::now();
    }
    look(device);
}

/// The page is there and asks what there is to do.
pub fn begins(device: &str, page: &Arc<Outbox>) {
    if let Some(w) = WAYS.get().iter_mut().find(|w| w.device == device) {
        w.page = Some(page.clone());
    }
    look(device);
}
pub fn stands(device: &str, live: bool) {
    if let Some(w) = WAYS.get().iter_mut().find(|w| w.device == device) {
        w.live = live;
    }
    app().windows_changed();
}
/// Something has arrived there.
pub fn moved(device: &str) {
    if let Some(w) = WAYS.get().iter_mut().find(|w| w.device == device) {
        w.moved = true;
    }
}
/// The page is gone: it has nothing more to do, or it did not get there.
pub fn ends(device: &str) {
    let waits = !send::for_pc(device).is_empty();
    let first = {
        let mut ways = WAYS.get();
        let Some(i) = ways.iter().position(|w| w.device == device && w.open) else { return };
        if !waits {
            ways.remove(i);
            false
        } else {
            let w = &mut ways[i];
            // It has just worked, so it will again. Otherwise it takes longer from time to time.
            w.tries = if w.moved { 0 } else { w.tries + 1 };
            w.next = Instant::now() + if w.moved { Duration::ZERO } else { Duration::from_secs(60 * LATER[(w.tries - 1).min(LATER.len() - 1)]) };
            (w.open, w.live, w.page, w.moved) = (false, false, None, false);
            w.tries == 1
        }
    };
    // Whoever has just sent something hears that it takes longer. After that the list says so.
    if first && !is_near(device) {
        send::later(device);
    }
    look(device);
    app().windows_changed();
}
