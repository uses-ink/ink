use crate::body::Turn;

/// The folder it keeps its settings in, as a report names it.
pub const SETTINGS: &str = ".obsidian/";

/// Words marked as with a pen.
pub fn pen(words: &str) -> Turn {
    let whole = !words.is_empty() && words.trim() == words && !words.contains(['\n', '=']);
    if whole { Turn::Put(format!("**{words}**")) } else { Turn::Leave }
}
