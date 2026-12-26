use model::{Either, Look};
use strum::VariantArray as _;

use super::token::{Bound, Cmp, Token};
use super::{Clause, Error};
use crate::law::Law;
use crate::outcome::{Outcome, PageCheck};

/// A `page <route>:` claim.
#[derive(Debug, Clone, PartialEq)]
pub struct Fact {
    /// The page.
    pub route: String,
    /// What must hold of it.
    pub says: Says,
}

/// What a claim says of a page. Every selector must match something except `lacks`'s, so a typo in one
/// never passes.
#[derive(Debug, Clone, PartialEq)]
pub enum Says {
    /// `has SELECTOR or has SELECTOR "holds"`
    Has(String, Option<String>),
    /// `lacks SELECTOR`
    Lacks(String),
    /// `count SELECTOR [<|<=|=|>=|>] N`
    Count(String, Bound),
    /// `text SELECTOR "exact"`: the first element's whole text.
    Text(String, String),
    /// `texts SELECTOR "a", "b"`: every element's text, in order.
    Texts(String, Vec<String>),
    /// `attr SELECTOR name ["value"]`: one element has it (with that value).
    Attr(String, String, Option<String>),
    /// `attrs SELECTOR name "a", "b"`: every value, in order.
    Attrs(String, String, Vec<String>),
    /// `no-attr SELECTOR name`: no element has it.
    NoAttr(String, String),
    /// `title "Exact | Site"`
    Title(String),
    /// `lang "en" or lang none`
    Lang(Option<String>),
    /// `look mono`: the look's sheet is linked.
    Sheet(Look),
    /// `canonical "https://…"`
    Canonical(String),
    /// `description "…" or description none`
    Description(Option<String>),
    /// `og title "…"`: an Open Graph property.
    Og(String, String),
    /// `links "/a/", "/b/#x"`: every internal link in main, in order, but not those ink gives headings.
    Links(Vec<String>),
    /// `holds "raw"`: the source holds this text.
    Holds(String),
    /// `holds !"raw"`: the source does not hold this text.
    Omits(String),
    /// `bytes < 8000`: a size budget.
    Bytes(Bound),
}

impl Clause for Fact {
    fn parse(subject: &[Token], tokens: &[Token]) -> Result<Option<Self>, Error> {
        let words: Vec<&str> = subject.iter().filter_map(Token::word).collect();
        let ["page", route] = words.as_slice() else { return Ok(None) };
        Ok(Some(Self { route: (*route).to_owned(), says: Says::parse(tokens)? }))
    }

    fn apply<L: Law>(&self, out: &Outcome<L>) {
        self.says.apply(&out.page(&self.route));
    }
}

impl Says {
    /// Texts a selector's matches must have; `none` is refused, since a typo would pass it.
    fn some(selector: &str, tokens: &[Token]) -> Result<Vec<String>, Error> {
        let texts = Token::texts(tokens)?;
        if texts.is_empty() { Err(Error::Vacuous { selector: selector.to_owned() }) } else { Ok(texts) }
    }

    fn parse(tokens: &[Token]) -> Result<Self, Error> {
        use Token::{Selector as S, Text as T, Word as W};
        let is = |token: &Token, word: &str| matches!(token, W(found) if found == word);
        Ok(match tokens {
            [verb, S(sel)] if is(verb, "has") => Self::Has(sel.clone(), None),
            [verb, S(sel), T(text)] if is(verb, "has") => Self::Has(sel.clone(), Some(text.clone())),
            [verb, S(sel)] if is(verb, "lacks") => Self::Lacks(sel.clone()),
            [verb, S(sel), rest @ ..] if is(verb, "count") => {
                let bound = Bound::parse(rest)?;
                if bound == (Bound { cmp: Cmp::Equal, value: 0 }) {
                    return Err(Error::Vacuous { selector: sel.clone() });
                }
                Self::Count(sel.clone(), bound)
            }
            [verb, S(sel), T(text)] if is(verb, "text") => Self::Text(sel.clone(), text.clone()),
            [verb, S(sel), rest @ ..] if is(verb, "texts") => Self::Texts(sel.clone(), Self::some(sel, rest)?),
            [verb, S(sel), W(attr)] if is(verb, "attr") => Self::Attr(sel.clone(), attr.clone(), None),
            [verb, S(sel), W(attr), T(value)] if is(verb, "attr") => {
                Self::Attr(sel.clone(), attr.clone(), Some(value.clone()))
            }
            [verb, S(sel), W(attr), rest @ ..] if is(verb, "attrs") => {
                Self::Attrs(sel.clone(), attr.clone(), Self::some(sel, rest)?)
            }
            [verb, S(sel), W(attr)] if is(verb, "no-attr") => Self::NoAttr(sel.clone(), attr.clone()),
            [verb, T(text)] if is(verb, "title") => Self::Title(text.clone()),
            [verb, none] if is(verb, "lang") && is(none, "none") => Self::Lang(None),
            [verb, T(text)] if is(verb, "lang") => Self::Lang(Some(text.clone())),
            [verb, W(look)] if is(verb, "look") => {
                Self::Sheet(look.parse().map_err(|_| Error::expected(Either(Look::VARIANTS), look))?)
            }
            [verb, T(text)] if is(verb, "canonical") => Self::Canonical(text.clone()),
            [verb, none] if is(verb, "description") && is(none, "none") => Self::Description(None),
            [verb, T(text)] if is(verb, "description") => Self::Description(Some(text.clone())),
            [verb, W(prop), T(text)] if is(verb, "og") => Self::Og(prop.clone(), text.clone()),
            [verb, rest @ ..] if is(verb, "links") => Self::Links(Token::texts(rest)?),
            [verb, T(text)] if is(verb, "holds") => Self::Holds(text.clone()),
            [verb, bang, T(text)] if is(verb, "holds") && is(bang, "!") => Self::Omits(text.clone()),
            [verb, rest @ ..] if is(verb, "bytes") => Self::Bytes(Bound::parse(rest)?),
            _ => return Err(Error::Unknown { family: "page" }),
        })
    }

    fn apply(&self, page: &PageCheck<'_>) {
        let one = |values: Vec<String>| values.into_iter().next();
        match self {
            Self::Has(s, None) => {
                let _ = page.has(s);
            }
            Self::Has(s, Some(t)) => {
                let _ = page.has(s).text(t);
            }
            Self::Lacks(s) => {
                let _ = page.lacks(s);
            }
            Self::Count(s, bound) => {
                let _ = page.has(s);
                bound.check(&format!("`{s}` count"), page.all(s).len());
            }
            Self::Text(s, t) => {
                let _ = page.expect(&format!("`{s}` text"), &one(page.all(s)), &Some(t.clone()));
            }
            Self::Texts(s, ts) => {
                let _ = page.expect(&format!("`{s}` texts"), &page.all(s), ts);
            }
            Self::Attr(s, a, None) => {
                let _ = page.expect(&format!("`{s}` has {a}"), &!page.attrs(s, a).is_empty(), &true);
            }
            Self::Attr(s, a, Some(v)) => {
                let _ = page.has(s).attr(a, v);
            }
            Self::Attrs(s, a, vs) => {
                let _ = page.expect(&format!("`{s}` {a} values"), &page.attrs(s, a), vs);
            }
            Self::NoAttr(s, a) => {
                let _ = page.has(s);
                let _ = page.expect(&format!("`{s}` {a} values"), &page.attrs(s, a), &Vec::new());
            }
            Self::Title(t) => {
                let _ = page.expect("title", &one(page.all("head > title")), &Some(t.clone()));
            }
            Self::Lang(l) => {
                let _ = page.expect("lang", &one(page.attrs("html", "lang")), l);
            }
            Self::Sheet(look) => {
                let sheet = site::Styles::look(*look).href().to_owned();
                let _ = page.expect(
                    &format!("links {sheet}"),
                    &page.attrs("link[rel=stylesheet]", "href").contains(&sheet),
                    &true,
                );
            }
            Self::Canonical(c) => {
                let _ = page.expect("canonical", &one(page.attrs("link[rel=canonical]", "href")), &Some(c.clone()));
            }
            Self::Description(d) => {
                let _ = page.expect("description", &one(page.attrs("meta[name=description]", "content")), d);
            }
            Self::Og(p, t) => {
                let _ = page.expect(
                    &format!("og:{p}"),
                    &one(page.attrs(&format!("meta[property=\"og:{p}\"]"), "content")),
                    &Some(t.clone()),
                );
            }
            Self::Links(ls) => {
                let internal: Vec<String> = page
                    .attrs("main a:not(.anchor, .contents a)", "href")
                    .into_iter()
                    .filter(|h| (h.starts_with('/') && !h.starts_with("//")) || h.starts_with('#'))
                    .collect();
                let _ = page.expect("links in main", &internal, ls);
            }
            Self::Holds(t) => {
                let _ = page.contains(t);
            }
            Self::Omits(t) => {
                let _ = page.omits(t);
            }
            Self::Bytes(bound) => bound.check("page bytes", page.source().len()),
        }
    }
}
