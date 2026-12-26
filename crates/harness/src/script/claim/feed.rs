use model::Either;
use strum::VariantArray as _;

use super::token::{Bound, Token};
use super::{Clause, Error};
use crate::law::Law;
use crate::outcome::{Item, Outcome};

/// What a `feed:` or `item "<title>":` claim says.
#[derive(Debug, Clone, PartialEq)]
pub enum Fact {
    /// `"A", "B"`: every item's title, in order.
    Titles(Vec<String>),
    /// `count = 3`
    Count(Bound),
    /// `link "https://…"`: one field of the item with this title.
    Item(String, Field, String),
}

/// A field of a feed item a claim names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::Display, strum::EnumString, strum::VariantArray)]
#[strum(serialize_all = "lowercase")]
pub enum Field {
    /// What it is to a reader, for good.
    Id,
    /// The address it links to.
    Link,
    /// When it was published.
    Published,
    /// Its summary.
    Summary,
    /// A part of its content.
    Holds,
}

impl Clause for Fact {
    fn parse(subject: &[Token], tokens: &[Token]) -> Result<Option<Self>, Error> {
        use Token::{Selector as S, Text as T, Word as W};
        Ok(Some(match (subject, tokens) {
            ([W(head)], [W(verb), rest @ ..]) if head == "feed" && verb == "count" => Self::Count(Bound::parse(rest)?),
            ([W(head)], _) if head == "feed" => Self::Titles(Token::texts(tokens)?),
            ([W(head), T(title)], [W(field), T(value) | S(value)]) if head == "item" => {
                let field = field.parse().map_err(|_| Error::expected(Either(Field::VARIANTS), field))?;
                Self::Item(title.clone(), field, value.clone())
            }
            ([W(head), ..], _) if head == "item" => return Err(Error::Unknown { family: "item" }),
            _ => return Ok(None),
        }))
    }

    fn apply<L: Law>(&self, out: &Outcome<L>) {
        let items = out.feed();
        match self {
            Self::Titles(titles) => {
                out.expect("feed titles", &items.into_iter().map(|i| i.title).collect::<Vec<_>>(), titles);
            }
            Self::Count(bound) => bound.check("feed items", items.len()),
            Self::Item(title, field, value) => {
                let item = items.into_iter().find(|i| &i.title == title);
                let Item { id, link, published, summary, content, .. } =
                    item.unwrap_or_else(|| panic!("no feed item {title:?}"));
                let found = match field {
                    Field::Id => id,
                    Field::Link => link,
                    Field::Published => published,
                    Field::Summary => summary,
                    Field::Holds => {
                        assert!(content.contains(value.as_str()), "item {title:?} does not hold {value:?}:\n{content}");
                        return;
                    }
                };
                out.expect(&format!("item {title:?} {field}"), &found, value);
            }
        }
    }
}
