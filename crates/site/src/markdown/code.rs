mod cut;
mod kept;
mod session;
#[cfg(test)]
mod tests;

use std::sync::LazyLock;

use model::{Near, Piece, Token};
use syntect::parsing::{Scope, ScopeStack, SyntaxReference, SyntaxSet};
use syntect::util::LinesWithEndings;

use cut::Cut;
pub use kept::{Codes, Cuts};
use session::Session;

/// Code cut into its parts by the grammars of Sublime Text and bat.
pub struct Code;

static GRAMMARS: LazyLock<SyntaxSet> = LazyLock::new(two_face::syntax::extra_newlines);

/// What the names grammars give to parts of code mean here. For each part the innermost name that is listed,
/// or starts with one that is, decides.
const NAMES: [(&str, Token); 29] = [
    ("comment", Token::Comment),
    ("string", Token::String),
    ("constant", Token::Constant),
    ("keyword", Token::Keyword),
    ("storage", Token::Keyword),
    ("variable.language", Token::Keyword),
    ("variable.parameter.option", Token::Constant),
    ("meta.group.expansion.parameter", Token::Constant),
    ("entity.name.tag", Token::Keyword),
    ("entity.name.function", Token::Function),
    ("support.function", Token::Function),
    ("support.macro", Token::Function),
    ("variable.function", Token::Function),
    ("entity.name", Token::Type),
    ("entity.other.inherited-class", Token::Type),
    ("entity.other.attribute-name", Token::Function),
    ("entity.other.pseudo", Token::Function),
    ("entity.name.section", Token::Keyword),
    ("support.type", Token::Type),
    ("support.class", Token::Type),
    ("support.constant", Token::Constant),
    ("markup.inserted", Token::Inserted),
    ("markup.deleted", Token::Deleted),
    ("markup.heading", Token::Keyword),
    ("markup.raw", Token::String),
    ("markup.underline.link", Token::String),
    ("meta.annotation", Token::Function),
    ("meta.diff", Token::Comment),
    ("meta.separator", Token::Comment),
];

static SCOPES: LazyLock<Vec<(Scope, Token)>> =
    LazyLock::new(|| NAMES.iter().filter_map(|(name, token)| Some((Scope::new(name).ok()?, *token))).collect());

/// A key of JSON, which its grammar calls text like any other: it has the colour keys have in TOML and YAML.
static KEY: LazyLock<Option<Scope>> = LazyLock::new(|| Scope::new("meta.mapping.key.json").ok());

/// Names writers give that no grammar goes by.
const ALSO: [(&str, &str); 36] = [
    ("jsx", "tsx"),
    ("node", "js"),
    ("nodejs", "js"),
    ("mjs", "js"),
    ("cjs", "js"),
    ("jsonc", "json"),
    ("json5", "json"),
    ("text", "txt"),
    ("plain", "txt"),
    ("plaintext", "txt"),
    ("none", "txt"),
    ("raw", "txt"),
    ("output", "txt"),
    ("csharp", "cs"),
    ("golang", "go"),
    ("python3", "py"),
    ("objc", "objective-c"),
    ("objectivec", "objective-c"),
    ("docker", "dockerfile"),
    ("vimscript", "vim"),
    ("apache", "apache conf"),
    ("apacheconf", "apache conf"),
    ("batch", "bat"),
    ("mysql", "sql"),
    ("postgresql", "sql"),
    ("psql", "sql"),
    ("plsql", "sql"),
    ("tsql", "sql"),
    ("sqlite", "sql"),
    ("console", SHELL),
    ("terminal", SHELL),
    ("ksh", SHELL),
    ("shell", SHELL),
    ("shellsession", SHELL),
    ("shell-session", SHELL),
    ("sh-session", SHELL),
];

/// What commands are written in.
const SHELL: &str = "sh";

impl Code {
    /// What a block costs at least, in bytes: finding its language takes as long as reading this much.
    pub const LEAST: usize = 64;

    /// The parts of `text`, which is written in `lang`.
    ///
    /// # Errors
    /// The language that was probably meant, when there is no grammar for this one.
    pub fn read(lang: &str, text: &str) -> Result<Vec<Piece>, Near> {
        let grammar = Self::grammar(lang).ok_or_else(|| Self::near(lang))?;
        let mut cut = Cut::new(grammar);
        if Self::grammar(SHELL).is_some_and(|shell| shell.scope == grammar.scope) && Session::is(text) {
            Session::read(text, &mut cut);
        } else {
            LinesWithEndings::from(text).for_each(|line| cut.line(line));
        }
        Ok(cut.pieces)
    }

    fn token(stack: &ScopeStack) -> Option<Token> {
        let named = |scope: &Scope| {
            let within = SCOPES.iter().filter(|(name, _)| name.is_prefix_of(*scope));
            within.max_by_key(|(name, _)| name.len()).map(|(_, token)| *token)
        };
        if KEY.is_some_and(|key| stack.as_slice().contains(&key)) {
            return Some(Token::Keyword);
        }
        stack.as_slice().iter().rev().find_map(named)
    }

    fn grammar(lang: &str) -> Option<&'static SyntaxReference> {
        let name = ALSO.iter().find(|(also, _)| also.eq_ignore_ascii_case(lang)).map_or(lang, |(_, name)| name);
        GRAMMARS.find_syntax_by_token(name)
    }

    fn near(lang: &str) -> Near {
        let grammars = GRAMMARS.syntaxes().iter().filter(|grammar| !grammar.hidden);
        let names = grammars.flat_map(|grammar| std::iter::once(&grammar.name).chain(&grammar.file_extensions));
        Near::of(lang, names.map(|name| name.to_lowercase()))
    }
}
