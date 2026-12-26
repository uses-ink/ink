use model::{Media, Tint};

use super::token::Token;
use super::{Clause, Error};
use crate::law::Law;
use crate::outcome::Outcome;

/// What a `picture <path>:` claim says.
#[derive(Debug, Clone, PartialEq)]
pub enum Fact {
    /// `size 40x20`: the size written wherever the picture is shown.
    Size(String, (u32, u32)),
    /// `variants 16 32`: the widths of its smaller copies, or `none`.
    Variants(String, Vec<u32>),
    /// `tint blue`: the colour of its box until it is there, or `none`.
    Tinted(String, Option<Tint>),
}

impl Clause for Fact {
    fn parse(subject: &[Token], tokens: &[Token]) -> Result<Option<Self>, Error> {
        let words: Vec<&str> = subject.iter().filter_map(Token::word).collect();
        let ["picture", path] = words.as_slice() else { return Ok(None) };
        let path = (*path).to_owned();
        let words = Token::words(tokens)?;
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        Ok(Some(match words.as_slice() {
            ["size", size] => Self::Size(path, Token::pair(size, 'x')?),
            ["tint", "none"] => Self::Tinted(path, None),
            ["tint", tint] => Self::Tinted(path, Some(tint.parse().map_err(|_| Error::Unknown { family: "picture" })?)),
            ["variants", "none"] => Self::Variants(path, Vec::new()),
            ["variants", widths @ ..] if !widths.is_empty() => {
                Self::Variants(path, widths.iter().map(|w| Token::number(w)).collect::<Result<_, _>>()?)
            }
            _ => return Err(Error::Unknown { family: "picture" }),
        }))
    }

    fn apply<L: Law>(&self, out: &Outcome<L>) {
        match self {
            Self::Size(path, (width, height)) => {
                Self::shown(out, path, &format!("[width=\"{width}\"][height=\"{height}\"]"));
            }
            Self::Tinted(path, Some(tint)) => Self::shown(out, path, &format!(".tint-{tint}")),
            Self::Tinted(path, None) => Self::shown(out, path, ":not([class])"),
            Self::Variants(path, widths) => {
                let _ = out.served(&format!("/{path}"));
                let prefix = format!("/{path}-");
                let routes = out.built().artifacts.iter().map(|(route, _)| route.as_str());
                let mut found: Vec<u32> =
                    routes.filter_map(|r| r.strip_prefix(&prefix)?.strip_suffix("w.avif")?.parse().ok()).collect();
                found.sort_unstable();
                out.expect(&format!("variants of {path}"), &found, widths);
            }
        }
    }
}

impl Fact {
    /// Asserts that every page that shows a picture shows it so.
    fn shown<L: Law>(out: &Outcome<L>, path: &str, so: &str) {
        let shown = format!("img[src=\"/{path}\"]");
        let pages = out.built().artifacts.iter().filter(|(_, a)| a.media == Media::Html);
        let (mut all, mut right) = (0, 0);
        for (route, _) in pages {
            let page = out.page(route.as_str());
            all += page.all(&shown).len();
            right += page.all(&format!("{shown}{so}")).len();
        }
        assert!(all > 0, "no page shows {path}");
        out.expect(&format!("{path} shown as {so}"), &right, &all);
    }
}
