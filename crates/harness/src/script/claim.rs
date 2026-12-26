mod error;
pub mod feed;
pub mod file;
mod listing;
pub mod page;
mod picture;
mod report;
mod route;
mod token;

pub use error::Error;
pub use token::Token;

use crate::law::Law;
use crate::outcome::Outcome;

/// One family of claims: how its lines read and what they check.
pub trait Clause: Sized {
    /// Reads a claim about `subject`; `Ok(None)` when the subject belongs to another family.
    ///
    /// # Errors
    /// When the subject is this family's and the rest is no claim of it.
    fn parse(subject: &[Token], tokens: &[Token]) -> Result<Option<Self>, Error>;

    /// Checks the claim against a build.
    ///
    /// # Panics
    /// When it does not hold.
    fn apply<L: Law>(&self, out: &Outcome<L>);
}

macro_rules! claims {
    ($($(#[$doc:meta])* $name:ident($fact:ty)),+ $(,)?) => {
        /// One `@check` line: a subject, a colon, and what must hold of it. `docs/work/testing/cases.md`
        /// lists every form.
        #[derive(Debug, Clone, PartialEq)]
        pub enum Claim {
            $($(#[$doc])* $name($fact),)+
            /// The build stops with this code; checked by the script, which has no build to show then.
            Fails(String),
        }

        impl Claim {
            fn of(subject: &[Token], tokens: &[Token]) -> Result<Self, Error> {
                $(if let Some(fact) = <$fact as Clause>::parse(subject, tokens)? {
                    return Ok(Self::$name(fact));
                })+
                Err(Error::expected("a subject such as page, file or route", subject))
            }

            /// Checks the claim against a build.
            ///
            /// # Panics
            /// When it does not hold.
            pub fn apply<L: Law>(&self, out: &Outcome<L>) {
                match self {
                    $(Self::$name(fact) => fact.apply(out),)+
                    Self::Fails(code) => panic!("the build succeeded, it should stop with {code}"),
                }
            }
        }
    };
}

claims! {
    /// What became of one file of the folder.
    File(file::Fact),
    /// What one page shows.
    Page(page::Fact),
    /// What is served where.
    Route(route::Fact),
    /// What the feed holds.
    Feed(feed::Fact),
    /// What the site lists: menu, posts, neighbours, aliases, sitemap.
    Listing(listing::Fact),
    /// How a picture is shown and copied.
    Picture(picture::Fact),
    /// What the build says of itself.
    Report(report::Fact),
}

impl Claim {
    /// Reads a line; blank lines and `#` comments are no claim.
    ///
    /// # Errors
    /// What is wrong with the line, for the script to report with its line number.
    pub fn parse(line: &str) -> Result<Option<Self>, Error> {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            return Ok(None);
        }
        let (subject, rest) = Self::split(line).ok_or_else(|| Error::Subject { line: line.to_owned() })?;
        let (subject, tokens) = (Token::split(subject)?, Token::split(rest)?);
        if matches!(subject.as_slice(), [Token::Word(head)] if head == "build") {
            return match tokens.as_slice() {
                [Token::Word(verb), Token::Word(code)] if verb == "fails" => Ok(Some(Self::Fails(code.clone()))),
                _ => Err(Error::Unknown { family: "build" }),
            };
        }
        Self::of(&subject, &tokens).map(Some)
    }

    /// The subject and the rest, split at the first colon that ends a word outside quotes.
    fn split(line: &str) -> Option<(&str, &str)> {
        let mut open = None;
        for (at, c) in line.char_indices() {
            match (open, c) {
                (None, '"' | '`') => open = Some(c),
                (Some(quote), c) if c == quote => open = None,
                (None, ':') => {
                    let rest = line.get(at + 1..)?;
                    if rest.is_empty() || rest.starts_with(' ') {
                        return Some((line.get(..at)?, rest));
                    }
                }
                _ => {}
            }
        }
        None
    }
}
