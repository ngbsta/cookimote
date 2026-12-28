//! Monitors and the desktop they form, with the windows on it.

#[derive(Clone, Debug, PartialEq)]
pub struct Monitor {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub name: String,
    pub main: bool,
}

impl Monitor {
    /// Desktop pixel for a place given as 0..1 across this monitor.
    pub fn at(&self, x: f64, y: f64) -> (i32, i32) {
        let f = |v: f64, n: i32| ((v.clamp(0.0, 1.0) * n as f64) as i32).clamp(0, n - 1);
        (self.x + f(x, self.w), self.y + f(y, self.h))
    }
}

/// The pointer on a monitor, in ten-thousandths of its size. `shape` names a picture that is sent to the phone before it is needed for the first time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cursor {
    pub x: i32,
    pub y: i32,
    pub shape: u64,
}

/// What there is to say about the pointer on one monitor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pointer {
    At(Cursor),
    /// A program hides it on purpose, as during a film.
    Hidden,
    /// It is on another monitor, or nobody knows.
    Elsewhere,
}

pub struct CursorImage {
    pub w: usize,
    pub h: usize,
    /// The spot that points.
    pub x: usize,
    pub y: usize,
    pub rgba: Vec<u8>,
}

/// An open window on the PC.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Window {
    pub id: u64,
    pub app: String,
    pub title: String,
    pub small: bool,
    /// Its program runs as administrator: Windows keeps everybody else's clicks and keys away from it.
    pub admin: bool,
    pub front: bool,
}

/// A window and its program, for whoever wants to know where buttons can go. The one used last comes first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Open {
    pub id: u64,
    /// The name of its file, in small letters and without ".exe", or the identity of a program from the Store.
    pub exe: String,
    pub class: String,
    pub title: String,
    /// What the program calls itself.
    pub name: String,
    pub front: bool,
    /// It takes the whole screen, without a frame.
    pub full: bool,
}

/// A program that is running, with its windows.
#[derive(Clone, Debug, Default)]
pub struct Task {
    /// Its file, or the identity of a program from the Store. The phone never says it, only the number of a window.
    pub id: String,
    pub name: String,
    /// What it takes of the processor, of a hundred, and of the memory, in bytes, with everything it has started.
    pub cpu: u8,
    pub memory: u64,
    /// It does not answer any more.
    pub stuck: bool,
    /// It belongs to the person at the PC and not to Windows, and it is not this program.
    pub own: bool,
    pub windows: Vec<Window>,
}
#[derive(Clone, Debug, Default)]
pub struct Load {
    pub cpu: u8,
    pub memory: u8,
    pub tasks: Vec<Task>,
}

/// What can be done with the monitors of this PC.
#[derive(Clone, Debug, Default)]
pub struct Screens {
    /// How much light those give where that can be changed, of a hundred.
    pub light: Vec<u8>,
    /// There is more than one, so somebody can choose which of them show something.
    pub several: bool,
    /// Which of them do: "only", "same", "more" or "second". Nothing if it is none of these.
    pub way: &'static str,
    /// Switching them off does not send the whole PC to sleep.
    pub dark: bool,
}

/// The slide that is being shown.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Slide {
    pub n: u32,
    pub of: u32,
    pub title: String,
    pub note: String,
}

/// A gamepad as it is right now. A bit for each button, in the order of gamepad::BUTTONS. The sticks go from -1 to 1, right and down.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct PadState {
    pub buttons: u16,
    pub lx: f64,
    pub ly: f64,
    pub rx: f64,
    pub ry: f64,
}

/// Where something that a phone does ends up.
#[derive(Clone, Copy, Debug)]
#[cfg_attr(not(windows), allow(dead_code))]
pub enum Aim {
    /// Under the pointer.
    Pointer,
    /// At this place of the desktop.
    At(i32, i32),
    /// In the window that takes the keys.
    Keys,
}

/// What a capture source found out while waiting.
pub enum News {
    None,
    /// These parts of the monitor changed.
    Rects(Vec<crate::jpeg::Rect>),
    /// Something may have changed; compare to find out.
    Look,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stays_inside() {
        let m = Monitor { x: 1920, y: -100, w: 1280, h: 720, name: String::new(), main: false };
        assert_eq!((m.at(0.0, 0.0), m.at(1.0, 1.0), m.at(-3.0, 9.0), m.at(0.5, 0.5)), ((1920, -100), (3199, 619), (1920, 619), (2560, 260)));
    }
}
