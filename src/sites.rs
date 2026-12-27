//! Pages for films, in whatever browser: which keys they take, from their own help pages. A page that is not here gets C and F, which most of them know (players/browsers.rs).
//! What a page does not have is not offered for it, and none is here for which its makers have written down nothing.
pub type Tap = (&'static str, &'static str);
pub struct Site {
    /// What the title of its window says, in small letters.
    pub mark: &'static str,
    /// Subtitles on and off. `more`: the same key goes through all there are.
    pub subs: Option<Tap>,
    pub more: bool,
    pub lang: Option<Tap>,
    pub next: Option<Tap>,
    pub intro: Option<Tap>,
}
const NONE: Site = Site { mark: "", subs: None, more: false, lang: None, next: None, intro: None };
static ALL: &[Site] = &[
    // support.google.com/youtube/answer/7631406
    Site { mark: " - youtube", subs: Some(("", "c")), next: Some(("s", "n")), ..NONE },
    // help.netflix.com/node/24855
    Site { mark: "netflix", intro: Some(("", "s")), ..NONE },
    // amazon.com/gp/help/customer/display.html?nodeId=GH5GWCRVQCKEEFM8
    Site { mark: "prime video", subs: Some(("", "c")), more: true, lang: Some(("", "a")), ..NONE },
    // help.hulu.com/article/hulu-keyboard-controls
    Site { mark: "| hulu", ..NONE },
];
/// The page that a window of a browser shows.
pub fn site(title: &str) -> Option<&'static Site> {
    let t = title.to_lowercase();
    ALL.iter().find(|s| t.contains(s.mark))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn known_by_the_title() {
        let of = |t: &str| site(t).map(|s| s.mark);
        assert_eq!(of("Cats and more cats - YouTube - Google Chrome"), Some(" - youtube"));
        assert_eq!(of("Netflix - Mozilla Firefox"), Some("netflix"));
        assert_eq!(of("Prime Video: The Boat, Season 1 - Microsoft Edge"), Some("prime video"));
        assert_eq!((of("How YouTube works - Wikipedia"), of("News")), (None, None));
        // Every key is one that can be pressed.
        assert!(ALL.iter().flat_map(|s| [s.subs, s.lang, s.next, s.intro]).flatten().all(|k| crate::keys::vk(k.1).is_some()));
    }
}
