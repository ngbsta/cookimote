//! Pages for films, in whatever browser: what they are called and which keys they take, from their own help pages. A page that is not here gets C and F, which most of them know (players/browsers.rs).
//! What a page does not have is not offered for it, and none of its keys is here for which its makers have written down nothing.

/// Ctrl, Alt, Shift as in keys.rs, and the name of the key. What keys.rs does not know is a character, wherever that is on the keyboard.
pub type Tap = (&'static str, &'static str);
#[derive(Debug)]
pub struct Site {
    /// What people call it.
    pub name: &'static str,
    /// What the title of its window says, in small letters.
    pub mark: &'static str,
    /// The title of the window always says what is on as well. If it does not, something else plays.
    pub exact: bool,
    /// Its makers have said nothing about its keys: C and F as everywhere.
    pub usual: bool,
    /// Subtitles on and off. `more`: the same key goes through all there are.
    pub subs: Option<Tap>,
    pub more: bool,
    pub lang: Option<Tap>,
    pub next: Option<Tap>,
    pub intro: Option<Tap>,
    pub full: Option<Tap>,
    /// What only this page has: "slower", "faster", "wide" (the picture as wide as the window), "mini" (small, in the corner).
    pub extra: &'static [(&'static str, Tap)],
}
const NONE: Site = Site { name: "", mark: "", exact: false, usual: false, subs: None, more: false, lang: None, next: None, intro: None, full: None, extra: &[] };
const F: Option<Tap> = Some(("", "f"));
static ALL: &[Site] = &[
    // support.google.com/youtube/answer/7631406; T is named by its makers in support.google.com/youtube/thread/1087239
    Site {
        name: "YouTube", mark: " - youtube", exact: true, subs: Some(("", "c")), next: Some(("s", "n")), full: F,
        extra: &[("slower", ("", "<")), ("faster", ("", ">")), ("wide", ("", "t")), ("mini", ("", "i"))], ..NONE
    },
    // help.netflix.com/node/24855
    Site { name: "Netflix", mark: "netflix", intro: Some(("", "s")), full: F, ..NONE },
    // amazon.com/gp/help/customer/display.html?nodeId=GH5GWCRVQCKEEFM8
    Site { name: "Prime Video", mark: "prime video", subs: Some(("", "c")), more: true, lang: Some(("", "a")), full: F, ..NONE },
    // help.hulu.com/article/hulu-keyboard-controls
    Site { name: "Hulu", mark: "| hulu", full: F, ..NONE },
    // help.hbomax.com/us/Answer/Detail/000002553: "Keyboard shortcuts are not available at this time."
    Site { name: "HBO Max", mark: "hbo max", ..NONE },
    Site { name: "Disney+", mark: "disney+", usual: true, ..NONE },
    Site { name: "Twitch", mark: " - twitch", usual: true, ..NONE },
    Site { name: "Crunchyroll", mark: "crunchyroll", usual: true, ..NONE },
];
/// The page that a window of a browser shows.
pub fn site(title: &str) -> Option<&'static Site> {
    let t = title.to_lowercase();
    ALL.iter().find(|s| t.contains(s.mark))
}

/// The page on which something plays.
#[derive(Clone, Debug)]
pub struct Page {
    pub site: &'static Site,
    /// The window that shows it right now, one of those that were given. None while another tab lies over it: its keys would end up there.
    pub window: Option<usize>,
    media: String,
    title: String,
}
/// Which page it is that plays `media`, by the titles of the windows of its browser. `was`: what it was the last time.
pub fn page(media: &str, windows: &[&str], was: Option<&Page>) -> Option<Page> {
    // A page shows several spaces as one.
    let plain = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let said = plain(media);
    let of = |f: &dyn Fn(&str, &Site) -> bool| windows.iter().enumerate().find_map(|(i, w)| site(w).filter(|s| f(w, s)).map(|s| (i, s)));
    let named = || windows.iter().position(|w| !said.is_empty() && plain(w).contains(&said));
    let here = match named() {
        // It says so itself, and then no other window counts.
        Some(i) => site(windows[i]).map(|s| (i, s)),
        // Some tell Windows something else for a moment, while an advertisement runs for example.
        None => of(&|w, _| was.is_some_and(|p| p.title == w)).or_else(|| if was.is_some_and(|p| p.media == media && !media.is_empty()) { None } else { of(&|_, s| !s.exact || said.is_empty()) }),
    };
    match here {
        Some((i, site)) => Some(Page { site, window: Some(i), media: media.into(), title: windows[i].into() }),
        None if named().is_none() => was.filter(|p| p.media == media && !media.is_empty()).map(|p| Page { window: None, ..p.clone() }),
        None => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn known_by_the_title() {
        let of = |t: &str| site(t).map(|s| s.name);
        assert_eq!(of("Cats and more cats - YouTube - Google Chrome"), Some("YouTube"));
        assert_eq!(of("(3) Netflix in 2027 - YouTube - Google Chrome"), Some("YouTube"));
        assert_eq!(of("Netflix - Mozilla Firefox"), Some("Netflix"));
        assert_eq!(of("Prime Video: The Boat, Season 1 - Microsoft Edge"), Some("Prime Video"));
        assert_eq!((of("How YouTube works - Wikipedia"), of("News")), (None, None));
        // Every key is one that can be pressed.
        let keys = ALL.iter().flat_map(|s| [s.subs, s.lang, s.next, s.intro, s.full].into_iter().flatten().chain(s.extra.iter().map(|e| e.1)));
        assert!(keys.into_iter().all(|k| crate::keys::vk(k.1).is_some() || k.1.chars().count() == 1));
    }
    #[test]
    fn the_page_that_plays() {
        let is = |p: &Option<Page>| p.as_ref().map(|p| (p.site.name, p.window));
        let (cats, mail) = ("(2) Cats  and dogs - YouTube - Google Chrome", "Inbox - Google Chrome");
        let a = page("Cats and dogs", &[mail, cats], None);
        assert_eq!(is(&a), Some(("YouTube", Some(1))));
        // An advertisement, then another tab in front: still the same page, but without its keys.
        let b = page("Buy this", &[cats], a.as_ref());
        assert_eq!(is(&b), Some(("YouTube", Some(0))));
        assert_eq!(is(&page("Cats and dogs", &[mail], a.as_ref())), Some(("YouTube", None)));
        assert_eq!(is(&page("Cats and dogs", &["Netflix - Google Chrome"], a.as_ref())), Some(("YouTube", None)));
        // Music from a tab behind, while a film waits on YouTube in front.
        assert_eq!(is(&page("A song", &[cats], None)), None);
        assert_eq!(is(&page("A song", &["A song - Radio - Google Chrome", cats], a.as_ref())), None);
        // These do not say in their title what is on.
        assert_eq!(is(&page("The Boat", &["Netflix - Google Chrome"], None)), Some(("Netflix", Some(0))));
        assert_eq!(is(&page("", &[cats], None)), Some(("YouTube", Some(0))));
    }
}
