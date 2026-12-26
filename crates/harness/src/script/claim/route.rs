use super::token::{Bound, Token};
use super::{Clause, Error};
use crate::law::Law;
use crate::outcome::Outcome;
use model::{Artifact, Media};

/// What a `route <route>:` or `routes [<prefix>]:` claim says.
#[derive(Debug, Clone, PartialEq)]
pub enum Fact {
    /// `html`: the kind of file there.
    Media(String, Media),
    /// `none`: nothing there.
    Absent(String),
    /// `bytes < 8000`
    Bytes(String, Bound),
    /// `same /b`: the same bytes at both.
    Same(String, String),
    /// `starts "text"`
    Starts(String, String),
    /// ``route /feed.xml: holds `<title>` ``: the file has these bytes somewhere in it.
    Holds(String, String),
    /// `header name "value"`
    Header(String, String, String),
    /// `header name holds "part"`
    HeaderHolds(String, String, String),
    /// `"/a/", "/a/b/"`: every route under the prefix, in order.
    Under(String, Vec<String>),
    /// `count < 3`: how many routes are under the prefix.
    Count(String, Bound),
}

impl Clause for Fact {
    fn parse(subject: &[Token], tokens: &[Token]) -> Result<Option<Self>, Error> {
        use Token::{Text as T, Word as W};
        let words: Vec<&str> = subject.iter().filter_map(Token::word).collect();
        let route = match words.as_slice() {
            ["route", route] => (*route).to_owned(),
            ["routes"] => return Self::under("/", tokens).map(Some),
            ["routes", prefix] => return Self::under(prefix, tokens).map(Some),
            _ => return Ok(None),
        };
        let Some((W(verb), rest)) = tokens.split_first() else { return Err(Error::Unknown { family: "route" }) };
        Ok(Some(match (verb.as_str(), rest) {
            ("none", []) => Self::Absent(route),
            ("bytes", rest) => Self::Bytes(route, Bound::parse(rest)?),
            ("same", [W(other)]) => Self::Same(route, other.clone()),
            ("starts", [T(text)]) => Self::Starts(route, text.clone()),
            ("holds", [Token::Selector(text)]) => Self::Holds(route, text.clone()),
            ("header", [W(name), T(value)]) => Self::Header(route, name.clone(), value.clone()),
            ("header", [W(name), W(holds), T(part)]) if holds == "holds" => {
                Self::HeaderHolds(route, name.clone(), part.clone())
            }
            (media, []) => Self::Media(route, Token::media(media)?),
            _ => return Err(Error::Unknown { family: "route" }),
        }))
    }

    fn apply<L: Law>(&self, out: &Outcome<L>) {
        match self {
            Self::Media(route, media) => out.holds(route, *media),
            Self::Absent(route) => out.lacks(route),
            Self::Bytes(route, bound) => bound.check(&format!("{route} bytes"), out.served(route).bytes.len()),
            Self::Same(a, b) => {
                assert!(out.served(a).bytes == out.served(b).bytes, "{a} and {b} differ");
            }
            Self::Starts(route, text) => {
                let found = String::from_utf8_lossy(&out.served(route).bytes).into_owned();
                assert!(found.starts_with(text.as_str()), "{route} does not start with {text:?}:\n{found}");
            }
            Self::Holds(route, text) => {
                let found = String::from_utf8_lossy(&out.served(route).bytes).into_owned();
                assert!(found.contains(text.as_str()), "{route} does not hold {text:?}:\n{found}");
            }
            Self::Header(route, name, value) => {
                out.expect(&format!("{route} header {name}"), &Self::header(out, route, name), &Some(value.as_str()));
            }
            Self::HeaderHolds(route, name, part) => {
                let found = Self::header(out, route, name);
                assert!(found.is_some_and(|v| v.contains(part.as_str())), "{route} header {name} is {found:?}");
            }
            Self::Under(prefix, wanted) => {
                out.expect(&format!("routes under {prefix}"), &Self::beneath(out, prefix), wanted);
            }
            Self::Count(prefix, bound) => {
                bound.check(&format!("routes under {prefix}"), Self::beneath(out, prefix).len());
            }
        }
    }
}

impl Fact {
    fn under(prefix: &str, tokens: &[Token]) -> Result<Self, Error> {
        match tokens.split_first() {
            Some((Token::Word(verb), rest)) if verb == "count" => {
                Ok(Self::Count(prefix.to_owned(), Bound::parse(rest)?))
            }
            _ => Ok(Self::Under(prefix.to_owned(), Token::texts(tokens)?)),
        }
    }

    fn header<L: Law>(out: &Outcome<L>, route: &str, name: &str) -> Option<&'static str> {
        let Artifact { media, shut, .. } = *out.served(route);
        let headers = if shut { site::Headers::shut(media) } else { site::Headers::of(media) };
        headers.into_iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, value)| value)
    }

    /// Every route at or under a prefix, by whole segments: `/a` holds `/a/` and `/a/b/`, never `/ab/`.
    fn beneath<L: Law>(out: &Outcome<L>, prefix: &str) -> Vec<String> {
        let folder = format!("{}/", prefix.trim_end_matches('/'));
        let routes = out.built().artifacts.iter().map(|(route, _)| route.as_str());
        let found: Vec<String> = routes.filter(|r| *r == prefix || r.starts_with(&folder)).map(str::to_owned).collect();
        assert!(!found.is_empty(), "nothing is under {prefix}; to say so, write `route {prefix}: none`");
        found
    }
}
