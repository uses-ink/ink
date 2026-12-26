use proc_macro2::{TokenStream, TokenTree};

use super::Rule;
use crate::repo::Repo;

/// What is known of a program whose folders ink takes over is said in one file, `crates/import/src/engine/NAME.rs`. No other code
/// asks which program one is: it asks that value, so a program more is a file more.
pub struct Program;

impl Program {
    const HOME: &'static str = "crates/import/src/engine";

    /// Whether these tokens name one of the programs, all of them, or give `Engine` something to do.
    fn asks(tokens: TokenStream, programs: &[&str]) -> bool {
        let tokens: Vec<TokenTree> = tokens.into_iter().collect();
        let word = |at: usize| tokens.get(at).map(ToString::to_string).unwrap_or_default();
        (0..tokens.len()).any(|at| match tokens.get(at) {
            Some(TokenTree::Group(group)) => Self::asks(group.stream(), programs),
            Some(TokenTree::Ident(name)) if name == "Engine" => {
                let after = word(at + 3).to_lowercase();
                let path = word(at + 1) == ":" && word(at + 2) == ":";
                let own = at.checked_sub(1).is_some_and(|before| matches!(word(before).as_str(), "impl" | "for"));
                own || path && (after == "*" || after.starts_with('{') || programs.contains(&after.as_str()))
            }
            _ => false,
        })
    }
}

impl Rule for Program {
    const NAME: &'static str = "program";

    fn breaches(repo: &Repo) -> Vec<(String, String)> {
        let files = || repo.ending(".rs").filter(|(name, _)| name.starts_with("crates/"));
        let programs: Vec<&str> = files()
            .filter_map(|(name, _)| name.strip_prefix(Self::HOME)?.strip_prefix('/')?.strip_suffix(".rs"))
            .collect();
        let ours = |name: &str| !name.starts_with(Self::HOME) && !name.contains("/tests");
        let asks = |source: &str| source.parse().is_ok_and(|tokens| Self::asks(tokens, &programs));
        let found = files().filter(|(name, source)| ours(name) && asks(source));
        let says = format!("asks which program a folder is for: say what differs in {}/", Self::HOME);
        found.map(|(name, _)| (name.to_owned(), says.clone())).collect()
    }
}
