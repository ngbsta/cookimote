//! The letters of a theme, for what Windows draws and no browser: the small sign. A theme brings them in a file of its own (web/themes/README.md). If it has none, or if they lack a letter that
//! is needed, those of the PC are taken.
use crate::util::Lock;
use std::sync::Mutex;
use windows::core::PCWSTR;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;

/// So many times as large they are drawn before they are brought down: what Windows does by itself leaves steps in letters that were not made for it.
const FINE: i32 = 4;

pub(super) struct Letters {
    name: String,
    /// At 100 % scale.
    size: i32,
    how: How,
}
#[derive(Clone, Copy, PartialEq)]
enum How {
    /// Those of the PC: Windows knows best how to draw them.
    Own,
    Smooth,
    /// Made of pixels: their size is always a multiple of this, and nothing smooths them.
    Pixels(i32),
}

/// Makes them known to this program, and to no other one.
fn load(name: &str, file: &[u8]) {
    static KNOWN: Mutex<Vec<String>> = Mutex::new(Vec::new());
    let mut known = KNOWN.get();
    if known.iter().all(|n| n != name) {
        let n = 0u32;
        unsafe { AddFontMemResourceEx(file.as_ptr() as *const _, file.len() as u32, None, &n) };
        known.push(name.into());
    }
}

impl Letters {
    /// For a text in a theme.
    pub fn of(theme: &str, said: &str) -> Letters {
        let theme = crate::themes::or_first(theme);
        let own = Letters { name: "Segoe UI Variable Text".into(), size: 15, how: How::Own };
        let Some(s) = theme.sign() else { return own };
        load(&s.name, &s.file);
        let l = Letters { name: s.name, size: s.size, how: if s.whole > 0 { How::Pixels(s.whole) } else { How::Smooth } };
        if l.know(said) { l } else { own }
    }
    fn know(&self, said: &str) -> bool {
        let t: Vec<u16> = said.encode_utf16().collect();
        let mut at = vec![0u16; t.len()];
        let mut name = [0u16; 64];
        self.with(96, 1, |dc| unsafe {
            GetTextFaceW(dc, Some(&mut name));
            GetGlyphIndicesW(dc, PCWSTR(t.as_ptr()), t.len() as i32, at.as_mut_ptr(), GGI_MARK_NONEXISTING_GLYPHS);
        });
        // Windows takes others if it does not have these.
        String::from_utf16_lossy(&name).trim_end_matches('\0') == self.name && !at.contains(&0xffff)
    }

    /// Something is asked of Windows with these letters, `n` times as large.
    fn with<T>(&self, k: i32, n: i32, ask: impl FnOnce(HDC) -> T) -> T {
        unsafe {
            let dc = CreateCompatibleDC(None);
            let r = self.on(dc, k, n, ask);
            let _ = DeleteDC(dc);
            r
        }
    }
    fn on<T>(&self, dc: HDC, k: i32, n: i32, ask: impl FnOnce(HDC) -> T) -> T {
        unsafe {
            let f = self.font(self.height(k) * n);
            let old = SelectObject(dc, f.into());
            let r = ask(dc);
            SelectObject(dc, old);
            let _ = DeleteObject(f.into());
            r
        }
    }
    fn height(&self, k: i32) -> i32 {
        let h = self.size * k / 96;
        match self.how {
            How::Pixels(n) => ((h + n / 2) / n).max(1) * n,
            _ => h,
        }
    }
    fn font(&self, height: i32) -> HFONT {
        let (weight, quality) = match self.how {
            How::Own => (FW_SEMIBOLD, CLEARTYPE_QUALITY),
            How::Smooth => (FW_NORMAL, ANTIALIASED_QUALITY),
            How::Pixels(_) => (FW_NORMAL, NONANTIALIASED_QUALITY),
        };
        let name: Vec<u16> = self.name.encode_utf16().chain([0]).collect();
        unsafe { CreateFontW(-height, 0, 0, 0, weight.0 as i32, 0, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, quality, DEFAULT_PITCH.0 as u32, PCWSTR(name.as_ptr())) }
    }
    fn fine(&self) -> i32 {
        if self.how == How::Smooth { FINE } else { 1 }
    }
    pub fn width(&self, s: &str, k: i32) -> i32 {
        let t: Vec<u16> = s.encode_utf16().collect();
        let mut z = SIZE::default();
        let _ = self.with(k, self.fine(), |dc| unsafe { GetTextExtentPoint32W(dc, &t, &mut z) });
        (z.cx + self.fine() - 1) / self.fine()
    }
    /// One line into a picture, halfway between the top and the bottom of `r`, and between its sides if it is to stand in the middle.
    pub fn write(&self, p: &mut Picture, r: RECT, s: &str, middle: bool, k: i32, c: COLORREF) {
        let line = |dc: HDC, mut r: RECT, c: COLORREF| unsafe {
            let mut t: Vec<u16> = s.encode_utf16().collect();
            SetBkMode(dc, TRANSPARENT);
            SetTextColor(dc, c);
            DrawTextW(dc, &mut t, &mut r, if middle { DT_CENTER } else { DT_LEFT } | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_NOCLIP);
        };
        if self.how != How::Smooth {
            return self.on(p.dc, k, 1, |dc| line(dc, r, c));
        }
        let (wide, high) = (r.right - r.left, r.bottom - r.top);
        self.with(k, FINE, |large| {
            Picture::draw(large, wide * FINE, high * FINE, |t| {
                line(large, RECT { left: 0, top: 0, right: wide * FINE, bottom: high * FINE }, COLORREF(0xff_ffff));
                let _ = unsafe { GdiFlush() };
                for y in 0..high {
                    for x in 0..wide {
                        let of = |i: i32| t.px[((y * FINE + i / FINE) * t.w + x * FINE + i % FINE) as usize] & 0xff;
                        let part = (0..FINE * FINE).map(of).sum::<u32>() as f32 / (255 * FINE * FINE) as f32;
                        p.mix(r.left + x, r.top + y, c, part);
                    }
                }
            })
        });
    }
}

/// Something to draw into, by Windows (`dc`) and point by point (`px`). It is black at first.
pub(super) struct Picture<'a> {
    pub dc: HDC,
    pub px: &'a mut [u32],
    pub w: i32,
}
impl Picture<'_> {
    pub fn draw(dc: HDC, w: i32, h: i32, draw: impl FnOnce(&mut Picture)) {
        unsafe {
            let info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
            let mut bits = std::ptr::null_mut();
            let Ok(b) = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0) else { return };
            let old = SelectObject(dc, b.into());
            draw(&mut Picture { dc, px: std::slice::from_raw_parts_mut(bits as *mut u32, (w * h) as usize), w });
            SelectObject(dc, old);
            let _ = DeleteObject(b.into());
        }
    }
    /// So much of a colour over what is there. The bytes of a picture stand the other way round.
    pub fn mix(&mut self, x: i32, y: i32, c: COLORREF, part: f32) {
        let Some(p) = self.px.get_mut((y * self.w + x) as usize) else { return };
        let one = |over: u32, under: u32| ((over & 0xff) as f32 * part + (under & 0xff) as f32 * (1.0 - part)).round() as u32;
        *p = one(c.0, *p >> 16) << 16 | one(c.0 >> 8, *p >> 8) << 8 | one(c.0 >> 16, *p);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The letters of every theme know what the sign says, as long as it is written in Latin ones. For anything else the PC has some.
    #[test]
    fn theirs_or_the_pcs() {
        let latin = |s: &str| s.chars().all(|c| (c as u32) < 0x250 || (0x2010..0x2030).contains(&(c as u32)));
        for t in crate::themes::all() {
            for l in crate::lang::codes() {
                for k in ["sign", "sign-cut", "sign-over"] {
                    let s = crate::lang::tray(l, k, &["Çalışma Odası…"]);
                    let own = Letters::of(&t.id, &s).how == How::Own;
                    assert_eq!(own, t.sign().is_none() || !latin(&s), "{} {l} {s}", t.id);
                }
            }
            assert!(Letters::of(&t.id, "デスクトップ").how == How::Own);
        }
    }
    #[test]
    fn pixels_stay_whole() {
        let l = Letters { name: String::new(), size: 20, how: How::Pixels(10) };
        assert_eq!([96, 120, 144, 168, 192, 240].map(|k| l.height(k)), [20, 30, 30, 40, 40, 50]);
    }
}
