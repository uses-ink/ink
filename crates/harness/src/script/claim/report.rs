use model::{Key, Origin, Severity};

use super::token::{Bound, Token};
use super::{Clause, Error};
use crate::law::Law;
use crate::outcome::Outcome;

/// What a `report:`, `origin <key>:` or `snapshot:` claim says.
#[derive(Debug, Clone, PartialEq)]
pub enum Fact {
    /// `clean`: no notes on any file.
    Clean,
    /// `lines = 3`: how many files it names.
    Lines(Bound),
    /// `warnings = 0`
    Warnings(Bound),
    /// `codes ink.md.html`: every note's code, in order.
    Codes(Vec<String>),
    /// `holds "text"`
    Holds(String),
    /// `origin look: file _ink.toml`: where a setting came from.
    Origin(Key, String),
    /// `snapshot: page /a/`
    Snapshot(Shot),
}

/// What a snapshot keeps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Shot {
    /// The report.
    Report,
    /// Every route with its kind.
    Routes,
    /// One page, a tag per line.
    Page(String),
    /// Any one file as text.
    File(String),
}

impl Clause for Fact {
    fn parse(subject: &[Token], tokens: &[Token]) -> Result<Option<Self>, Error> {
        use Token::{Text as T, Word as W};
        let words: Vec<&str> = subject.iter().filter_map(Token::word).collect();
        Ok(Some(match (words.as_slice(), tokens) {
            (["origin", key], _) => {
                let key = key.parse().map_err(|_| Error::expected("a key of _ink.toml", key))?;
                Self::Origin(key, Token::words(tokens)?.join(" "))
            }
            (["report"], [W(verb), rest @ ..]) => match (verb.as_str(), rest) {
                ("clean", []) => Self::Clean,
                ("lines", rest) => Self::Lines(Bound::parse(rest)?),
                ("warnings", rest) => Self::Warnings(Bound::parse(rest)?),
                ("codes", rest) => Self::Codes(Token::words(rest)?),
                ("holds", [T(text)]) => Self::Holds(text.clone()),
                _ => return Err(Error::Unknown { family: "report" }),
            },
            (["snapshot"], [W(what), rest @ ..]) => Self::Snapshot(match (what.as_str(), rest) {
                ("report", []) => Shot::Report,
                ("routes", []) => Shot::Routes,
                ("page", [W(route)]) => Shot::Page(route.clone()),
                ("file", [W(route)]) => Shot::File(route.clone()),
                _ => return Err(Error::Unknown { family: "snapshot" }),
            }),
            (["report" | "snapshot"], _) => return Err(Error::Unknown { family: "report" }),
            _ => return Ok(None),
        }))
    }

    fn apply<L: Law>(&self, out: &Outcome<L>) {
        let report = out.lines();
        match self {
            Self::Clean => out.expect("notes in the report", &report.diagnostics().count(), &0),
            Self::Lines(bound) => bound.check("report lines", report.files().len()),
            Self::Warnings(bound) => {
                let warnings = report.diagnostics().filter(|d| d.code().severity() == Severity::Warning);
                bound.check("warnings", warnings.count());
            }
            Self::Codes(codes) => {
                let found: Vec<String> = report.diagnostics().map(|d| d.code().to_string()).collect();
                out.expect("codes in the report", &found, codes);
            }
            Self::Holds(text) => {
                assert!(out.report().contains(text.as_str()), "the report does not hold {text:?}:\n{}", out.report());
            }
            Self::Origin(key, wanted) => {
                let found = out.origins().0.get(key).map(|origin| match origin {
                    Origin::Default => "default".to_owned(),
                    Origin::Host => "host".to_owned(),
                    Origin::File(path) => format!("file {path}"),
                    Origin::Front(path) => format!("front {path}"),
                });
                out.expect(&format!("origin of {key}"), &found, &Some(wanted.clone()));
            }
            Self::Snapshot(Shot::Report) => out.snapshot_report(),
            Self::Snapshot(Shot::Routes) => out.snapshot_routes(),
            Self::Snapshot(Shot::Page(route)) => out.snapshot_page(route),
            Self::Snapshot(Shot::File(route)) => out.snapshot_text(route),
        }
    }
}
