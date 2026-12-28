//! What somebody needs who has no camera at hand: the number of this PC, and the password that goes with it. The number comes from the introduction service and stays the same. The
//! password is ours alone: it never leaves this PC, not even in a form in which it could be found by trying (remote/password.rs).
//!
//! They are kept in a file of their own beside the settings, because versions before 3.3 throw away whatever they do not know in there. The password lies there as Windows has covered it.
use crate::config;
use crate::devices::Secret;
use crate::util::{random, unix_ms, Lock};
use serde::{Deserialize, Serialize};
use std::io;
use std::path::Path;
use std::sync::Mutex;

const FILE: &str = "access.json";
/// So short a password may be, and so long.
pub const SHORT: usize = 10;
pub const LONG: usize = 64;
/// Whoever was away hears of a new device for this long.
const NEWS: u64 = 90 * 24 * 3600 * 1000;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Access {
    /// The hub that the number belongs to. With other keys this PC is another one, and has another number.
    hub: String,
    number: String,
    password: Secret,
    /// Nobody gets in this way.
    pub off: bool,
    /// Devices that got in with the password, and who of the phones does not know it yet.
    news: Vec<News>,
}
#[derive(Clone, Serialize, Deserialize)]
struct News {
    name: String,
    at: u64,
    to: Vec<String>,
}
impl Access {
    /// The number as it was the last time, as long as the keys are the same.
    pub fn number(&self, hub: &str) -> Option<String> {
        (self.hub == hub && is_number(&self.number)).then(|| self.number.clone())
    }
    /// True if that is something new.
    pub fn got(&mut self, hub: &str, number: &str) -> bool {
        let new = is_number(number) && self.number(hub).as_deref() != Some(number);
        if new {
            (self.hub, self.number) = (hub.into(), number.into());
        }
        new
    }
    pub fn password(&self) -> &str {
        self.password.get()
    }
    /// What is wrong with this one: "short" or "weak". If nothing is, it is the password from now on.
    pub fn choose(&mut self, p: &str, pc: &str) -> Result<(), &'static str> {
        let p = p.trim();
        judge(p, &[pc, &self.number])?;
        self.password = Secret::new(p.into());
        Ok(())
    }
    /// One that nobody guesses, if there is none yet, or if Windows cannot open it because the file came from another PC.
    fn equip(&mut self) {
        if self.password().is_empty() {
            self.password = Secret::new(invent());
        }
    }
    /// Another one, of which nobody has heard yet.
    pub fn renew(&mut self) {
        self.password = Secret::new(invent());
    }
    pub fn tell_later(&mut self, name: &str, to: Vec<String>) {
        let now = unix_ms();
        self.news.retain(|n| n.at + NEWS > now && !n.to.is_empty());
        if !to.is_empty() {
            self.news.push(News { name: name.into(), at: now, to });
        }
        let n = self.news.len().saturating_sub(30);
        self.news.drain(..n);
    }
    /// What this phone has not heard yet: name and time. It counts as told then.
    pub fn news_for(&mut self, device: &str) -> Vec<(String, u64)> {
        let l = self.news.iter_mut().filter_map(|n| {
            let i = n.to.iter().position(|d| d == device)?;
            n.to.swap_remove(i);
            Some((n.name.clone(), n.at))
        });
        l.collect()
    }
}
pub fn is_number(n: &str) -> bool {
    n.len() == 9 && n.bytes().all(|b| b.is_ascii_digit()) && !n.starts_with('0')
}
/// As it counts: whoever types it may leave out the dashes, and spaces too.
pub fn bare(p: &str) -> String {
    p.chars().filter(|c| !c.is_whitespace() && *c != '-').collect()
}
/// Twelve letters and digits, 69 bits. None of them looks like another one.
pub fn invent() -> String {
    const LETTERS: &[u8] = b"abcdefghjkmnpqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut s = String::new();
    while s.len() < 14 {
        if s.len() % 5 == 4 {
            s.push('-');
        }
        let [n] = random::<1>();
        // Without this the first ones would come more often.
        if (n as usize) < 256 / LETTERS.len() * LETTERS.len() {
            s.push(LETTERS[n as usize % LETTERS.len()] as char);
        }
    }
    s
}

/// What stands at the top of every list that somebody would try, in the languages of the program. A password that is little more than one of these is one of the first guesses.
const WORDS: &[&str] = &[
    "password", "passwort", "passwd", "parola", "sifre", "şifre", "heslo", "haslo", "hasło", "contrasena", "contraseña", "motdepasse", "senha", "wachtwoord", "kennwort", "qwerty", "qwertz", "azerty", "asdfgh", "yxcvb",
    "zxcvb", "qazwsx", "1q2w3e", "letmein", "welcome", "willkommen", "bienvenue", "hosgeldin", "admin", "administrator", "iloveyou", "seniseviyorum", "ichliebedich", "jetaime", "tequiero", "football", "futbol", "fussball",
    "baseball", "galatasaray", "fenerbahce", "besiktas", "trabzonspor", "istanbul", "monkey", "dragon", "sunshine", "princess", "superman", "batman", "starwars", "pokemon", "master", "shadow", "michael", "jennifer", "hello",
    "computer", "bilgisayar", "cookimote", "cookie", "kurabiye", "windows", "microsoft", "google", "secret", "geheim", "abcdef", "abc123", "trustno", "whatever", "changeme", "default", "internet", "samsung", "iphone",
];
fn judge(p: &str, own: &[&str]) -> Result<(), &'static str> {
    let bare = bare(p);
    if bare.chars().count() < SHORT || p.chars().count() > LONG {
        return Err("short");
    }
    let low = bare.to_lowercase();
    let l: Vec<char> = low.chars().collect();
    let kinds = l.iter().collect::<std::collections::HashSet<_>>().len();
    // Digits alone: a date, a telephone number. Too few different ones. The same few again and again. One after the other, on or back.
    let digits = l.iter().all(|c| c.is_ascii_digit());
    let again = (1..=l.len() / 2).any(|n| (n..l.len()).all(|i| l[i] == l[i - n]));
    let steps = l.windows(2).filter(|w| (w[1] as i32 - w[0] as i32).abs() == 1).count();
    if digits || kinds < 5 || again || steps * 3 > l.len() * 2 {
        return Err("weak");
    }
    // A word that everybody knows, with little besides, also with 0 for o and the like.
    let plain = |s: &str| -> String { s.to_lowercase().chars().map(|c| match c { '0' => 'o', '1' | '!' => 'i', '3' => 'e', '4' | '@' => 'a', '5' | '$' => 's', '7' => 't', c => c }).collect() };
    let left = |w: &str, all: &str| all.replace(w, "").chars().filter(|c| c.is_alphabetic()).count();
    let read = plain(&low);
    let known = WORDS.iter().any(|w| low.contains(w) && left(w, &low) < 5 || read.contains(&plain(w)) && left(&plain(w), &read) < 5);
    let named = own.iter().map(|w| self::bare(w).to_lowercase()).any(|w| w.chars().count() > 3 && low.contains(&w) && left(&w, &low) < 5);
    if known || named { Err("weak") } else { Ok(()) }
}

/// As it is on the disk. An error means that it is there, but cannot be read right now.
pub fn load(dir: &Path) -> io::Result<Access> {
    let mut a: Access = match config::patient(|| std::fs::read(dir.join(FILE))) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Access::default(),
        r => serde_json::from_slice(&r?).unwrap_or_default(),
    };
    a.equip();
    Ok(a)
}
/// Writes it down, if that is anything new.
pub fn save(dir: &Path, a: &Access) -> io::Result<()> {
    static LAST: Mutex<Vec<u8>> = Mutex::new(Vec::new());
    let text = serde_json::to_vec_pretty(a).unwrap_or_default();
    let mut last = LAST.get();
    if *last != text || !dir.join(FILE).exists() {
        config::write_as(dir, FILE, &text)?;
        *last = text;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_is_easily_guessed_is_refused() {
        for p in ["", "Kv7m-Rq2x", "aaaaaaaaaa", "1234567890", "0532 123 45 67", "abcdefghijkl", "9876543210ab", "abcabcabcabc", "Password2027!", "P@ssw0rd2027", "sifre123456", "Şifrem12345", "qwertyuiop", "Galatasaray1905", "cookimote2027", "Living-Room-PC1", "wohnzimmer1"] {
            assert!(judge(p, &["LIVINGROOMPC", "Wohnzimmer"]).is_err(), "{p}");
        }
        for p in ["Kv7m-Rq2x-9tBn", "correct horse battery", "mavi kedi pencerede", "Zx9!kLm2#pQ", "drei gelbe Enten"] {
            assert_eq!(judge(p, &["LIVINGROOMPC"]), Ok(()), "{p}");
        }
        for _ in 0..200 {
            let p = invent();
            assert!(p.len() == 14 && judge(&p, &["PC"]).is_ok() && bare(&p).len() == 12, "{p}");
        }
    }
    #[test]
    fn it_is_kept_and_covered() {
        let d = std::env::temp_dir().join(format!("cookimote-access-{}", crate::util::hex(&random::<4>())));
        std::fs::create_dir_all(&d).unwrap();
        let mut a = load(&d).unwrap();
        assert!(judge(a.password(), &[]).is_ok() && a.number("hub").is_none() && a.got("hub", "482913605") && !a.got("hub", "482913605") && !a.got("hub", "nonsense"));
        a.choose("mavi kedi pencerede", "PC").unwrap();
        assert!(a.choose("kisa", "PC") == Err("short") && a.password() == "mavi kedi pencerede");
        a.tell_later("New", vec!["a".into(), "b".into()]);
        save(&d, &a).unwrap();
        let mut b = load(&d).unwrap();
        assert!(b.password() == a.password() && b.number("hub").as_deref() == Some("482913605") && b.number("other").is_none());
        assert_eq!((b.news_for("a").len(), b.news_for("a").len(), b.news_for("c").len(), b.news_for("b").len()), (1, 0, 0, 1));
        let _ = std::fs::remove_dir_all(&d);
    }
}
