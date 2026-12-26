use std::ops::Range;

use linkify::{LinkFinder, LinkKind};
use unspliced::UrlBuf;
use url::Url;

use super::frame::Inline;
use crate::markdown::Ref;

/// Addresses typed as they are, `https://example.com`, `www.example.com` or `me@example.com`, which GitHub makes
/// links of. Of a name without either, such as `main.rs`, nobody can say whether it is one.
pub struct Bare(LinkFinder);

impl Bare {
    /// How an address starts that has its scheme, or can do without.
    const SCHEMES: [&'static str; 2] = ["https://", "http://"];
    const WWW: &'static str = "www.";
    /// Quotes, dots and dashes as they are set. Those typed inside an address stay as typed, so these are around one.
    const SET: [char; 7] = ['\u{2018}', '\u{2019}', '\u{201c}', '\u{201d}', '\u{2026}', '\u{2013}', '\u{2014}'];

    pub fn new() -> Self {
        let mut finder = LinkFinder::new();
        finder.kinds(&[LinkKind::Url, LinkKind::Email]).url_must_have_scheme(false);
        Self(finder)
    }

    /// The addresses in a text, and where in it each is.
    pub fn all(&self, text: &str) -> impl Iterator<Item = (Range<usize>, UrlBuf)> {
        self.0.links(text).filter_map(|link| {
            let (range, mail) = self.within(text, link.start()..link.end())?;
            let typed = text.get(range.clone())?;
            let starts = |start: &str| typed.get(..start.len()).is_some_and(|head| head.eq_ignore_ascii_case(start));
            let whole = match () {
                () if mail => ["mailto:", typed].concat(),
                () if Self::SCHEMES.into_iter().any(starts) => typed.to_owned(),
                () if starts(Self::WWW) => ["https://", typed].concat(),
                () => return None,
            };
            // One that no browser can read leads nowhere.
            Url::parse(&whole).ok()?;
            Some((range, UrlBuf::checked(whole).ok()?))
        })
    }

    /// The address at `found`, and whether it is one of mail, without the marks set around it, which linkify takes for letters.
    fn within(&self, text: &str, mut found: Range<usize>) -> Option<(Range<usize>, bool)> {
        loop {
            let typed = text.get(found.clone())?;
            let inner = typed.trim_start_matches(Self::SET);
            let start = found.start + typed.len() - inner.len();
            let link = self.0.links(inner.trim_end_matches(Self::SET)).next()?;
            let narrowed = start + link.start()..start + link.end();
            if narrowed == found {
                return Some((found, *link.kind() == LinkKind::Email));
            }
            found = narrowed;
        }
    }

    /// The same words, with a link for each address; what is a link or code already stays. An address that marks cut in
    /// two, as in `example.com/a*b*c`, is no link: it would lead elsewhere than it says.
    pub fn link(&self, inlines: Vec<Inline>) -> Vec<Inline> {
        let mut linked = Vec::with_capacity(inlines.len());
        let mut inlines = inlines.into_iter().peekable();
        while let Some(inline) = inlines.next() {
            let cut = matches!(inlines.peek(), Some(Inline::Text(_) | Inline::Marked(..) | Inline::Math(_)));
            match inline {
                Inline::Text(text) => {
                    let mut done = 0;
                    for (range, url) in self.all(&text).filter(|(range, _)| !cut || range.end < text.len()) {
                        let (before, typed) = (text.get(done..range.start), text.get(range.clone()));
                        linked.extend(before.filter(|text| !text.is_empty()).map(|text| Inline::Text(text.to_owned())));
                        let text = typed.map(|typed| Inline::Text(typed.to_owned())).into_iter().collect();
                        linked.push(Inline::Link { target: Ref::Web(url), title: None, name: None, text });
                        done = range.end;
                    }
                    let rest = text.get(done..).filter(|rest| !rest.is_empty());
                    linked.extend(rest.map(|rest| Inline::Text(rest.to_owned())));
                }
                Inline::Marked(mark, inner) => linked.push(Inline::Marked(mark, self.link(inner))),
                other => linked.push(other),
            }
        }
        linked
    }
}
