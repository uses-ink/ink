use model::Problem;
use model::math::{Part, Slant};
use smol_str::SmolStr;

use super::{Piece, Typst, Voice};
use crate::fence::Frac;
use crate::letters::{self, Scripts};
use crate::reader::{Found, Reader as _, Refusal};

/// How tightly the language's operators hold, loosest first.
const FRACTION: u8 = 1;
pub const SCRIPT: u8 = 2;
const FACTORIAL: u8 = 3;

impl Typst<'_> {
    /// A part with the operators after it that hold it at least as tightly as `least`; `chain` are the scripts that
    /// belong to the part this one is a script of.
    pub(super) fn expression(&mut self, least: u8, voice: Voice, chain: &str) -> Found<Piece> {
        let before = std::mem::take(&mut self.held);
        let piece = self.deeper(|reader| {
            Self::ended(reader.ahead())?;
            let (mut piece, callable) = reader.operand(least, voice)?;
            if callable && SCRIPT >= least && reader.opens() {
                let bracketed = reader.delimited(voice)?;
                piece = Part::Row(vec![piece.part(), bracketed.part()]).into();
            }
            loop {
                let ahead = reader.ahead();
                let spaced = ahead.place() > reader.scan.at.place();
                let sign = ahead.byte();
                piece = match sign {
                    Some(b'^') if chain.contains('^') => break,
                    Some(b'_') if chain.contains('_') => break,
                    Some(b'/') if FRACTION >= least => {
                        Self::ended(ahead)?;
                        reader.scan.at = ahead;
                        reader.scan.at.take(1);
                        reader.skip();
                        let under = reader.expression(FRACTION + 1, voice, "")?.bare();
                        Frac::PLAIN.part(piece.bare(), under).into()
                    }
                    Some(b'^' | b'_') if SCRIPT >= least => {
                        reader.scan.at = ahead;
                        reader.scripts(piece, 0, voice)?
                    }
                    Some(b'\'') if !spaced && SCRIPT >= least => {
                        let primes = reader.scan.at.run(|letter| letter == '\'').len();
                        if reader.ahead().letter().is_some_and(|mark| chain.contains(mark)) {
                            Part::Row(vec![piece.part(), letters::primes(primes)]).into()
                        } else {
                            reader.scripts(piece, primes, voice)?
                        }
                    }
                    Some(b'!') if !spaced && FACTORIAL >= least && ahead.second() != Some(b'=') => {
                        reader.scan.at.take(1);
                        Part::Row(vec![piece.part(), Part::Name(SmolStr::new_static("!"), Slant::Usual)]).into()
                    }
                    _ => break,
                };
                reader.held += 1;
                if reader.held > reader.most {
                    return Err(Refusal::of(reader.scan.at.last(), Problem::MathBig));
                }
            }
            Ok(piece)
        });
        self.held = self.held.max(before);
        piece
    }

    /// The part with one script on each side, whichever comes first.
    fn scripts(&mut self, piece: Piece, primes: usize, voice: Voice) -> Found<Piece> {
        let place = piece.place;
        let mut scripts = Scripts { primes, ..Scripts::new(piece.part(), place) };
        loop {
            let ahead = self.ahead();
            let (low, high) = (scripts.low.is_none(), scripts.high.is_none());
            let (side, chain) = match ahead.byte() {
                Some(b'_') if low => (&mut scripts.low, if high { "^" } else { "" }),
                Some(b'^') if high => (&mut scripts.high, if low { "_" } else { "" }),
                _ => break,
            };
            self.scan.at = ahead;
            self.scan.at.take(1);
            self.skip();
            *side = Some(self.expression(SCRIPT, voice, chain)?.bare());
        }
        Ok(scripts.part().into())
    }
}
