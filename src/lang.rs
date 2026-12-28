//! The languages. One file each under web/lang holds everything the phone, the window and the tray say.
use crate::util::Lock;
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

static BUILT: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/languages.rs"));

pub struct Lang {
    code: String,
    raw: String,
    /// What a system or a browser calls it, in small letters: "no" and "nn" are Norwegian as well. And what begins like that and is another one, as the Chinese of Taiwan.
    tags: Vec<String>,
    not: Vec<String>,
    /// What a page has to know of it before it has its words.
    about: Value,
}
fn read(code: &str, raw: &str) -> Lang {
    let v: Value = serde_json::from_str(raw).unwrap_or_default();
    let list = |k: &str| -> Vec<String> { v[k].as_array().into_iter().flatten().filter_map(|x| x.as_str()).map(str::to_lowercase).collect() };
    let mut tags = list("tags");
    if tags.is_empty() {
        tags.push(code.to_lowercase());
    }
    let mut about = json!({"name": v["name"]});
    for k in ["tags", "not", "units"] {
        if !v[k].is_null() {
            about[k] = v[k].clone();
        }
    }
    Lang { code: code.into(), raw: raw.into(), tags, not: list("not"), about }
}
/// All of them, in the order of their own names: those in Latin letters first ("sort" in their files).
fn all() -> &'static [Lang] {
    static ALL: OnceLock<Vec<Lang>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut l: Vec<Lang> = match crate::util::test_switch("COOKIMOTE_WEB").and_then(|d| std::fs::read_dir(std::path::Path::new(&d).join("lang")).ok()) {
            // For the tests: a new file is there without building anything.
            Some(d) => d.flatten().filter(|f| f.path().extension().is_some_and(|x| x == "json")).filter_map(|f| Some((f.path().file_stem()?.to_str()?.to_string(), std::fs::read_to_string(f.path()).ok()?))).map(|(c, t)| read(&c, &t)).collect(),
            None => BUILT.iter().map(|(c, t)| read(c, t)).collect(),
        };
        l.sort_by_key(|l| serde_json::from_str::<Value>(&l.raw).ok().and_then(|v| v["sort"].as_str().map(str::to_string)).unwrap_or_else(|| l.code.clone()));
        l
    })
}
fn or_english(code: &str) -> &'static Lang {
    all().iter().find(|l| l.code == code).or_else(|| all().iter().find(|l| l.code == "en")).expect("English")
}

#[cfg(all(test, windows))]
pub fn codes() -> impl Iterator<Item = &'static str> {
    all().iter().map(|l| l.code.as_str())
}
pub fn known(code: &str) -> Option<&'static str> {
    all().iter().find(|l| l.code == code).map(|l| l.code.as_str())
}

/// The first of these that there are texts for ("pt-PT", "en-US"), or English. The pages do the same in web/words.js.
pub fn pick<S: AsRef<str>>(tags: &[S]) -> &'static str {
    let fits = |t: &str, l: &[String]| l.iter().filter(|x| t == x.as_str() || t.strip_prefix(x.as_str()).is_some_and(|r| r.starts_with('-'))).map(String::len).max().unwrap_or(0);
    tags.iter().map(|t| t.as_ref().to_lowercase()).find_map(|t| all().iter().find(|l| fits(&t, &l.tags) > fits(&t, &l.not))).map_or("en", |l| l.code.as_str())
}

fn texts(l: &Lang) -> Value {
    let live = crate::util::test_switch("COOKIMOTE_WEB").and_then(|d| std::fs::read_to_string(std::path::Path::new(&d).join(format!("lang/{}.json", l.code))).ok());
    serde_json::from_str(live.as_deref().unwrap_or(&l.raw)).unwrap_or_default()
}

pub type Part = std::sync::Arc<Map<String, Value>>;
/// One part of one language, for whoever needs many words of it again and again.
pub fn part(part: &str, code: &str) -> Part {
    static READ: Mutex<Option<HashMap<String, Part>>> = Mutex::new(None);
    let key = format!("{part}/{code}");
    let mut read = READ.get();
    let read = read.get_or_insert_default();
    // The tests change the texts while the program runs.
    if crate::util::test_switch("COOKIMOTE_WEB").is_some() {
        read.clear();
    }
    let l = or_english(code);
    read.entry(key).or_insert_with(|| Part::new(texts(l)[part].as_object().cloned().unwrap_or_default())).clone()
}

/// The words of one language for one of the pages ("phone", "window" or "remote").
fn words(part: &str, l: &Lang) -> Value {
    // The window with another PC's screen gives the same reasons as the list in the main window.
    let parts: &[&str] = if part == "remote" { &["both", "window", "remote"] } else { &["both", part] };
    let mut v = texts(l);
    parts.iter().filter_map(|p| if let Value::Object(o) = v[*p].take() { Some(o) } else { None }).flatten().collect::<Map<String, Value>>().into()
}
/// Every language's name, and the words of the one that is spoken and of English, as JavaScript. The others come when they are chosen, see `file`.
pub fn for_page(part: &str, spoken: &str) -> String {
    // By hand, because the order counts and a map of serde would sort it by the codes.
    let all = all().iter().map(|l| {
        let mut v = l.about.clone();
        if l.code == spoken || l.code == "en" {
            v["w"] = words(part, l);
        }
        format!("{}:{v}", json!(l.code))
    });
    format!("{{{}}}", all.collect::<Vec<_>>().join(",")).replace("</", "<\\/")
}
/// "de/phone": the words of a language that the page did not come with.
pub fn file(path: &str) -> Option<Vec<u8>> {
    let (code, part) = path.split_once('/')?;
    let l = all().iter().find(|l| l.code == code)?;
    ["phone", "window", "remote"].contains(&part).then(|| words(part, l).to_string().into_bytes())
}

/// What a browser is told that is too old for the page: title and words.
pub fn aged(spoken: &str) -> String {
    let t = texts(or_english(spoken));
    json!([t["phone"]["agedT"], t["phone"]["agedB"]]).to_string().replace("</", "<\\/")
}

/// What the tray icon, its menu and the notes say.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn tray(code: &str, key: &str, args: &[&str]) -> String {
    say("tray", code, key, args)
}
/// One text out of a part of a language. "%1" and "%2" are filled in.
pub fn say(part: &str, code: &str, key: &str, args: &[&str]) -> String {
    let t = texts(or_english(code));
    // In one go, so that a "%2" inside a name stays what it is.
    let mut out = String::new();
    let mut c = t[part][key].as_str().unwrap_or_default().chars().peekable();
    while let Some(x) = c.next() {
        match c.peek().and_then(|d| d.to_digit(10)).filter(|_| x == '%') {
            Some(n) => {
                c.next();
                out += args.get(n.wrapping_sub(1) as usize).unwrap_or(&"");
            }
            None => out.push(x),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn every() -> Vec<(&'static str, Value)> {
        all().iter().map(|l| (l.code.as_str(), serde_json::from_str(&l.raw).expect(&l.code))).collect()
    }
    fn holes(s: &str) -> BTreeSet<char> {
        s.match_indices('%').filter_map(|(i, _)| s[i + 1..].chars().next()).filter(char::is_ascii_digit).collect()
    }

    #[test]
    fn every_language_says_everything() {
        let all = every();
        let en = &all.iter().find(|l| l.0 == "en").unwrap().1;
        for (code, l) in &all {
            assert!(l["name"].as_str().is_some_and(|n| !n.is_empty()), "{code}");
            for part in ["both", "phone", "boards", "get", "window", "remote", "tray"] {
                let (a, b) = (en[part].as_object().unwrap(), l[part].as_object().unwrap());
                assert_eq!(a.keys().collect::<Vec<_>>(), b.keys().collect::<Vec<_>>(), "{code} {part}");
                for (k, v) in b {
                    let (v, e) = (v.as_str().unwrap(), a[k].as_str().unwrap());
                    assert!(!v.is_empty() && v.trim() == v, "{code} {part} {k}");
                    // Around a time of day, %2 is the time together with the word or the ending that goes with it.
                    if ["ends", "at", "shutAt"].contains(&k.as_str()) && part == "phone" {
                        assert_eq!(holes(v).len(), 1, "{code} {k}");
                    } else {
                        assert_eq!(holes(v), holes(e), "{code} {part} {k}");
                    }
                }
            }
        }
    }
    #[test]
    fn the_right_one_is_picked() {
        let want = [("tr-TR", "tr"), ("de-AT", "de"), ("cs", "cs"), ("es-MX", "es"), ("fr-CA", "fr"), ("sk-SK", "sk"), ("pl", "pl"), ("en-GB", "en"), ("fil-PH", "en"), ("xx", "en"), ("", "en")];
        for (tag, l) in want {
            assert_eq!(pick(&[tag]), l, "{tag}");
        }
        assert!(pick(&["xx", "sk-SK", "de"]) == "sk" && known("cs") == Some("cs") && known("xx").is_none() && known("").is_none());
        if known("zh-Hans").is_some() {
            let want = [("zh-CN", "zh-Hans"), ("zh-Hans-SG", "zh-Hans"), ("zh", "zh-Hans"), ("zh-TW", "en"), ("zh-Hant-HK", "en"), ("nn-NO", "nb"), ("no", "nb"), ("nb-NO", "nb"), ("pt-PT", "pt-BR"), ("pt-BR", "pt-BR"), ("fi-FI", "fi"), ("ja-JP", "ja"), ("id-ID", "id")];
            for (tag, l) in want {
                assert_eq!(pick(&[tag]), l, "{tag}");
            }
            assert_eq!(pick(&["zh-TW", "ja"]), "ja");
        }
    }
    #[test]
    fn notes_fit_into_windows() {
        for l in all() {
            for k in ["tray", "timer-soon", "open", "copy", "keep-on", "quit", "off", "port", "file", "files"] {
                let s = tray(&l.code, k, &["a", "b"]);
                assert!(!s.is_empty() && !s.contains('%') && s.encode_utf16().count() < 255, "{} {k}", l.code);
            }
            assert!(tray(&l.code, "off", &[]).encode_utf16().count() + 16 < 127);
            let odd = tray(&l.code, "file", &["100%1.txt", "%2%1"]);
            assert!(odd.contains("100%1.txt") && odd.contains("%2%1"), "{odd}");
        }
    }
    #[test]
    fn pages_get_their_part() {
        let v: Value = serde_json::from_str(&for_page("window", "tr")).unwrap();
        assert!(v.as_object().unwrap().len() == all().len() && v["de"]["name"] == "Deutsch" && v["de"]["w"].is_null() && file("de/window").is_some() && file("de/x").is_none() && file("../de/phone").is_none() && v["tr"]["w"]["mins"] == "%1 dk" && v["en"]["w"]["e:off"].is_string() && v["en"]["w"]["pad"].is_null());
    }
}
