//! The folders of this PC that a phone may look into. Only the window on the PC opens and closes them, and at first all of them are closed.
//! They are kept in a file of their own beside the settings, because versions before 3.3 throw away whatever they do not know in there.
//!
//! A phone never names a path. It names a folder and a thing in it by the numbers that it got for them (boards/made/files.rs), and what those lead to is looked at here every time: the real place,
//! with every link on the way followed, has to be inside the folder that is open. What is hidden, belongs to Windows or is a link itself is not even listed, and only films, music, pictures and
//! documents are. A list of what to play is none of those: it can lead anywhere.
use crate::app::app;
use crate::util::{hex, random, Lock};
use crate::{config, log, plat};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;

const FILE: &str = "folders.json";
/// So many can be added to those that every PC has.
const MOST: usize = 24;
/// The folders that everybody has. Their names are words of the language files.
pub const READY: [&str; 4] = ["videos", "music", "pictures", "downloads"];

const FILMS: &[&str] = &["mkv", "mp4", "avi", "m4v", "mov", "wmv", "webm", "mpg", "mpeg", "m2ts", "mts", "ts", "vob", "flv", "ogv", "divx", "3gp", "asf"];
const MUSIC: &[&str] = &["mp3", "flac", "m4a", "aac", "ogg", "oga", "opus", "wav", "wma", "ape", "aiff", "aif", "mka", "mid", "midi"];
const PICTURES: &[&str] = &["jpg", "jpeg", "png", "gif", "bmp", "webp", "tif", "tiff", "heic", "heif", "avif"];
/// Without those that are there to carry a program with them: docm, xlsm and their like.
const PAPERS: &[&str] = &["pdf", "txt", "rtf", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "pps", "ppsx", "odt", "ods", "odp", "epub"];

/// The drawing for a file of this name. None: it cannot be opened from a phone.
pub fn kind(name: &str) -> Option<&'static str> {
    let ext = name.rsplit_once('.').filter(|x| !x.0.is_empty())?.1.to_ascii_lowercase();
    let is = |l: &[&str]| l.contains(&ext.as_str());
    [(FILMS, "film"), (MUSIC, "note"), (PICTURES, "photo"), (PAPERS, "file")].iter().find(|x| is(x.0)).map(|x| x.1)
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Own {
    id: String,
    path: PathBuf,
    on: bool,
}
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    /// Which of READY are open.
    open: Vec<String>,
    own: Vec<Own>,
}
/// One of them, as it is needed elsewhere.
#[derive(Clone)]
pub struct Share {
    pub id: String,
    /// What it is called. For one of READY that is a word to be translated.
    pub name: String,
    pub path: PathBuf,
    pub on: bool,
}

/// None: it is there and cannot be read right now. Then nothing is open, and nothing is written over it either.
static KEPT: Mutex<Option<Kept>> = Mutex::new(None);
fn kept() -> Option<Kept> {
    let mut k = KEPT.get();
    if k.is_none() {
        *k = match std::fs::read(app().dir.join(FILE)) {
            Ok(b) => Some(serde_json::from_slice(&b).unwrap_or_default()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(Kept::default()),
            Err(_) => None,
        };
    }
    k.clone()
}
/// The name of a folder, or of the drive if it is a whole one.
fn called(p: &Path) -> String {
    p.file_name().map_or_else(|| p.to_string_lossy().trim_end_matches(['\\', '/']).to_string(), |n| n.to_string_lossy().into())
}
pub fn all() -> Vec<Share> {
    let Some(k) = kept() else { return Vec::new() };
    let ready = READY.iter().filter_map(|id| Some(Share { id: id.to_string(), name: id.to_string(), path: plat::own_folder(id)?, on: k.open.iter().any(|x| x == id) }));
    ready.chain(k.own.iter().map(|o| Share { id: o.id.clone(), name: called(&o.path), path: o.path.clone(), on: o.on })).collect()
}
/// This one, if it is open right now.
pub fn open(id: &str) -> Option<Share> {
    all().into_iter().find(|s| s.id == id && s.on)
}
/// For the window. Where the others are everybody knows.
pub fn window() -> Value {
    all().iter().map(|s| if READY.contains(&s.id.as_str()) { json!({"id": s.id, "on": s.on}) } else { json!({"id": s.id, "on": s.on, "name": s.name, "path": s.path.to_string_lossy()}) }).collect()
}

fn change(f: impl FnOnce(&mut Kept) -> bool) {
    let Some(mut k) = kept() else { return };
    if !f(&mut k) {
        return;
    }
    // What is closed is closed at once, even if that cannot be written down.
    *KEPT.get() = Some(k.clone());
    if config::write_as(&app().dir, FILE, &serde_json::to_vec_pretty(&k).unwrap_or_default()).is_err() {
        log::line("folders", "the shared folders could not be written down");
    }
    crate::boards::folders_changed();
    app().windows_changed();
}
pub fn turn(id: &str, on: bool) {
    change(|k| {
        if let Some(o) = k.own.iter_mut().find(|o| o.id == id) {
            return std::mem::replace(&mut o.on, on) != on;
        }
        let was = k.open.iter().any(|x| x == id);
        if was == on || !READY.contains(&id) {
            return false;
        }
        k.open.retain(|x| x != id);
        if on {
            k.open.push(id.into());
        }
        true
    });
}
/// Somebody at the PC has chosen it, so it is open.
pub fn add(path: PathBuf) {
    if !path.is_absolute() || !path.is_dir() {
        return;
    }
    if let Some(s) = all().into_iter().find(|s| s.path == path) {
        return turn(&s.id, true);
    }
    change(|k| {
        let room = k.own.len() < MOST;
        if room {
            k.own.push(Own { id: hex(&random::<5>()), path, on: true });
        }
        room
    });
}
pub fn remove(id: &str) {
    change(|k| {
        let n = k.own.len();
        k.own.retain(|o| o.id != id);
        k.own.len() < n
    });
}

// ---- what is in them ----

/// A thing in a folder, by the name that it has there.
#[derive(Clone, PartialEq)]
pub struct Item {
    pub name: OsString,
    pub folder: bool,
    pub size: u64,
}
/// The real place of what is at `way` below an open folder, or None if that is not in there. `way` is made of names that this PC has listed, but between then and now anything may have become a link.
pub fn real(s: &Share, way: &[OsString]) -> Option<PathBuf> {
    let plain = |n: &OsString| {
        let mut c = Path::new(n).components();
        matches!((c.next(), c.next()), (Some(Component::Normal(x)), None) if x == n.as_os_str())
    };
    if !way.iter().all(plain) {
        return None;
    }
    let root = std::fs::canonicalize(&s.path).ok()?;
    let mut p = root.clone();
    p.extend(way);
    std::fs::canonicalize(p).ok().filter(|p| p.starts_with(&root))
}
/// Whether it is there for everybody to see, and no link to somewhere else.
fn seen(e: &std::fs::DirEntry) -> Option<Item> {
    let name = e.file_name();
    // What one entry says about itself is about the link, not about what that leads to.
    let m = e.metadata().ok().filter(|m| !m.file_type().is_symlink() && !plat::is_hidden(&name, m))?;
    let folder = m.is_dir();
    (folder || m.is_file() && kind(name.to_str()?).is_some()).then(|| Item { folder, size: if folder { 0 } else { m.len() }, name })
}
/// Everything in it that a phone may know of, folders first. None if it is not there any more.
pub fn list(s: &Share, way: &[OsString]) -> Option<Vec<Item>> {
    let mut l: Vec<Item> = std::fs::read_dir(real(s, way)?).ok()?.flatten().filter_map(|e| seen(&e)).collect();
    l.sort_by_cached_key(|i| (!i.folder, order(&i.name.to_string_lossy())));
    Some(l)
}
/// How much is in it, up to `most`.
pub fn count(s: &Share, way: &[OsString], most: usize) -> Option<usize> {
    Some(std::fs::read_dir(real(s, way)?).ok()?.flatten().filter_map(|e| seen(&e)).take(most).count())
}
/// Opens it here, with the program that this PC has for it.
pub fn show(s: &Share, way: &[OsString]) -> bool {
    let Some(p) = real(s, way).filter(|p| p.is_file()) else { return false };
    // The name that it really has, whatever led to it.
    let fine = p.file_name().and_then(|n| n.to_str()).is_some_and(|n| kind(n).is_some());
    fine && plat::open_file(&p)
}

/// "Part 2" comes before "Part 10", and capital letters make no difference.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Piece {
    Number(u128, usize),
    Text(String),
}
fn order(name: &str) -> Vec<Piece> {
    let mut l: Vec<Piece> = Vec::new();
    for c in name.chars().flat_map(char::to_lowercase) {
        match (c.to_digit(10), l.last_mut()) {
            (Some(d), Some(Piece::Number(n, len))) if *len < 30 => (*n, *len) = (*n * 10 + d as u128, *len + 1),
            (Some(d), _) => l.push(Piece::Number(d as u128, 1)),
            (None, Some(Piece::Text(t))) => t.push(c),
            (None, _) => l.push(Piece::Text(c.into())),
        }
    }
    l
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds() {
        for n in ["a.mkv", "Song.MP3", "x.y.pdf", "a.exe.jpg"] {
            assert!(kind(n).is_some(), "{n}");
        }
        for n in ["a.exe", "a.bat", "a.lnk", "a.url", "a.js", "a.mkv.exe", "a.mkv.", "a.mkv ", "mkv", ".mkv", "a.m3u", "a.docm", "a.html", "a.svg", "a.iso", "", "a.mkv:x.exe", "a.scf"] {
            assert!(kind(n).is_none(), "{n}");
        }
    }
    #[test]
    fn sorted() {
        let mut l = vec!["Part 10", "part 2", "Alpha", "Part 1", "02", "1", "10"];
        l.sort_by_cached_key(|n| order(n));
        assert_eq!(l, ["1", "02", "10", "Alpha", "Part 1", "part 2", "Part 10"]);
    }
    #[test]
    #[cfg(unix)]
    fn no_way_out() {
        use std::os::unix::fs::symlink;
        let d = std::env::temp_dir().join(format!("cookimote-shares-{}", hex(&random::<4>())));
        std::fs::create_dir_all(d.join("open/deep")).unwrap();
        std::fs::create_dir_all(d.join("open2")).unwrap();
        std::fs::create_dir_all(d.join("shut")).unwrap();
        for f in ["open/a.mkv", "open/b.exe", "open/.c.mkv", "open/deep/d.mp3", "shut/secret.pdf", "open2/e.pdf"] {
            std::fs::write(d.join(f), "x").unwrap();
        }
        symlink(d.join("shut"), d.join("open/link")).unwrap();
        symlink(d.join("shut/secret.pdf"), d.join("open/secret.pdf")).unwrap();
        let s = Share { id: "a".into(), name: "open".into(), path: d.join("open"), on: true };
        let way = |l: &[&str]| l.iter().map(OsString::from).collect::<Vec<_>>();
        let names: Vec<String> = list(&s, &[]).unwrap().iter().map(|i| i.name.to_string_lossy().into()).collect();
        assert_eq!(names, ["deep", "a.mkv"]);
        assert!(real(&s, &way(&["deep", "d.mp3"])).is_some());
        for bad in [&["link"][..], &["link", "secret.pdf"], &["secret.pdf"], &[".."], &["..", "open2", "e.pdf"], &["deep/../../shut"], &["/etc"], &["."], &[""], &["deep/d.mp3"], &["gone.mkv"]] {
            assert!(real(&s, &way(bad)).is_none() && !show(&s, &way(bad)), "{bad:?}");
        }
        // The folder that was listed has become a link meanwhile.
        std::fs::remove_dir_all(d.join("open/deep")).unwrap();
        symlink(d.join("shut"), d.join("open/deep")).unwrap();
        assert!(list(&s, &way(&["deep"])).is_none() && real(&s, &way(&["deep", "secret.pdf"])).is_none());
        std::fs::remove_dir_all(d).unwrap();
    }
}
