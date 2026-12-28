//! Photos and files from a phone, and files from another PC. They land in Downloads\Cookimote, under a name that never replaces another file.
use crate::app::app;
use crate::asks::{Answer, Ask};
use crate::plat;
use crate::session::Session;
use crate::util::Lock;
use serde_json::{json, Value};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Turns whatever the phone calls the file into something Windows accepts.
pub fn safe_name(n: &str) -> String {
    let n: String = n.rsplit(['/', '\\']).next().unwrap_or("").chars().map(|c| if c.is_control() || "<>:\"|?*".contains(c) { '_' } else { c }).collect();
    let n = n.trim().trim_end_matches(['.', ' ']).trim_start_matches('.');
    let (stem, ext) = match n.rsplit_once('.') {
        Some((s, e)) if !s.is_empty() && !e.is_empty() && e.chars().count() <= 10 => (s, format!(".{e}")),
        _ => (n, String::new()),
    };
    let stem: String = stem.chars().take(120).collect();
    let up = stem.split('.').next().unwrap_or("").trim_end().to_ascii_uppercase();
    let device = matches!(up.as_str(), "CON" | "PRN" | "AUX" | "NUL") || (up.len() == 4 && (up.starts_with("COM") || up.starts_with("LPT")) && up.as_bytes()[3].is_ascii_digit());
    match stem.trim_end() {
        "" => format!("cookie{ext}"),
        s if device => format!("_{s}{ext}"),
        s => format!("{s}{ext}"),
    }
}

fn free_name(dir: &Path, name: &str) -> PathBuf {
    let (stem, ext) = match name.rsplit_once('.') {
        Some((s, e)) => (s.to_string(), format!(".{e}")),
        None => (name.to_string(), String::new()),
    };
    (1..10_000).map(|i| dir.join(if i == 1 { name.to_string() } else { format!("{stem} ({i}){ext}") })).find(|p| !p.exists()).unwrap_or_else(|| dir.join(name))
}

/// A file that is not complete. Nothing half-finished is left behind.
struct Partial(PathBuf);
impl Partial {
    fn new(dir: &Path) -> io::Result<Partial> {
        fs::create_dir_all(dir)?;
        Ok(Partial(dir.join(format!(".{}.part", crate::util::hex(&crate::util::random::<6>())))))
    }
    /// Everything is there: it gets its name.
    fn done(self, dir: &Path, name: &str) -> io::Result<PathBuf> {
        // Two phones may send files with the same name at the same time.
        static NAME: Mutex<()> = Mutex::new(());
        let _turn = NAME.get();
        let p = free_name(dir, name);
        fs::rename(&self.0, &p)?;
        Ok(p)
    }
}
impl Drop for Partial {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}
/// What was left when the program ended in the middle of something.
pub fn tidy() {
    let half = |n: &str| n.strip_prefix('.').and_then(|n| n.strip_suffix(".part")).is_some_and(|n| n.len() == 12 && n.bytes().all(|b| b.is_ascii_hexdigit()));
    for f in fs::read_dir(plat::inbox()).into_iter().flatten().flatten() {
        if f.file_name().to_str().is_some_and(half) {
            let _ = fs::remove_file(f.path());
        }
    }
}
fn no_room(dir: &Path, size: u64) -> bool {
    let full = plat::free_space(dir).is_some_and(|f| f < size.saturating_add(200 << 20));
    if full {
        app().event("file-full", &[]);
    }
    full
}

pub fn receive(from: &Arc<Session>, a: Ask) -> Answer {
    if !a.q("k").is_empty() {
        return piece(&from.device, a, &|| from.removed());
    }
    let Some(size) = a.size else { return Answer::no(411, "") };
    let dir = plat::inbox();
    if no_room(&dir, size) {
        return Answer::no(507, "");
    }
    let name = safe_name(a.q("n"));
    let mut coming = Coming::begin(&from.device);
    match store(a.body, size, &dir, &name, &|| from.removed()) {
        Ok(p) => {
            let shown = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or(name);
            app().event("file", &[&shown, &from.name()]);
            coming.name = Some(shown.clone());
            remember(&shown, &from.name());
            Answer::json(200, json!({"name": shown}))
        }
        Err(e) => {
            // The phone went away or gave up: nothing half-finished is left behind.
            if !matches!(e.kind(), io::ErrorKind::UnexpectedEof | io::ErrorKind::ConnectionReset | io::ErrorKind::ConnectionAborted) {
                app().event("file-failed", &[&name, &e.to_string()]);
            }
            Answer::no(if e.kind() == io::ErrorKind::StorageFull { 507 } else { 500 }, &e.to_string())
        }
    }
}

// ---- what has come, for the list in the window ----

/// Only as long as the program runs. Nothing of it is written down.
struct Came {
    id: String,
    name: String,
    from: String,
    at: u64,
}
static CAME: Mutex<Vec<Came>> = Mutex::new(Vec::new());
const REMEMBERED: usize = 60;

fn remember(name: &str, from: &str) {
    let mut l = CAME.get();
    l.insert(0, Came { id: crate::util::random_text::<8>(), name: name.into(), from: from.into(), at: crate::util::unix_ms() });
    l.truncate(REMEMBERED);
    drop(l);
    app().windows_changed();
}
pub fn list() -> Vec<Value> {
    CAME.get().iter().map(|c| json!({"id": c.id, "name": c.name, "from": c.from, "at": c.at})).collect()
}
/// Shows one of them in its folder. It is never opened itself.
pub fn show(id: &str) {
    let name = CAME.get().iter().find(|c| c.id == id).map(|c| c.name.clone());
    if let Some(n) = name {
        plat::show_files(&plat::inbox(), &[&n]);
    }
}

// ---- one notification for all that come together ----

/// Files that one device sends one after the other.
struct Pile {
    device: String,
    from: String,
    /// How many are on their way right now.
    going: usize,
    names: Vec<String>,
    last: Instant,
}
static PILES: Mutex<Vec<Pile>> = Mutex::new(Vec::new());
/// A device sends the next one at once. If none has begun after this long, that was all.
const CALM: Duration = Duration::from_millis(1200);

/// One file on its way. `name` is what it is called in its folder, once it is there.
struct Coming {
    device: String,
    name: Option<String>,
}
impl Coming {
    fn begin(device: &str) -> Coming {
        let device = device.to_string();
        let mut l = PILES.get();
        match l.iter_mut().find(|p| p.device == device) {
            Some(p) => p.going += 1,
            None => {
                let from = app().device(&device).map_or_else(|| "Phone".into(), |d| d.name);
                l.push(Pile { device: device.clone(), from, going: 1, names: Vec::new(), last: Instant::now() });
                let d = device.clone();
                let _ = std::thread::Builder::new().name("pile".into()).stack_size(256 << 10).spawn(move || tell(&d));
            }
        }
        Coming { device, name: None }
    }
}
impl Drop for Coming {
    fn drop(&mut self) {
        if let Some(p) = PILES.get().iter_mut().find(|p| p.device == self.device) {
            p.going -= 1;
            p.last = Instant::now();
            p.names.extend(self.name.take());
        }
    }
}
/// Waits until no more come, and says once what has come.
fn tell(device: &str) {
    let pile = loop {
        std::thread::sleep(CALM / 6);
        let mut l = PILES.get();
        let Some(i) = l.iter().position(|p| p.device == device) else { return };
        if l[i].going == 0 && l[i].last.elapsed() >= CALM {
            break l.swap_remove(i);
        }
    };
    let say = |id: &str, what: &str| crate::lang::tray(app().lang(), id, &[what, &pile.from]);
    match &pile.names[..] {
        [] => {}
        [one] => plat::came(say("file", one), &pile.names),
        l => plat::came(say("files", &l.len().to_string()), l),
    }
}

/// `end` says that nobody wants it any more.
fn store(s: &mut dyn Read, size: u64, dir: &Path, name: &str, end: &dyn Fn() -> bool) -> io::Result<PathBuf> {
    let tmp = Partial::new(dir)?;
    let mut f = File::create(&tmp.0)?;
    let (_, e) = pour(s, &mut f, size, end);
    e?;
    drop(f);
    tmp.done(dir, name)
}
/// Writes down what comes, and says how much that was, also if it breaks off.
fn pour(s: &mut dyn Read, f: &mut File, size: u64, end: &dyn Fn() -> bool) -> (u64, io::Result<()>) {
    let mut left = size;
    let mut b = vec![0u8; 256 << 10];
    let mut one = |left: u64| -> io::Result<usize> {
        let want = (b.len() as u64).min(left) as usize;
        let n = s.read(&mut b[..want])?;
        if n == 0 || end() {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        f.write_all(&b[..n])?;
        Ok(n)
    };
    while left > 0 {
        match one(left) {
            Ok(n) => left -= n as u64,
            Err(e) => return (size - left, Err(e)),
        }
    }
    (size, Ok(()))
}

// ---- files from another PC, which go on where they were when the connection broke ----

/// One of them, as far as it has come.
struct Part {
    device: String,
    /// What the other PC calls it: it is new with everything that is sent.
    key: String,
    size: u64,
    at: u64,
    file: Partial,
    last: Instant,
    /// As long as it is on its way what came before it is not all there is to tell, see `Pile`.
    coming: Option<Coming>,
}
#[derive(Default)]
struct Parts {
    open: Vec<Part>,
    /// Whoever has not heard that something has arrived asks once more.
    done: Vec<(String, String, String)>,
    /// Nobody wants these any more, but somebody may just be writing one of them.
    dropped: Vec<(String, String)>,
    guard: bool,
}
impl Parts {
    /// It waits for its other half.
    fn keep(&mut self, p: Part) {
        if !self.dropped.iter().any(|d| d.0 == p.device && d.1 == p.key) {
            self.open.push(p);
        }
    }
}
static PARTS: Mutex<Parts> = Mutex::new(Parts { open: Vec::new(), done: Vec::new(), dropped: Vec::new(), guard: false });
/// So long half a file waits for its other half, and so many of them.
const PATIENCE: Duration = Duration::from_secs(900);
const HALVES: usize = 8;

/// A piece of a file, or only the question how much of it is here. `k` is what it is called on its way, `all` how large it is, `from` where the piece belongs. Answered by `at`, how much is here
/// now, or by `name` once that is everything. With `drop` nobody wants the rest any more.
pub fn piece(device: &str, a: Ask, end: &dyn Fn() -> bool) -> Answer {
    let (key, num) = (a.q("k").to_string(), |k: &str| a.q(k).parse::<u64>().ok());
    let is = |p: &Part| p.device == device && p.key == key;
    if a.q("drop") == "1" {
        let mut l = PARTS.get();
        l.open.retain(|p| !is(p));
        l.dropped.push((device.into(), key.clone()));
        if l.dropped.len() > 200 {
            l.dropped.drain(..100);
        }
        return Answer::json(200, json!({}));
    }
    if let Some(d) = PARTS.get().done.iter().find(|d| d.0 == device && d.1 == key) {
        return Answer::json(200, json!({"name": d.2}));
    }
    // Whoever writes takes it out, so nobody else can meanwhile.
    let old = {
        let mut l = PARTS.get();
        let i = l.open.iter().position(is);
        if !a.post {
            return Answer::json(200, json!({"at": i.map_or(0, |i| l.open[i].at)}));
        }
        i.map(|i| l.open.swap_remove(i))
    };
    let (Some(all), Some(from), Some(size)) = (num("all"), num("from"), a.size) else { return Answer::no(400, "") };
    let mut p = match old {
        Some(p) => p,
        None => match begin(device, &key, all) {
            Ok(p) => p,
            Err(no) => return no,
        },
    };
    if p.at != from || p.size != all || size > all - from.min(all) {
        let at = p.at;
        PARTS.get().keep(p);
        return Answer::json(409, json!({"why": "at", "at": at}));
    }
    if p.coming.is_none() {
        p.coming = Some(Coming::begin(device));
    }
    let e = OpenOptions::new().create(true).append(true).open(&p.file.0).and_then(|mut f| {
        let (n, e) = pour(a.body, &mut f, size, end);
        p.at += n;
        e
    });
    p.last = Instant::now();
    if let Err(e) = e {
        let full = e.kind() == io::ErrorKind::StorageFull;
        // It may have been taken off the list in between. Then nothing of it stays.
        if !full && !end() {
            PARTS.get().keep(p);
            guard();
        }
        return Answer::no(if full { 507 } else { 500 }, &e.to_string());
    }
    if p.at < p.size {
        let at = p.at;
        PARTS.get().keep(p);
        guard();
        return Answer::json(200, json!({"at": at}));
    }
    arrived(p, &safe_name(a.q("n")))
}
fn begin(device: &str, key: &str, size: u64) -> Result<Part, Answer> {
    let dir = plat::inbox();
    if no_room(&dir, size) {
        return Err(Answer::no(507, ""));
    }
    let file = Partial::new(&dir).map_err(|e| Answer::no(500, &e.to_string()))?;
    let mut l = PARTS.get();
    if l.open.len() >= HALVES {
        if let Some(i) = (0..l.open.len()).min_by_key(|i| l.open[*i].last) {
            l.open.swap_remove(i);
        }
    }
    Ok(Part { device: device.into(), key: key.into(), size, at: 0, file, last: Instant::now(), coming: None })
}
fn arrived(p: Part, name: &str) -> Answer {
    let d = app().device(&p.device);
    // Browsers do the same with what they bring. Then Windows and Office look at it with more care before somebody opens it.
    if d.as_ref().is_some_and(|d| d.pc.is_some()) {
        plat::from_afar(&p.file.0);
    }
    let from = d.map(|d| d.name).unwrap_or_default();
    let path = match p.file.done(&plat::inbox(), name) {
        Ok(path) => path,
        Err(e) => {
            app().event("file-failed", &[name, &e.to_string()]);
            return Answer::no(500, &e.to_string());
        }
    };
    let shown = path.file_name().map_or_else(|| name.into(), |n| n.to_string_lossy().into_owned());
    {
        let mut l = PARTS.get();
        l.done.push((p.device, p.key, shown.clone()));
        if l.done.len() > 4000 {
            l.done.drain(..2000);
        }
    }
    app().event("file", &[&shown, &from]);
    if let Some(mut c) = p.coming {
        c.name = Some(shown.clone());
    }
    remember(&shown, &from);
    Answer::json(200, json!({"name": shown}))
}
/// Throws away what nobody goes on with. Only there as long as there is something.
fn guard() {
    if std::mem::replace(&mut PARTS.get().guard, true) {
        return;
    }
    let _ = std::thread::Builder::new().name("parts".into()).stack_size(256 << 10).spawn(|| loop {
        std::thread::sleep(Duration::from_secs(5));
        let mut l = PARTS.get();
        l.open.retain(|p| p.last.elapsed() < PATIENCE && app().device(&p.device).is_some());
        l.open.iter_mut().filter(|p| p.last.elapsed() > Duration::from_secs(10)).for_each(|p| p.coming = None);
        if l.open.is_empty() {
            l.guard = false;
            return;
        }
    });
}
/// The program ends.
#[cfg(windows)]
pub fn give_up() {
    PARTS.get().open.clear();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names() {
        for (a, b) in [
            ("IMG_0042.JPG", "IMG_0042.JPG"), ("../../Windows/evil.exe", "evil.exe"), ("a\\b\\c.txt", "c.txt"), ("a:b?.pdf", "a_b_.pdf"),
            ("", "cookie"), ("...", "cookie"), (".hidden", "hidden"), ("CON.txt", "_CON.txt"), ("com1", "_com1"), ("last dot.", "last dot"), ("Übung é.docx", "Übung é.docx"), ("com", "com"),
        ] {
            assert_eq!(safe_name(a), b, "{a}");
        }
        assert!(safe_name(&"é".repeat(400)).chars().count() == 120);
    }
    #[test]
    fn never_replaces() {
        let d = std::env::temp_dir().join(format!("cookimote-f-{}", crate::util::hex(&crate::util::random::<4>())));
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("a.txt"), "1").unwrap();
        fs::write(d.join("a (2).txt"), "2").unwrap();
        assert_eq!(free_name(&d, "a.txt"), d.join("a (3).txt"));
        assert_eq!(free_name(&d, "b"), d.join("b"));
        let _ = fs::remove_dir_all(&d);
    }
}
