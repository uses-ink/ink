use model::Either;
use strum::VariantArray as _;

use super::token::{Bound, Token};
use super::{Clause, Error};
use crate::law::Law;
use crate::outcome::Outcome;

/// What a claim about the site's lists says. Subjects: `menu`, `home`, `section <route>`, `near <route>`,
/// `alias <route>`, `sitemap`, `robots`.
#[derive(Debug, Clone, PartialEq)]
pub enum Fact {
    /// `menu: "About"`: the header menu, in order.
    Menu(Vec<String>),
    /// `home: posts "A", "B"`: the posts a page lists, in order.
    Posts(String, Vec<String>),
    /// `home: years "2026"`: the years a page groups them by.
    Years(String, Vec<String>),
    /// `near /a/: older "B"`: the neighbour a post links to, or `none`.
    Near(String, Side, Option<String>),
    /// `alias /old/: /new/`
    Alias(String, String),
    /// `sitemap: "/", "/a/"`
    Sitemap(Vec<String>),
    /// `sitemap: count = 3`
    Entries(Bound),
    /// `robots: holds "text"`
    Robots(String),
}

/// Which neighbour of a post.
#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::Display, strum::EnumString, strum::VariantArray)]
#[strum(serialize_all = "lowercase")]
pub enum Side {
    /// The post before it in time.
    Older,
    /// The post after it.
    Newer,
}

impl Clause for Fact {
    fn parse(subject: &[Token], tokens: &[Token]) -> Result<Option<Self>, Error> {
        use Token::{Text as T, Word as W};
        let words: Vec<&str> = subject.iter().filter_map(Token::word).collect();
        Ok(Some(match (words.as_slice(), tokens) {
            (["menu"], _) => Self::Menu(Token::texts(tokens)?),
            (["home"], _) => Self::listed("/", tokens)?,
            (["section", route], _) => Self::listed(route, tokens)?,
            (["near", route], [W(side), name]) => {
                let side = side.parse().map_err(|_| Error::expected(Either(Side::VARIANTS), side))?;
                let name = match name {
                    T(title) => Some(title.clone()),
                    W(none) if none == "none" => None,
                    other => return Err(Error::expected("a \"title\" or none", other)),
                };
                Self::Near((*route).to_owned(), side, name)
            }
            (["alias", from], [W(to)]) => Self::Alias((*from).to_owned(), to.clone()),
            (["sitemap"], [W(verb), rest @ ..]) if verb == "count" => Self::Entries(Bound::parse(rest)?),
            (["sitemap"], _) => Self::Sitemap(Token::texts(tokens)?),
            (["robots"], [W(verb), T(text)]) if verb == "holds" => Self::Robots(text.clone()),
            (["near" | "alias" | "robots", ..], _) => return Err(Error::Unknown { family: "listing" }),
            _ => return Ok(None),
        }))
    }

    fn apply<L: Law>(&self, out: &Outcome<L>) {
        match self {
            Self::Menu(titles) => out.expect("menu", &out.menu(), titles),
            Self::Posts(route, titles) => {
                out.expect(&format!("posts listed on {route}"), &out.page(route).all(".posts a, .entries a"), titles);
            }
            Self::Years(route, years) => {
                out.expect(&format!("years on {route}"), &out.page(route).all(".year"), years);
            }
            Self::Near(route, side, title) => {
                let selector = match side {
                    Side::Older => "nav.near a.older > span",
                    Side::Newer => "nav.near a:not(.older) > span",
                };
                let found = out.page(route).all(selector).into_iter().next();
                out.expect(&format!("{side} of {route}"), &found, title);
            }
            Self::Alias(from, to) => {
                let refresh = out.page(from).attrs("meta[http-equiv=refresh]", "content");
                out.expect(&format!("alias {from}"), &refresh, &vec![format!("0; url={to}")]);
            }
            Self::Sitemap(paths) => out.expect("sitemap", &out.sitemap(), paths),
            Self::Entries(bound) => bound.check("sitemap entries", out.sitemap().len()),
            Self::Robots(text) => {
                let found = String::from_utf8_lossy(&out.served("/robots.txt").bytes).into_owned();
                assert!(found.contains(text.as_str()), "robots.txt does not hold {text:?}:\n{found}");
            }
        }
    }
}

impl Fact {
    fn listed(route: &str, tokens: &[Token]) -> Result<Self, Error> {
        match tokens.split_first() {
            Some((Token::Word(verb), rest)) if verb == "posts" => {
                Ok(Self::Posts(route.to_owned(), Token::texts(rest)?))
            }
            Some((Token::Word(verb), rest)) if verb == "years" => {
                Ok(Self::Years(route.to_owned(), Token::texts(rest)?))
            }
            _ => Err(Error::Unknown { family: "listing" }),
        }
    }
}
