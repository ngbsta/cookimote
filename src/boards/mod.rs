//! Remotes: buttons for one purpose, giving a talk for example. Each is a file of its own in remotes/ that says how it looks and what every button does in which program, see docs/remotes.md.
//! The phone gets a description of it, in its own language, draws that, and says which button was pressed. What the button does is only known here.
//! In the code a remote is a board, because `remote` is already the way from afar.
mod made;
mod own;
mod press;
mod seen;
pub use made::{folders_changed, folders_shown, icon};
pub use own::speak as speak_own;
pub use press::press;
#[cfg(test)]
use press::does;
pub use seen::Mine;

use crate::geom::Open;
use crate::session::Session;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

/// Every file in remotes/: its name without ".json", and what is in it.
static FILES: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/boards.rs"));

fn yes(v: &bool) -> bool {
    !v
}
fn none(v: &u8) -> bool {
    *v == 0
}

/// One remote, as its file says it.
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Board {
    /// The name of its file.
    #[serde(skip)]
    pub id: String,
    /// What people call it. This and every other text is a word of the language files (their part "boards"), or stands there as it is if they do not know it.
    pub name: String,
    pub icon: String,
    /// The part of the menu that it stands in: "remotes", "pc" or "send", and where in it.
    pub group: String,
    pub place: u8,
    /// What stands above the buttons if they belong to no program. Left out, it is the name of the program in front.
    #[serde(default)]
    pub head: String,
    /// While its program is at it the phone counts the time.
    #[serde(default)]
    pub clock: bool,
    #[serde(default)]
    pub programs: Vec<Program>,
    /// What the buttons do in whatever is in front.
    #[serde(default)]
    pub does: HashMap<String, Does>,
    pub shows: Vec<Row>,
    /// Somebody has made it on a phone, see own.rs.
    #[serde(skip)]
    pub own: bool,
}
/// A program that a remote fits, and what its buttons do there. A button that is missing here is not shown for this program.
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Program {
    pub name: String,
    /// The names of its file, in small letters and without ".exe". A program from the Store has the first part of its identity instead.
    #[serde(default)]
    pub exe: Vec<String>,
    /// What runs in a browser is known by a part of the window's title, in small letters. So is one of several programs that share a file.
    /// (Then the window that shows the slides may be called anything, as long as it belongs to that file.)
    #[serde(default)]
    pub title: Vec<String>,
    /// Where that is opened.
    #[serde(default)]
    pub page: String,
    /// How one sees that it is at it, that the slides are being shown for example: the class of a window, or "full" for one that takes the whole screen.
    #[serde(default)]
    pub at_it: String,
    /// Where those who make it have written down its keys.
    #[allow(dead_code)]
    pub source: String,
    /// Another program of the same remote that takes the same keys. What stands in `does` as well counts for more.
    #[serde(default)]
    pub like: String,
    #[serde(default)]
    pub does: HashMap<String, Does>,
}
/// One step, or several one after the other. See press.rs for how a step is written.
#[derive(Clone, Deserialize)]
#[serde(untagged)]
pub enum Does {
    One(String),
    More(Vec<String>),
}
/// What stands below the last row.
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Row {
    /// "keys": buttons side by side. "ring": four directions and what is in the middle. "field": something to type in. "title" and "text": words. "gap": room.
    /// "note": what the program itself says about where it is, the slide and what to say about it. "part": something that the phone has itself. "made": what only this PC knows, see made/.
    pub row: String,
    /// Only while the program is at it ("on"), or only while it is not ("off").
    #[serde(default, skip_serializing)]
    pub when: String,
    /// How many buttons stand side by side.
    #[serde(default, skip_serializing_if = "none")]
    pub wide: u8,
    /// It takes the room that is left.
    #[serde(default, skip_serializing_if = "yes")]
    pub fill: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub buttons: Vec<Button>,
}
#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Button {
    pub id: String,
    /// Left out, it is the word that is called like the button.
    #[serde(default)]
    pub text: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub icon: String,
    /// "strong", "main" or "bad". Most have none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub look: String,
    /// It is as wide as so many.
    #[serde(default, skip_serializing_if = "none")]
    pub span: u8,
    /// It is high, for a finger that does not look.
    #[serde(default, skip_serializing_if = "yes")]
    pub large: bool,
    /// As long as it is on, a finger on the remote moves the pointer.
    #[serde(default, skip_serializing_if = "yes")]
    pub points: bool,
    /// Held down it goes on.
    #[serde(default, skip_serializing_if = "yes")]
    pub hold: bool,
    /// What it asks before it does something: a second tap means yes.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub sure: String,
    /// It opens something on the phone: another remote, or "outs", the list of sound outputs.
    #[serde(default, skip_deserializing, skip_serializing_if = "String::is_empty")]
    pub opens: String,
}

/// All that came with the program, in the order of the menu.
pub fn all() -> &'static [Board] {
    static ALL: OnceLock<Vec<Board>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut l: Vec<Board> = FILES.iter().map(|(id, text)| read(id, text)).collect();
        l.sort_by_key(|b| b.place);
        l
    })
}
fn read(id: &str, text: &str) -> Board {
    let mut b: Board = serde_json::from_str(text).unwrap_or_else(|e| panic!("remotes/{id}.json: {e}"));
    b.id = id.into();
    let all = b.programs.clone();
    for p in b.programs.iter_mut().filter(|p| !p.like.is_empty()) {
        let other = all.iter().find(|o| o.name == p.like).unwrap_or_else(|| panic!("remotes/{id}.json: {} is like {}, which is not there", p.name, p.like));
        let own = std::mem::replace(&mut p.does, other.does.clone());
        p.does.extend(own);
    }
    b
}
/// One of ours, or one that somebody has made.
pub enum Found {
    Ours(&'static Board),
    Own(Arc<Board>),
}
impl std::ops::Deref for Found {
    type Target = Board;
    fn deref(&self) -> &Board {
        match self {
            Found::Ours(b) => b,
            Found::Own(b) => b,
        }
    }
}
pub fn find(id: &str) -> Option<Found> {
    all().iter().find(|b| b.id == id).map(Found::Ours).or_else(|| own::all().into_iter().find(|b| b.id == id).map(Found::Own))
}

/// The words of one language.
struct Words(crate::lang::Part);
impl Words {
    fn of(lang: &str) -> Words {
        Words(crate::lang::part("boards", lang))
    }
    /// The same with something in the places %1, %2 …
    fn fill(&self, k: &str, with: &[&str]) -> String {
        // In one go: what is put in may look like such a place itself ("%2" is two of a hundred in Turkish).
        let (all, mut out) = (self.say(k), String::new());
        let mut rest = all.as_str();
        while let Some(i) = rest.find('%') {
            let n = rest[i + 1..].chars().next().and_then(|c| c.to_digit(10)).and_then(|n| with.get((n as usize).wrapping_sub(1)));
            out += &rest[..i];
            out += n.copied().unwrap_or("%");
            rest = &rest[i + 1 + n.is_some() as usize..];
        }
        out + rest
    }
    /// So many bytes.
    fn size(&self, bytes: u64) -> String {
        let mb = bytes as f64 / 1048576.0;
        if mb < 1000.0 { self.fill("mb", &[&format!("{mb:.0}")]) } else { self.fill("gb", &[&format!("{:.1}", mb / 1024.0).replace('.', &self.say("point"))]) }
    }
    fn say(&self, k: &str) -> String {
        self.0.get(k).and_then(Value::as_str).unwrap_or(k).into()
    }
}
/// What stands in the menu.
pub fn list(lang: &str) -> Value {
    let w = Words::of(lang);
    // Those that somebody has made come last, under the name that they were given.
    let own = own::all();
    all().iter().chain(own.iter().map(|b| &**b)).map(|b| json!({"id": b.id, "text": if b.own { b.name.clone() } else { w.say(&b.name) }, "icon": b.icon, "group": b.group})).collect()
}

/// The remote for browsers knows them all.
fn is_browser(w: &Open) -> bool {
    find("browser").is_some_and(|b| b.programs.iter().any(|p| p.is(w)))
}
impl Program {
    /// Whether this window belongs to it.
    pub fn is(&self, w: &Open) -> bool {
        let named = |n: &String| w.exe == *n || (n.contains('.') && w.exe.starts_with(n.as_str()));
        if self.title.is_empty() {
            return self.exe.iter().any(named);
        }
        let title = w.title.to_lowercase();
        let there = if self.exe.is_empty() { is_browser(w) } else { self.exe.iter().any(named) };
        there && self.title.iter().any(|t| title.contains(t.as_str()))
    }
    fn is_at_it(&self, windows: &[Open]) -> bool {
        self.shows_in(windows).is_some()
    }
    /// The window in which it is at it.
    fn shows_in<'a>(&self, windows: &'a [Open]) -> Option<&'a Open> {
        let at_it = |w: &Open| if self.at_it == "full" { w.full } else { w.class.eq_ignore_ascii_case(&self.at_it) };
        let mine = |w: &Open| self.is(w) || (!self.exe.is_empty() && !self.title.is_empty() && self.exe.contains(&w.exe));
        windows.iter().filter(|_| !self.at_it.is_empty()).find(|w| mine(w) && at_it(w))
    }
}

/// Where the buttons of a board go right now.
pub enum Goes<'a> {
    /// To this program, in this window.
    To(&'a Program, &'a Open),
    /// To whatever is in front.
    Front(Option<&'a Open>),
    /// None of its programs is open.
    Nowhere,
}
impl Board {
    /// Its programs that are open, the one used last first, each with the window used last.
    pub fn open<'a>(&'a self, windows: &'a [Open]) -> Vec<(&'a Program, &'a Open)> {
        let mut l: Vec<(&Program, &Open)> = Vec::new();
        for w in windows {
            // What is known by its title is more to the point than the browser that it runs in.
            let Some(p) = self.programs.iter().filter(|p| p.is(w)).max_by_key(|p| !p.title.is_empty()) else { continue };
            if !l.iter().any(|x| x.0.name == p.name) {
                // The slides themselves stand in a window of their own, and that is where the keys belong.
                l.push((p, p.shows_in(windows).unwrap_or(w)));
            }
        }
        l
    }
    /// `chosen`: the name of the program that somebody wants.
    pub fn goes<'a>(&'a self, windows: &'a [Open], chosen: &str) -> Goes<'a> {
        let open = self.open(windows);
        if let Some((p, w)) = open.iter().find(|x| x.0.name == chosen) {
            return Goes::To(p, w);
        }
        let front = windows.iter().find(|w| w.front);
        // What works everywhere stays with what is in front, also while one of its programs is open behind that.
        match open.first() {
            Some((p, w)) if self.does.is_empty() || w.front => Goes::To(p, w),
            None if self.does.is_empty() => Goes::Nowhere,
            _ => Goes::Front(front),
        }
    }
    fn does_in<'a>(&'a self, g: &'a Goes) -> &'a HashMap<String, Does> {
        match g {
            Goes::To(p, _) => &p.does,
            _ => &self.does,
        }
    }
    /// Whose rows stand on it that only this PC knows.
    fn made(&self) -> Option<&str> {
        self.shows.iter().find(|r| r.row == "made").map(|r| r.text.as_str())
    }
    /// Its description for a phone.
    fn describe(&self, s: &Session, windows: &[Open], chosen: &str, lang: &str) -> Value {
        if let Some(which) = self.made() {
            let w = Words::of(lang);
            let m = made::made(s, which, chosen, &w);
            let head = m.head.unwrap_or_else(|| if m.to.is_empty() { w.say(&self.head) } else { String::new() });
            return json!({"t": "board", "id": self.id, "to": m.to, "head": head, "back": m.back, "all": m.all, "on": false, "rows": m.rows});
        }
        self.with_programs(windows, chosen, lang)
    }
    fn with_programs(&self, windows: &[Open], chosen: &str, lang: &str) -> Value {
        let w = Words::of(lang);
        let goes = self.goes(windows, chosen);
        // PowerPoint itself knows best: with the view for the speaker, or in a window, its slides look different from outside.
        let at_it = matches!(goes, Goes::To(p, _) if p.is_at_it(windows) || (p.name == "PowerPoint" && crate::plat::slide().is_some()));
        let open: Vec<&str> = self.open(windows).iter().map(|x| x.0.name.as_str()).collect();
        let to = match goes {
            Goes::To(p, _) => p.name.clone(),
            Goes::Front(Some(o)) if self.head.is_empty() => o.name.clone(),
            _ => String::new(),
        };
        let head = if to.is_empty() { w.say(if self.head.is_empty() { &self.name } else { &self.head }) } else { String::new() };
        let does = self.does_in(&goes);
        let now = self.shows.iter().filter(|r| r.when.is_empty() || (r.when == "on") == at_it);
        if matches!(goes, Goes::Nowhere) && !self.programs.is_empty() {
            return json!({"t": "board", "id": self.id, "to": "", "head": w.say(&self.name), "all": [], "on": false, "own": self.own, "rows": own::starters(self, &w)});
        }
        let rows: Vec<Value> = now.filter_map(|r| if r.row == "note" { Some(note(&to, &w)) } else { r.with(does, &w).map(|r| json!(r)) }).collect();
        json!({"t": "board", "id": self.id, "to": to, "head": head, "all": open, "on": at_it, "clock": self.clock && at_it, "own": self.own, "rows": rows})
    }
}
/// The slide, and what its author wanted to say about it. Only PowerPoint tells.
fn note(program: &str, w: &Words) -> Value {
    let s = (program == "PowerPoint").then(crate::plat::slide).flatten().unwrap_or_default();
    let place = if s.of > 0 { w.fill("slideN", &[&s.n.to_string(), &s.of.to_string()]) } else { String::new() };
    let title: Vec<String> = [place, s.title].into_iter().filter(|x| !x.is_empty()).collect();
    json!({"row": "note", "title": title.join(", "), "text": s.note})
}
impl Row {
    /// As it is for a program that can do these things, in these words. None if nothing of it is left.
    fn with(&self, does: &HashMap<String, Does>, w: &Words) -> Option<Row> {
        let mut r = self.clone();
        if !r.text.is_empty() && r.row != "part" {
            r.text = w.say(&r.text);
        }
        r.buttons.retain(|b| does.contains_key(&b.id));
        if r.buttons.is_empty() && !self.buttons.is_empty() {
            return None;
        }
        for b in &mut r.buttons {
            b.text = w.say(if b.text.is_empty() { &b.id } else { &b.text });
            b.opens = press::opens(&does[&b.id]).into();
            if !b.sure.is_empty() {
                b.sure = w.say(&b.sure);
            }
        }
        Some(r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window(exe: &str, title: &str, front: bool) -> Open {
        Open { id: exe.len() as u64, exe: exe.into(), name: exe.to_uppercase(), title: title.into(), front, ..Default::default() }
    }
    fn words(b: &Board) -> Vec<&str> {
        let mut l = vec![b.name.as_str(), b.head.as_str()];
        for r in b.shows.iter().filter(|r| !matches!(r.row.as_str(), "part" | "made")) {
            l.push(&r.text);
            r.buttons.iter().for_each(|b| l.extend([if b.text.is_empty() { &b.id } else { &b.text }, b.sure.as_str()]));
        }
        l.retain(|w| !w.is_empty());
        l
    }
    /// What is written on a key is the same everywhere.
    fn is_a_key(w: &str) -> bool {
        ["Home", "End", "PgUp", "PgDn", "Del", "Ins", "PrtSc", "Num", "Enter", "Esc"].contains(&w) || w.strip_prefix('F').is_some_and(|n| n.parse::<u8>().is_ok()) || !w.chars().any(char::is_alphabetic)
    }

    #[test]
    fn every_remote_makes_sense() {
        let icons = include_str!("../../web/icons.svg");
        let there = |i: &str| i.is_empty() || icons.contains(&format!("id=\"i-{i}\""));
        for b in all() {
            assert!(b.made().is_none_or(made::known), "{}", b.id);
            assert!(there(&b.icon) && ["remotes", "pc", "send"].contains(&b.group.as_str()), "{}", b.id);
            assert_eq!(all().iter().filter(|o| o.place == b.place).count(), 1, "{}", b.id);
            let shown: Vec<&Button> = b.shows.iter().flat_map(|r| &r.buttons).collect();
            for x in &shown {
                assert!(there(&x.icon) && ["", "strong", "main", "bad"].contains(&x.look.as_str()), "{} {}", b.id, x.id);
                assert!(b.does.contains_key(&x.id) || b.programs.iter().any(|p| p.does.contains_key(&x.id)), "{} {}: does nothing anywhere", b.id, x.id);
            }
            let done = b.programs.iter().flat_map(|p| &p.does).chain(&b.does);
            for (id, d) in done {
                assert!(does(d).is_some_and(|l| !l.is_empty()), "{} {id}: nobody understands that", b.id);
                assert!(shown.iter().any(|x| x.id == *id), "{} {id}: has no button", b.id);
            }
            for p in &b.programs {
                assert!(p.source.starts_with("https://") && p.exe.iter().chain(&p.title).all(|n| *n == n.to_lowercase()), "{} {}", b.id, p.name);
                assert!(!p.exe.is_empty() || !p.title.is_empty(), "{} {}: a program or a page", b.id, p.name);
            }
        }
    }
    #[test]
    fn every_language_has_the_words() {
        for l in ["cs", "de", "en", "es", "fr", "pl", "sk", "tr"] {
            let part = crate::lang::part("boards", l);
            for b in all() {
                for w in words(b) {
                    assert!(is_a_key(w) || part.contains_key(w), "{l}: {} says {w}", b.id);
                }
            }
        }
    }
    #[test]
    fn buttons_go_to_the_program_used_last() {
        let b = find("browser").unwrap();
        let name = |l: &[Open], chosen: &str| match b.goes(l, chosen) {
            Goes::To(p, _) => p.name.clone(),
            Goes::Front(_) => "front".into(),
            Goes::Nowhere => "nowhere".into(),
        };
        let l = [window("notepad", "", true), window("msedge", "", false), window("chrome", "", false)];
        assert_eq!((name(&l, ""), name(&l, "Chrome"), name(&l, "Opera")), ("Edge".into(), "Chrome".into(), "Edge".into()));
        assert_eq!(name(&l[..1], ""), "nowhere");
        let edit = find("edit").unwrap();
        assert!(matches!(edit.goes(&l, ""), Goes::Front(Some(w)) if w.exe == "notepad"));
        assert!(matches!(edit.goes(&[], ""), Goes::Front(None)));
    }
    #[test]
    fn what_a_program_cannot_do_is_not_shown() {
        let b = read("x", r#"{"name": "X", "icon": "x", "group": "remotes", "place": 1, "programs": [{"name": "A", "exe": ["a"], "source": "", "does": {"one": ",a", "two": ",b"}}, {"name": "B", "exe": ["b"], "source": "", "like": "A", "does": {"two": ",c"}},
            {"name": "C", "exe": ["c"], "source": "", "at_it": "full", "does": {"one": ",a"}}], "shows": [{"row": "keys", "buttons": [{"id": "one"}, {"id": "two"}]}, {"row": "keys", "when": "on", "buttons": [{"id": "one", "text": "Go on"}]}]}"#);
        let seen = |l: &[Open]| -> Vec<String> { b.with_programs(l, "", "en")["rows"].as_array().unwrap().iter().flat_map(|r| r["buttons"].as_array().unwrap()).map(|b| b["text"].as_str().unwrap().into()).collect() };
        assert_eq!(seen(&[window("b", "", true)]), ["one", "two"]);
        assert!(matches!(&b.programs[1].does["two"], Does::One(k) if k == ",c") && matches!(&b.programs[1].does["one"], Does::One(k) if k == ",a"));
        let mut c = window("c", "", true);
        assert_eq!(seen(&[c.clone()]), ["one"]);
        c.full = true;
        assert_eq!(seen(&[c]), ["one", "Go on"]);
    }
}
