use model::{Change, Code, Either, Kind};
use strum::VariantArray as _;

use super::token::{Bound, Token};
use super::{Clause, Error};
use crate::law::Law;
use crate::outcome::Outcome;

/// A `file <path>:` claim.
#[derive(Debug, Clone, PartialEq)]
pub struct Fact {
    /// The file, by its path in the folder.
    pub path: String,
    /// What must hold of it.
    pub says: Says,
}

/// What a claim says of a file.
#[derive(Debug, Clone, PartialEq)]
pub enum Says {
    /// `post /hello/`, `picture /pics/a.png`, `home`, `section`, `draft`, `skipped`, `removed`…
    Fate(String),
    /// `kind post`: the kind of thing it was published as, wherever.
    Kind(Kind),
    /// `none`: the report has no line for it.
    None,
    /// `clean`: no notes.
    Clean,
    /// `ink.link.missing [line N] [cols A-B] ["subject holds"]`
    Has { code: Code, line: Option<usize>, cols: Option<(usize, usize)>, subject: Option<String> },
    /// `no ink.link.missing`
    Lacks(Code),
    /// `notes < 3`: how many notes.
    Notes(Bound),
    /// `codes ink.md.html, ink.link.missing`: every note's code, in order.
    Codes(Vec<Code>),
    /// `change new|changed|same|removed`
    Change(Change),
}

impl Clause for Fact {
    fn parse(subject: &[Token], tokens: &[Token]) -> Result<Option<Self>, Error> {
        let words: Vec<&str> = subject.iter().filter_map(Token::word).collect();
        let ["file", path] = words.as_slice() else { return Ok(None) };
        Ok(Some(Self { path: (*path).to_owned(), says: Says::parse(tokens)? }))
    }

    fn apply<L: Law>(&self, out: &Outcome<L>) {
        self.says.apply(out, &self.path);
    }
}

impl Says {
    fn parse(tokens: &[Token]) -> Result<Self, Error> {
        let code = |w: &str| w.parse::<Code>().map_err(|_| Error::expected("a code of docs/reference/codes.md", w));
        let first = tokens.first().and_then(Token::word).ok_or(Error::Unknown { family: "file" })?;
        let rest = tokens.get(1..).unwrap_or_default();
        Ok(match first {
            "none" if rest.is_empty() => Self::None,
            "clean" if rest.is_empty() => Self::Clean,
            "kind" => {
                let kind = Token::words(rest)?.join(" ");
                Self::Kind(kind.parse().map_err(|_| Error::expected("a kind of file, like post", &kind))?)
            }
            "no" => Self::Lacks(code(&Token::words(rest)?.join(""))?),
            "notes" => Self::Notes(Bound::parse(rest)?),
            "codes" => Self::Codes(Token::words(rest)?.iter().map(|w| code(w)).collect::<Result<_, _>>()?),
            "change" => {
                let how = Token::words(rest)?.join("");
                Self::Change(how.parse().map_err(|_| Error::expected(Either(Change::VARIANTS), &how))?)
            }
            w if w.starts_with("ink.") => {
                let (mut line, mut cols, mut subject) = (None, None, None);
                let mut at = rest.iter();
                while let Some(token) = at.next() {
                    match token {
                        Token::Word(w) if w == "line" => {
                            line = Some(Token::number(
                                at.next().and_then(Token::word).ok_or(Error::Unknown { family: "file" })?,
                            )?);
                        }
                        Token::Word(w) if w == "cols" => {
                            let span = at.next().and_then(Token::word).ok_or(Error::Unknown { family: "file" })?;
                            cols = Some(Token::pair(span, '-')?);
                        }
                        Token::Text(t) => subject = Some(t.clone()),
                        other => return Err(Error::expected("line N, cols A-B or a \"subject\"", other)),
                    }
                }
                Self::Has { code: code(w)?, line, cols, subject }
            }
            _ => Self::Fate(Token::words(tokens)?.join(" ")),
        })
    }

    fn apply<L: Law>(&self, out: &Outcome<L>, path: &str) {
        if matches!(self, Self::None) {
            return out.expect(&format!("{path}: its line"), &out.lines().find(path), &None);
        }
        let file = out.file(path);
        let notes = &out.lines().find(path).map(|f| f.diagnostics.clone()).unwrap_or_default();
        match self {
            Self::None => {}
            Self::Fate(words) => {
                let _ = file.is(words);
            }
            Self::Kind(kind) => {
                let found = out.lines().find(path).and_then(|file| file.fate.kind());
                out.expect(&format!("{path}: its kind"), &found, &Some(*kind));
            }
            Self::Clean => {
                let _ = file.clean();
            }
            Self::Lacks(code) => {
                let _ = file.lacks(*code);
            }
            Self::Change(change) => {
                let _ = file.change(*change);
            }
            Self::Notes(bound) => bound.check(&format!("{path}: notes"), notes.len()),
            Self::Codes(codes) => {
                out.expect(
                    &format!("{path}: codes"),
                    &notes.iter().map(model::Diagnostic::code).collect::<Vec<_>>(),
                    codes,
                );
            }
            Self::Has { code, line, cols, subject } => {
                let hit = notes.iter().any(|d| {
                    d.code() == *code
                        && line.is_none_or(|l| d.line == Some(l))
                        && cols.is_none_or(|(a, b)| d.columns == Some(a..b))
                        && subject.as_ref().is_none_or(|s| d.to_string().contains(s.as_str()))
                });
                if !hit {
                    let found: Vec<String> = notes
                        .iter()
                        .map(|d| format!("{} line {:?} cols {:?} {:?}", d.code(), d.line, d.columns, d.to_string()))
                        .collect();
                    let wanted = format!("{code} line {line:?} cols {cols:?} subject {subject:?}");
                    out.expect(&format!("{path}: a note"), &found, &vec![wanted]);
                }
            }
        }
    }
}
