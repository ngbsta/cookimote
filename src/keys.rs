//! Key names used on the wire and what Windows calls them. There are two kinds. `vk` is for whoever has keys of his own to touch, as on a phone: what the key means. `place` is for
//! whoever has a real keyboard: where the key is on it, whatever is written there.

pub fn vk(name: &str) -> Option<u16> {
    let b = name.as_bytes();
    if b.len() == 1 && (b[0].is_ascii_lowercase() || b[0].is_ascii_digit()) {
        return Some(b[0].to_ascii_uppercase() as u16);
    }
    if let Some(n) = name.strip_prefix('f').and_then(|n| n.parse::<u16>().ok()).filter(|n| (1..=12).contains(n)) {
        return Some(0x6f + n);
    }
    Some(match name {
        "esc" => 0x1b,
        "tab" => 0x09,
        "enter" => 0x0d,
        "back" => 0x08,
        "del" => 0x2e,
        "space" => 0x20,
        "ins" => 0x2d,
        "left" => 0x25,
        "up" => 0x26,
        "right" => 0x27,
        "down" => 0x28,
        "home" => 0x24,
        "end" => 0x23,
        "pgup" => 0x21,
        "pgdn" => 0x22,
        "prtsc" => 0x2c,
        "menu" => 0x5d,
        "win" => 0x5b,
        "ctrl" => 0x11,
        "alt" => 0x12,
        "shift" => 0x10,
        "plus" => 0x6b,
        "numlock" => 0x90,
        "minus" => 0x6d,
        "mute" => 0xad,
        "voldn" => 0xae,
        "volup" => 0xaf,
        "next" => 0xb0,
        "prev" => 0xb1,
        "play" => 0xb3,
        _ => return None,
    })
}

/// Set on the places that stand twice on a keyboard, for the second one: the right Alt, the arrows beside the number pad.
pub const SECOND: u16 = 0xe000;
/// The number that a keyboard gives for a place on it, out of the name that web standards have for that ("KeyA" is the one to the right of Caps Lock, in every country).
pub fn place(code: &str) -> Option<u16> {
    let one = |p: &str| code.strip_prefix(p).filter(|c| c.len() == 1).and_then(|c| c.bytes().next());
    if let Some(c) = one("Key") {
        // The letters as they stand on an English keyboard, row by row.
        const ROWS: [(&[u8], u16); 3] = [(b"QWERTYUIOP", 0x10), (b"ASDFGHJKL", 0x1e), (b"ZXCVBNM", 0x2c)];
        return ROWS.iter().find_map(|(r, first)| r.iter().position(|x| *x == c).map(|i| first + i as u16));
    }
    if let Some(c) = one("Digit").filter(u8::is_ascii_digit) {
        return Some(if c == b'0' { 0x0b } else { (c - b'1') as u16 + 2 });
    }
    if let Some(c) = one("Numpad").filter(u8::is_ascii_digit) {
        return Some([0x52, 0x4f, 0x50, 0x51, 0x4b, 0x4c, 0x4d, 0x47, 0x48, 0x49][(c - b'0') as usize]);
    }
    if let Some(n) = code.strip_prefix('F').and_then(|n| n.parse::<u16>().ok()) {
        return Some(match n {
            1..=10 => 0x3a + n,
            11 | 12 => 0x4c + n,
            13..=23 => 0x57 + n,
            24 => 0x76,
            _ => return None,
        });
    }
    Some(match code {
        "Escape" => 0x01,
        "Minus" => 0x0c,
        "Equal" => 0x0d,
        "Backspace" => 0x0e,
        "Tab" => 0x0f,
        "BracketLeft" => 0x1a,
        "BracketRight" => 0x1b,
        "Enter" => 0x1c,
        "ControlLeft" => 0x1d,
        "Semicolon" => 0x27,
        "Quote" => 0x28,
        "Backquote" => 0x29,
        "ShiftLeft" => 0x2a,
        "Backslash" => 0x2b,
        "Comma" => 0x33,
        "Period" => 0x34,
        "Slash" => 0x35,
        "ShiftRight" => 0x36,
        "NumpadMultiply" => 0x37,
        "AltLeft" => 0x38,
        "Space" => 0x39,
        "Pause" => 0x45,
        "ScrollLock" => 0x46,
        "NumpadSubtract" => 0x4a,
        "NumpadAdd" => 0x4e,
        "NumpadDecimal" => 0x53,
        "IntlBackslash" => 0x56,
        "NumpadEqual" => 0x59,
        "KanaMode" => 0x70,
        "IntlRo" => 0x73,
        "Convert" => 0x79,
        "NonConvert" => 0x7b,
        "IntlYen" => 0x7d,
        "NumpadComma" => 0x7e,
        "NumpadEnter" => SECOND | 0x1c,
        "ControlRight" => SECOND | 0x1d,
        "NumpadDivide" => SECOND | 0x35,
        "PrintScreen" => SECOND | 0x37,
        "AltRight" => SECOND | 0x38,
        "Home" => SECOND | 0x47,
        "ArrowUp" => SECOND | 0x48,
        "PageUp" => SECOND | 0x49,
        "ArrowLeft" => SECOND | 0x4b,
        "ArrowRight" => SECOND | 0x4d,
        "End" => SECOND | 0x4f,
        "ArrowDown" => SECOND | 0x50,
        "PageDown" => SECOND | 0x51,
        "Insert" => SECOND | 0x52,
        "Delete" => SECOND | 0x53,
        "MetaLeft" => SECOND | 0x5b,
        "MetaRight" => SECOND | 0x5c,
        "ContextMenu" => SECOND | 0x5d,
        _ => return None,
    })
}

/// A key that is pressed: where it is, and what it means if the keyboard at the other end is another one.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Key {
    pub place: u16,
    pub means: Option<u16>,
}
/// Nobody has this key. It is pressed before Alt or the Windows key comes up without anybody having let go of it: alone, those two open a menu.
pub const NOTHING: u16 = 0xe8;
/// Alt or the Windows key, on either side.
pub fn opens_menu(place: u16) -> bool {
    matches!(place & 0xff, 0x38 | 0x5b | 0x5c)
}

/// Modifier letters: c(trl) a(lt) s(hift) w(in).
pub fn mods(s: &str) -> Vec<u16> {
    s.chars().filter_map(|c| match c {
        'c' => Some(0x11),
        'a' => Some(0x12),
        's' => Some(0x10),
        'w' => Some(0x5b),
        _ => None,
    }).collect()
}

/// Keys that need the "extended" flag to be told apart from the number pad.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn extended(vk: u16) -> bool {
    matches!(vk, 0x21..=0x28 | 0x2c..=0x2e | 0x5b..=0x5d | 0x90 | 0xad..=0xb3)
}

/// Modifiers down, key down and up, modifiers up, as one batch so nothing can slip in between.
pub fn tap(m: &str, name: &str) -> Vec<(u16, bool)> {
    let Some(k) = vk(name) else { return Vec::new() };
    let ms: Vec<u16> = mods(m).into_iter().filter(|x| *x != k).collect();
    let mut v: Vec<(u16, bool)> = ms.iter().map(|x| (*x, true)).collect();
    v.extend([(k, true), (k, false)]);
    v.extend(ms.iter().rev().map(|x| (*x, false)));
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_and_order() {
        assert_eq!((vk("a"), vk("7"), vk("f1"), vk("f12"), vk("f13"), vk("nope")), (Some(0x41), Some(0x37), Some(0x70), Some(0x7b), None, None));
        assert_eq!(tap("cs", "esc"), [(0x11, true), (0x10, true), (0x1b, true), (0x1b, false), (0x10, false), (0x11, false)]);
        assert_eq!(tap("", "win"), [(0x5b, true), (0x5b, false)]);
        assert!(tap("c", "unheard-of").is_empty());
    }
    /// Against the table of the standard for browsers on Windows (UI Events KeyboardEvent code Values).
    #[test]
    fn places() {
        let want = [("KeyA", 0x1e), ("KeyQ", 0x10), ("KeyP", 0x19), ("KeyL", 0x26), ("KeyM", 0x32), ("Digit1", 0x02), ("Digit9", 0x0a), ("Digit0", 0x0b), ("F1", 0x3b), ("F10", 0x44), ("F11", 0x57), ("F12", 0x58), ("F13", 0x64), ("F23", 0x6e), ("F24", 0x76), ("Numpad0", 0x52), ("Numpad5", 0x4c), ("Numpad9", 0x49), ("AltRight", 0xe038), ("ArrowLeft", 0xe04b), ("NumpadEnter", 0xe01c), ("IntlBackslash", 0x56)];
        for (code, n) in want {
            assert_eq!(place(code), Some(n), "{code}");
        }
        for code in ["", "Key", "Keya", "KeyAB", "Digit", "DigitX", "F0", "F25", "Numpad10", "AudioVolumeUp", "CapsLock", "NumLock"] {
            assert_eq!(place(code), None, "{code}");
        }
        assert!(opens_menu(0x38) && opens_menu(0xe05b) && !opens_menu(0x1d));
    }
}
