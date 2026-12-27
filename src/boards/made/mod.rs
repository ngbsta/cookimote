//! What stands on a remote that only this PC can know: which programs it has, what is running, what its monitors can do.
//! Such a remote is a file in remotes/ like every other one, with a row "made" in it that says whose rows come in its place. None of them is asked anything while nobody looks at it.
mod monitor;
mod programs;
mod tasks;
pub use programs::{find as program, icon, short as programs, FROM};

use super::Words;
use crate::session::Session;
use serde_json::{json, Value};

/// What a phone gets of it.
#[derive(Default)]
pub struct Made {
    pub rows: Vec<Value>,
    /// What can be chosen above the rows, a monitor for example, and what is chosen.
    pub all: Vec<String>,
    pub to: String,
}

#[cfg(test)]
pub fn known(which: &str) -> bool {
    matches!(which, "programs" | "tasks" | "monitor")
}
pub(super) fn made(which: &str, chosen: &str, w: &Words) -> Made {
    match which {
        "programs" => programs::made(w),
        "tasks" => tasks::made(w),
        "monitor" => monitor::made(chosen, w),
        _ => Made::default(),
    }
}
/// A button there was pressed. `arg` says for what: the number of a window, for example. It is never taken for more than one of those that the phone was told.
pub(super) fn press(which: &str, s: &Session, button: &str, arg: &str) {
    match which {
        "programs" => programs::press(s, button, arg),
        "tasks" => tasks::press(s, button, arg),
        "monitor" => monitor::press(&s.board.chosen("monitor"), button, arg),
        _ => {}
    }
    super::seen::soon();
}

fn key(id: &str, text: String) -> Value {
    json!({"id": id, "text": text})
}
fn text(text: String) -> Value {
    json!({"row": "text", "text": text})
}
