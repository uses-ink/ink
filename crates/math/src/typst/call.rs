use codex::{Def, ModifierSet, SYM};
use model::Flaw;
use model::math::{Part, Slant};
use unicode_ident::is_xid_start;

use super::function::{accented, one};
use super::table::{Function, NAMES, Named, accent, closing};
use super::{Held, Piece, Typst, Voice};
use crate::fence::Fence;
use crate::letters::{self, Font};
use crate::reader::{Found, Reader as _};
use crate::room;

/// A symbol of codex, by its name and the words after its dots. The first form of most is the plain one, and then no
/// other can fit a name without words better.
fn symbol(name: &str, modifiers: &str) -> Option<&'static str> {
    let mut found = SYM.get(name)?.def;
    let mut rest = modifiers;
    while let Def::Module(module) = found {
        let (inner, more) = rest.split_once('.').unwrap_or((rest, ""));
        found = module.get(inner)?.def;
        rest = more;
    }
    let Def::Symbol(symbol) = found else { return None };
    if rest.is_empty()
        && let Some((words, text, _)) = symbol.variants().next()
        && words.is_empty()
    {
        return Some(text);
    }
    symbol.get(ModifierSet::from_raw_dotted(rest)).map(|(text, _)| text)
}

impl Typst<'_> {
    /// A name of two letters or more, called or not, and whether brackets after it belong to it.
    pub(super) fn named(&mut self, least: u8, voice: Voice) -> Found<(Piece, bool)> {
        let from = self.scan.at.place();
        let start = self.scan.at;
        let name = self.scan.at.take(self.scan.at.word());
        let dotted = self.scan.at;
        while self.scan.at.byte() == Some(b'.') && self.scan.at.rest().chars().nth(1).is_some_and(is_xid_start) {
            self.scan.at.take(1);
            self.scan.at.take(self.scan.at.word());
        }
        let length = self.scan.at.place() - dotted.place();
        let modifiers = dotted.rest().get(1..length).unwrap_or_default();
        let called = self.scan.at.byte() == Some(b'(') && least <= 2;
        if modifiers.is_empty()
            && let Some(named) = NAMES.get(name)
        {
            let piece = match named {
                Named::Function(function) if called => return Ok((self.call(function, voice)?, false)),
                Named::Function(_) => match symbol(name, "") {
                    Some(text) => Self::symbol(text, voice),
                    None => return Err(self.wrong(from, Flaw::Bracket)),
                },
                Named::Operator(text, place) => {
                    let text = letters::styled(text, voice);
                    Piece { held: Held::Part(Part::Name(text, Slant::Function)), place }
                }
                Named::Room(ems) => room::ems(ems).into(),
                Named::Differential(letter) => {
                    let letter = Part::Name(letters::styled(letter, voice), Slant::Upright);
                    Part::Row(vec![room::ems(room::THIN), letter]).into()
                }
            };
            return Ok((piece, true));
        }
        let typed = start.rest().get(..self.scan.at.place() - from).unwrap_or(name);
        let text = symbol(name, modifiers).ok_or_else(|| self.unknown(from, typed))?;
        if called {
            if let Some(accent) = accent(text) {
                let [of] = self.given(voice, voice)?.exactly()?;
                return Ok((accented(of, accent).into(), false));
            }
            let mut signs = text.chars();
            if let (Some(open), None) = (signs.next(), signs.next())
                && let Some(close) = closing(open)
            {
                let [of] = self.given(voice, voice)?.exactly()?;
                return Ok((Fence::new(one(open), one(close)).around(vec![of]).into(), false));
            }
        }
        Ok((Self::symbol(text, voice), true))
    }

    /// A function, its brackets ahead.
    fn call(&mut self, function: Function, voice: Voice) -> Found<Piece> {
        let (variant, bold, italic) = match voice {
            Some(Font::Chosen { variant, bold, italic }) => (variant, bold, italic),
            _ => (None, false, None),
        };
        let inner = match function {
            Function::Variant(variant) => Some(Font::Chosen { variant: Some(variant), bold, italic }),
            Function::Bold => Some(Font::Chosen { variant, bold: true, italic }),
            Function::Italic(leans) => Some(Font::Chosen { variant, bold, italic: Some(leans) }),
            _ => voice,
        };
        let first = if matches!(function, Function::Class) { None } else { inner };
        self.given(first, inner)?.apply(function)
    }
}
