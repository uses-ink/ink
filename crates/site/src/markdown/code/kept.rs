#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::sync::Arc;

use model::{Hash, Near, Piece, Token};
use store::{Encoders, Feed, Recipe, Shelf, Store};
use strum::VariantArray as _;

use super::cut::Cut;
use super::{ALSO, Code, NAMES};

/// Where the code of files is kept once it is cut, for grammars take longer to get ready than most sites to build.
pub trait Cuts: Sync {
    /// What was kept for a file whose code is all this.
    fn find(&self, all: Hash) -> Option<Arc<[u8]>>;

    /// Keeps that.
    fn keep(&self, all: Hash, cuts: Vec<u8>);
}

/// The code of one file, by the hash of all of it: a file is one object, however much code it has. A change to the words
/// around finds it, and one to any of the code cuts all of it again.
struct Cutting(Hash);

/// The code of the file being read.
pub struct Codes<'a> {
    kept: &'a dyn Cuts,
    all: Option<Hash>,
    /// What was found.
    old: BTreeMap<Hash, Vec<Part>>,
    /// What the file has now.
    now: BTreeMap<Hash, Vec<Part>>,
    /// Whether something was cut that was not found.
    new: bool,
}

/// How many bytes are one thing, and what.
type Part = (Option<Token>, u32);

impl Code {
    /// What cuts it.
    pub const ENCODERS: Encoders = Encoders { crates: &["syntect", "two-face"], locked: "c6233a9a62cab481" };
}

impl Recipe for Cutting {
    const KIND: &'static str = "code";
    const FORMAT: u32 = 2;

    fn encoders(&self) -> Encoders {
        Code::ENCODERS
    }

    fn feed(&self, feed: &mut Feed) {
        feed.bytes(self.0.as_bytes()).number(Cut::LONGEST as u64);
        for (name, token) in NAMES {
            feed.text(name).bytes(&[Codes::number(Some(token))]);
        }
        for (also, name) in ALSO {
            feed.text(also).text(name);
        }
    }
}

impl<S: Store> Cuts for Shelf<S> {
    fn find(&self, all: Hash) -> Option<Arc<[u8]>> {
        Self::find(self, &Cutting(all))
    }

    fn keep(&self, all: Hash, cuts: Vec<u8>) {
        Self::keep(self, &Cutting(all), cuts);
    }
}

impl<'a> Codes<'a> {
    /// A file that is about to be read, whose code is `all` this.
    pub fn new(kept: &'a dyn Cuts, all: Option<Hash>) -> Self {
        let old = all.and_then(|all| kept.find(all)).and_then(|cuts| Self::parsed(&cuts)).unwrap_or_default();
        Self { kept, all, old, now: BTreeMap::new(), new: false }
    }

    /// The parts of `text`, as [`Code::read`] has them.
    ///
    /// # Errors
    /// The same.
    pub fn read(&mut self, lang: &str, text: &str) -> Result<Vec<Piece>, Near> {
        let hash = Hash::digest(&(lang, text));
        // The same code may stand in a file twice.
        if let Some(pieces) = self.now.get(&hash).and_then(|parts| Self::pieces(parts, text)) {
            return Ok(pieces);
        }
        if let Some((pieces, parts)) =
            self.old.remove(&hash).and_then(|parts| Some((Self::pieces(&parts, text)?, parts)))
        {
            self.now.insert(hash, parts);
            return Ok(pieces);
        }
        let pieces = Code::read(lang, text)?;
        let parts = pieces.iter().map(|piece| Some((piece.token, u32::try_from(piece.text.len()).ok()?)));
        if let Some(parts) = parts.collect::<Option<Vec<_>>>() {
            self.now.insert(hash, parts);
            self.new = true;
        }
        Ok(pieces)
    }

    /// Keeps what the file has, if that was not kept.
    pub fn finish(self) {
        if let Some(all) = self.all.filter(|_| self.new) {
            self.kept.keep(all, Self::written(&self.now));
        }
    }

    /// What a token is written as: 0 for none.
    fn number(token: Option<Token>) -> u8 {
        let at = token.and_then(|token| Token::VARIANTS.iter().position(|known| *known == token));
        at.and_then(|at| u8::try_from(at + 1).ok()).unwrap_or_default()
    }

    /// Each hash, how many parts there are, and for each part its token and its length.
    fn written(cuts: &BTreeMap<Hash, Vec<Part>>) -> Vec<u8> {
        let mut out = Vec::new();
        for (hash, parts) in cuts {
            out.extend(hash.as_bytes());
            out.extend(u32::try_from(parts.len()).unwrap_or_default().to_le_bytes());
            for (token, len) in parts {
                out.push(Self::number(*token));
                out.extend(len.to_le_bytes());
            }
        }
        out
    }

    /// The same read back; `None` when it is something else.
    fn parsed(mut from: &[u8]) -> Option<BTreeMap<Hash, Vec<Part>>> {
        fn next<const N: usize>(from: &mut &[u8]) -> Option<[u8; N]> {
            let (first, rest) = from.split_first_chunk::<N>()?;
            *from = rest;
            Some(*first)
        }
        let mut cuts = BTreeMap::new();
        while !from.is_empty() {
            let hash = Hash::from(next::<32>(&mut from)?);
            let parts = (0..u32::from_le_bytes(next(&mut from)?)).map(|_| {
                let [number] = next(&mut from)?;
                let token = match usize::from(number).checked_sub(1) {
                    Some(at) => Some(*Token::VARIANTS.get(at)?),
                    None => None,
                };
                Some((token, u32::from_le_bytes(next(&mut from)?)))
            });
            let parts = parts.collect::<Option<Vec<_>>>()?;
            cuts.insert(hash, parts);
        }
        Some(cuts)
    }

    /// The text in these parts; `None` when they are not of it.
    fn pieces(parts: &[Part], mut text: &str) -> Option<Vec<Piece>> {
        let mut pieces = Vec::with_capacity(parts.len());
        for (token, len) in parts {
            let (piece, rest) = text.split_at_checked(usize::try_from(*len).ok()?)?;
            pieces.push(Piece { token: *token, text: piece.to_owned() });
            text = rest;
        }
        text.is_empty().then_some(pieces)
    }
}
