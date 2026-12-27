//! Which PC controls which. A PC is controlled by one other PC at a time, and while that is so it controls none itself. It always decides that about itself, here and nowhere else:
//! whoever wants to come asks, and hears why not. Phones are not concerned.
use crate::app::app;
use crate::util::Lock;
use serde_json::{json, Value};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// So long a place is kept for a PC that may come in and is still on its way.
const WAY: Duration = Duration::from_secs(25);

#[derive(Default)]
struct State {
    by: Option<By>,
    of: Vec<Of>,
}
/// The PC that controls this one, or is about to.
struct By {
    device: String,
    /// None as long as it is on its way, and until when it has to be here.
    session: Option<u64>,
    until: Instant,
}
/// A PC that this one controls, or is calling.
struct Of {
    device: String,
    live: bool,
    ms: u64,
}
#[derive(Default)]
pub struct Desk(Mutex<State>);

/// Why it cannot come, as it stands in the answer to its letter.
#[derive(Debug, PartialEq)]
pub enum No {
    /// Another PC controls this one: which.
    Busy(String),
    /// This one controls another PC itself.
    Managing,
    /// Both called each other at the same moment, and the other call goes on.
    Same,
}
impl No {
    pub fn says(&self) -> Value {
        match self {
            No::Busy(who) => json!({"no": "busy", "who": name(who)}),
            No::Managing => json!({"no": "managing"}),
            No::Same => json!({"no": "same"}),
        }
    }
}
/// What has to end so that it can come.
#[derive(Debug, Default, PartialEq)]
pub struct Ends {
    /// The session of the PC that was here before.
    pub session: Option<u64>,
    /// Our own windows.
    pub windows: Vec<String>,
}

fn name(device: &str) -> String {
    app().device(device).map(|d| d.name).unwrap_or_default()
}

impl State {
    fn by(&mut self) -> Option<&By> {
        if self.by.as_ref().is_some_and(|b| b.session.is_none() && b.until <= Instant::now()) {
            self.by = None;
        }
        self.by.as_ref()
    }
    /// A PC wants to come. `take`: somebody there has said that it shall, whoever is here. `first`: if both call each other, this one's call counts.
    fn enter(&mut self, device: &str, take: bool, first: bool) -> Result<Ends, No> {
        let mut ends = Ends::default();
        let calling = self.of.iter().any(|o| o.device == device && !o.live);
        if calling && first && !take {
            return Err(No::Same);
        }
        let others = self.of.iter().filter(|o| o.live || o.device != device).count();
        if others > 0 && !take {
            return Err(No::Managing);
        }
        if let Some(b) = self.by().filter(|b| b.device != device) {
            if !take {
                return Err(No::Busy(b.device.clone()));
            }
            ends.session = b.session;
        }
        ends.windows = self.of.drain(..).map(|o| o.device).collect();
        self.by = Some(By { device: device.into(), session: None, until: Instant::now() + WAY });
        Ok(ends)
    }
    /// Somebody here wants to go to that PC.
    fn call(&mut self, device: &str) -> Result<(), No> {
        if let Some(b) = self.by() {
            return Err(No::Busy(b.device.clone()));
        }
        if !self.of.iter().any(|o| o.device == device) {
            self.of.push(Of { device: device.into(), live: false, ms: 0 });
        }
        Ok(())
    }
}

impl Desk {
    pub fn enter(&self, device: &str, take: bool, first: bool) -> Result<Ends, No> {
        self.0.get().enter(device, take, first)
    }
    /// It is here now. False if its place was given to somebody else on its way.
    pub fn begun(&self, device: &str, session: u64) -> bool {
        let mut s = self.0.get();
        match &mut s.by {
            Some(b) if b.device == device => {
                b.session = Some(session);
                true
            }
            _ => false,
        }
    }
    pub fn left(&self, session: u64) {
        let mut s = self.0.get();
        if s.by.as_ref().is_some_and(|b| b.session == Some(session)) {
            s.by = None;
        }
    }
    pub fn call(&self, device: &str) -> Result<(), No> {
        self.0.get().call(device)
    }
    /// What a window of ours says about its connection. True if there is one now where there was none, or the other way round.
    pub fn stands(&self, device: &str, live: bool, ms: u64) -> bool {
        let mut s = self.0.get();
        let Some(o) = s.of.iter_mut().find(|o| o.device == device) else { return false };
        o.ms = ms;
        std::mem::replace(&mut o.live, live) != live
    }
    /// The window is gone, or nobody calls there any more. True if there was a connection.
    pub fn done(&self, device: &str) -> bool {
        let mut s = self.0.get();
        let live = s.of.iter().any(|o| o.device == device && o.live);
        s.of.retain(|o| o.device != device);
        live
    }
    /// The PC that is in control right now.
    pub fn by(&self) -> Option<String> {
        self.0.get().by.as_ref().filter(|b| b.session.is_some()).map(|b| b.device.clone())
    }
    /// For the list in the window: "calls", "on" and the delay, "by".
    pub fn says(&self, device: &str) -> Value {
        let s = self.0.get();
        if s.by.as_ref().is_some_and(|b| b.device == device && b.session.is_some()) {
            return json!({"on": "by"});
        }
        match s.of.iter().find(|o| o.device == device) {
            Some(o) if o.live => json!({"on": "of", "ms": o.ms}),
            Some(_) => json!({"on": "calls"}),
            None => Value::Null,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_at_a_time() {
        let mut s = State::default();
        assert_eq!(s.enter("a", false, false), Ok(Ends::default()));
        // It is on its way: nobody else gets in, but it may come again.
        assert_eq!(s.enter("b", false, false), Err(No::Busy("a".into())));
        assert_eq!(s.enter("a", false, false), Ok(Ends::default()));
        s.by.as_mut().unwrap().session = Some(7);
        assert_eq!(s.enter("b", true, false), Ok(Ends { session: Some(7), windows: vec![] }));
        assert_eq!(s.enter("a", false, false), Err(No::Busy("b".into())));
        // It never came.
        s.by.as_mut().unwrap().until = Instant::now();
        assert_eq!(s.enter("a", false, false), Ok(Ends::default()));
    }
    #[test]
    fn who_controls_is_not_controlled() {
        let mut s = State::default();
        assert_eq!(s.call("a"), Ok(()));
        s.of[0].live = true;
        for who in ["a", "b"] {
            assert_eq!(s.enter(who, false, true), Err(No::Managing), "{who}");
        }
        assert_eq!(s.enter("b", true, false), Ok(Ends { session: None, windows: vec!["a".into()] }));
        assert!(s.of.is_empty());
        assert_eq!(s.call("a"), Err(No::Busy("b".into())));
    }
    #[test]
    fn both_at_the_same_moment() {
        // On one of the two PCs `first` is true, on the other it is not: exactly one call goes on.
        let mut one = State::default();
        let mut two = State::default();
        one.call("two").unwrap();
        two.call("one").unwrap();
        assert_eq!(one.enter("two", false, true), Err(No::Same));
        assert_eq!(two.enter("one", false, false), Ok(Ends { session: None, windows: vec!["one".into()] }));
    }
}
