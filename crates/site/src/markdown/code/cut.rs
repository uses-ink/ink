use model::{Piece, Token};
use syntect::easy::ScopeRegionIterator;
use syntect::parsing::{ParseState, ScopeStack, SyntaxReference};

use super::{Code, GRAMMARS};

/// Code being cut, line by line.
pub struct Cut {
    grammar: &'static SyntaxReference,
    state: ParseState,
    stack: ScopeStack,
    pub pieces: Vec<Piece>,
}

impl Cut {
    /// The longest line that is coloured, in bytes: a longer one is data, and slow to match.
    pub const LONGEST: usize = 2048;

    pub fn new(grammar: &'static SyntaxReference) -> Self {
        Self { grammar, state: ParseState::new(grammar), stack: ScopeStack::new(), pieces: Vec::new() }
    }

    /// Reads what comes next as if nothing came before it.
    pub fn afresh(&mut self) {
        self.state = ParseState::new(self.grammar);
        self.stack = ScopeStack::new();
    }

    /// The next line, by the grammar.
    pub fn line(&mut self, line: &str) {
        // A line a grammar gives up on is shown plain, like one that is too long.
        let parsed = (line.len() <= Self::LONGEST).then(|| self.state.parse_line(line, &GRAMMARS).ok()).flatten();
        for (text, op) in ScopeRegionIterator::new(&parsed.unwrap_or_default(), line) {
            // A grammar that closes what it did not open leaves the stack as it is.
            let _ = self.stack.apply(op);
            self.push(Code::token(&self.stack), text);
        }
    }

    /// Text that is known to be this. Space has no colour, so it joins whatever is before it.
    pub fn push(&mut self, token: Option<Token>, text: &str) {
        match self.pieces.last_mut() {
            _ if text.is_empty() => {}
            Some(last) if text.trim().is_empty() || last.token == token => last.text.push_str(text),
            _ => self.pieces.push(Piece { token, text: text.to_owned() }),
        }
    }
}
