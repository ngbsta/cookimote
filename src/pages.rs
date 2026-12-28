//! The web pages, built into the exe: letters, icons, styles and code in one file each.
use crate::app::app;
use crate::themes::{self, Theme};
use crate::util::{gzip, Lock};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub const ICON_48: &[u8] = include_bytes!("../assets/icons/cookie-48.png");
pub const TILE_180: &[u8] = include_bytes!("../assets/icons/phone-180.png");
pub const TILE_512: &[u8] = include_bytes!("../assets/icons/phone-512.png");

pub struct Page {
    pub gz: Vec<u8>,
    pub etag: String,
}
impl Page {
    fn new(text: &str) -> Page {
        let gz = gzip(text.as_bytes());
        let etag = format!("\"{}\"", &crate::util::hex(&hmac_sha256::Hash::hash(&gz))[..16]);
        Page { gz, etag }
    }
    /// For browsers that cannot unpack it.
    pub fn html(&self) -> Vec<u8> {
        miniz_oxide::inflate::decompress_to_vec(&self.gz[10..self.gz.len() - 8]).unwrap_or_default()
    }
}

/// Files under web/. The tests on Linux read them anew every time.
macro_rules! web {
    ($n:literal) => {{
        let live = crate::util::test_switch("COOKIMOTE_WEB").and_then(|d| std::fs::read_to_string(std::path::Path::new(&d).join($n)).ok());
        live.unwrap_or_else(|| include_str!(concat!("../web/", $n)).to_string())
    }};
}

fn letters() -> String {
    // The second file adds Turkish and Central European letters.
    const EXT: &str = "U+0100-02BA,U+02BD-02C5,U+02C7-02CC,U+02CE-02D7,U+02DD-02FF,U+1E00-1E9F,U+1EF2-1EFF,U+2020,U+20A0-20AB,U+20AD-20C0,U+2113";
    let face = |f: &[u8], range: String| format!("@font-face{{font-family:Gabarito;font-weight:400 900;src:url(data:font/woff2;base64,{}) format('woff2'){range}}}", crate::util::base64(f));
    face(include_bytes!("../web/gabarito.woff2"), String::new()) + &face(include_bytes!("../web/gabarito-ext.woff2"), format!(";unicode-range:{EXT}"))
}

/// One page, dressed in the theme that is worn: so nobody sees another one first.
fn build(html: String, css: &[String], js: &[String], start: &str, part: &str, theme: &Theme, alone: bool) -> Page {
    let (more_css, more_js) = theme.inside(part, alone);
    let js = js.concat().replace("/*LANGS*/{}", &crate::lang::for_page(part, app().lang())).replace("/*THEMES*/[]", &themes::list());
    Page::new(
        &html
            .replace("/*CSS*/", &format!("{}\n{}\n{more_css}", letters(), css.concat()))
            .replace("<!--ICONS-->", &web!("icons.svg"))
            .replace("/*JS*/", &format!("{js}\n{more_js}\n{start}"))
            .replace("/*AGED*/{}", &crate::lang::aged(app().lang()))
            .replace("%SKIN%", &theme.id)
            .replace("%PART%", part)
            .replace("%VER%", crate::app::VERSION)
            .replace("%BUILD%", &crate::app::build())
            .replace("%WAKE%", &crate::util::base64(include_bytes!("../web/wake.mp4"))),
    )
}

/// Every page is made once for each theme and language. Somebody who tries them all does not leave a hundred of them in memory.
fn kept(which: &'static str, make: fn(&Theme) -> Page) -> Arc<Page> {
    static ALL: Mutex<Option<HashMap<(&'static str, &'static str, String), Arc<Page>>>> = Mutex::new(None);
    let t = themes::or_first(&app().skin());
    if crate::util::test_switch("COOKIMOTE_WEB").is_some() {
        return Arc::new(make(&t));
    }
    let key = (which, app().lang(), t.id.clone());
    if let Some(p) = ALL.get().get_or_insert_with(HashMap::new).get(&key) {
        return p.clone();
    }
    let p = Arc::new(make(&t));
    let mut all = ALL.get();
    let all = all.get_or_insert_with(HashMap::new);
    if all.len() > 7 {
        all.clear();
    }
    all.insert(key, p.clone());
    p
}

pub fn phone() -> Arc<Page> {
    kept("phone", |t| phone_in(t, false))
}
/// The same page with everything in it, for the phone that gets it through the little one on the internet.
pub fn phone_alone() -> Arc<Page> {
    kept("phone alone", |t| phone_in(t, true))
}
fn phone_in(t: &Theme, alone: bool) -> Page {
    let css = [web!("base.css"), web!("off.css"), web!("phone.css"), web!("menu.css"), web!("board.css"), web!("gamepad.css"), web!("theme.css")];
    let js = [web!("shared.js"), web!("words.js"), web!("store.js"), web!("host.js"), web!("crypto.js"), web!("way.js"), web!("core/retry.js"), web!("qr.js"), web!("scan.js"), web!("off.js"), web!("core/link.js"), web!("state.js"), web!("oops.js"), web!("shape.js"), web!("pad.js"), web!("typing.js"), web!("player.js"), web!("core/mirror.js"), web!("screen.js"), web!("core/clip.js"), web!("clip.js"), web!("core/board.js"), web!("boards.js"), web!("make.js"), web!("core/gamepad.js"), web!("gamepad.js"), web!("favs.js"), web!("ups.js"), web!("menu.js"), web!("power.js"), web!("files.js"), web!("theme.js"), web!("theme-phone.js"), web!("snug.js")];
    build(web!("phone.html").replace("<!--OFF-->", web!("off.html").trim_end()), &css, &js, &web!("phone.js"), "phone", t, alone)
}

/// The small page that stands between the one of the phone and a file, see local/give.rs. `word` holds for it alone: nothing else on it may run.
pub fn between(lang: &str, word: &str, name: &str, size: u64, file: &str) -> String {
    let mut p = web!("get.html");
    for k in ["compass", "load", "files", "among", "here", "again", "back"] {
        p = p.replace(&format!("%{k}%"), &plain(&crate::lang::say("get", lang, k, &[])));
    }
    // What comes from outside goes in last, so that nothing in a name is taken for a place to fill.
    p.replace("%LANG%", lang).replace("%N%", word).replace("%SIZE%", &size.to_string()).replace("%FILE%", &plain(file)).replace("%NAME%", &plain(name))
}
/// As text in a page, whatever is in it.
fn plain(s: &str) -> String {
    s.chars().map(|c| if matches!(c, '&' | '<' | '>' | '"' | '\'') { format!("&#{};", c as u32) } else { c.to_string() }).collect()
}

/// What the core needs to reach a PC, for the pages in our own windows.
fn core() -> Vec<String> {
    vec![web!("own/program.js"), web!("core/seal.js"), web!("core/code.js"), web!("core/call.js"), web!("core/known.js")]
}
/// They know where the servers are that tell a PC its address, and what this PC speaks with others.
fn filled(s: &str) -> String {
    let stun: Vec<String> = crate::remote::places().map(|p| p.stun.iter().map(|s| format!("stun:{s}")).collect()).unwrap_or_default();
    s.replace("/*STUN*/[]", &serde_json::json!(stun).to_string()).replace("/*MATE*/0", &crate::mates::TALK.to_string()).replace("%NUMBER%", env!("BUILD_NUMBER"))
}
/// A page in one of our own windows.
fn own(html: String, css: &[String], js: &[String], start: String, part: &str, theme: &Theme) -> Page {
    build(html, css, &js.iter().map(|s| filled(s)).collect::<Vec<_>>(), &filled(&start), part, theme, false)
}
/// The main window.
pub fn pc() -> Arc<Page> {
    kept("window", |t| {
        let css = [web!("base.css"), web!("own/own.css"), web!("window/window.css"), web!("theme.css")];
        let js = [vec![web!("shared.js"), web!("words.js"), web!("store.js"), web!("theme.js"), web!("snug.js")], core(), vec![web!("window/deep.js"), web!("window/add.js"), web!("window/devices.js"), web!("window/files.js"), web!("window/settings.js"), web!("own/drop.js")]].concat();
        own(web!("window/window.html"), &css, &js, web!("window/window.js"), "window", t)
    })
}

/// The window with the screen of another PC.
pub fn far() -> Arc<Page> {
    kept("remote", |t| {
        let css = [web!("base.css"), web!("own/own.css"), web!("remote/remote.css"), web!("theme.css")];
        let line = vec![web!("core/far.js"), web!("core/retry.js"), web!("core/link.js"), web!("core/mirror.js"), web!("core/sound.js"), web!("core/clip.js"), web!("own/clip.js"), web!("own/carry.js"), web!("own/drop.js")];
        let screens = vec![web!("remote/order.js"), web!("remote/stage.js"), web!("remote/pointer.js"), web!("remote/mouse.js"), web!("remote/clips.js"), web!("remote/keys.js"), web!("remote/bar.js"), web!("remote/says.js")];
        let js = [vec![web!("shared.js"), web!("words.js"), web!("store.js"), web!("theme.js"), web!("snug.js")], core(), line, screens].concat();
        own(web!("remote/remote.html"), &css, &js, web!("remote/remote.js"), "remote", t)
    })
}

/// A page that nobody sees and that only carries files to another PC and back, see src/carry.rs. It has neither words nor looks.
pub fn unseen() -> Arc<Page> {
    kept("unseen", |_| {
        let js = [core(), vec![web!("core/far.js"), web!("core/link.js"), web!("own/carry.js"), web!("own/unseen.js")]].concat().concat();
        Page::new(&format!("<!doctype html><meta charset=\"utf-8\"><title>{}</title><script>{}</script>", crate::app::NAME, filled(&js)))
    })
}

/// What a page fetches when it puts on another theme: "oven/phone" is the theme for that page, "oven/pics/key.webp" one of its pictures.
pub fn theme(path: &str) -> Option<(&'static str, Vec<u8>)> {
    let (id, what) = path.split_once('/')?;
    let t = themes::all().into_iter().find(|t| t.id == id)?;
    Some(match what.strip_prefix("pics/") {
        Some(n) => ("image/webp", t.picture(n)?.to_vec()),
        None if what == "preview.webp" => ("image/webp", t.preview()?),
        None if matches!(what, "phone" | "window" | "remote") => ("application/json", t.pack(what)),
        None => return None,
    })
}
