use std::iter::Peekable;

use proc_macro2::TokenTree;
use proc_macro2::token_stream::IntoIter;

use super::Rule;
use super::sheet::{Declaration, Sheet};
use crate::repo::Repo;

/// Every size, gap, line and time in a sheet is a step of `look::scale`: one typed by hand is one more that nothing else
/// on the page has.
pub struct Scale;

impl Scale {
    /// The properties whose lengths and times are steps, with all that begin with one of them, as `margin-top` does.
    const HELD: [&str; 12] = [
        "font",
        "line-height",
        "margin",
        "padding",
        "gap",
        "row-gap",
        "column-gap",
        "border",
        "outline",
        "min-height",
        "transition",
        "animation",
    ];
    /// Those that take a step without a unit, where any other number is as much a stray as `13px`.
    const BARE: [&str; 2] = ["line-height", "font-weight"];
    /// Units of the letters around: such a length grows with them, and is no size of its own.
    const LETTERS: [&str; 3] = ["em", "ch", "lh"];
    /// The others, which are sizes and times of their own.
    const OWN: [&str; 6] = ["rem", "px", "ms", "s", "vw", "vh"];
    /// The weight of a text, which every font has.
    const NORMAL: &str = "400";

    fn unit(word: &str) -> bool {
        Self::LETTERS.contains(&word) || Self::OWN.contains(&word)
    }

    fn held(name: &str) -> bool {
        let is = |held: &str| name.strip_prefix(held).is_some_and(|rest| rest.is_empty() || rest.starts_with('-'));
        Self::HELD.iter().any(|held| is(held))
    }
}

/// The declarations of a file that are off the scale: the line each is on, and what is wrong.
#[derive(Default)]
struct Strays(Vec<(usize, String)>);

impl Strays {
    fn value(&mut self, name: &str, mut value: Peekable<IntoIter>) {
        while let Some(token) = value.next() {
            match token {
                TokenTree::Literal(number) => {
                    let text = number.to_string();
                    let unit = text.trim_start_matches(|letter: char| letter.is_ascii_digit() || letter == '.');
                    // Rust does not read `1.25em`, so a sheet may have `1.25 em`.
                    let unit = match value.peek() {
                        Some(TokenTree::Ident(word)) if unit.is_empty() && Scale::unit(&word.to_string()) => {
                            word.to_string()
                        }
                        _ => unit.to_owned(),
                    };
                    let stray = if unit.is_empty() {
                        Scale::BARE.contains(&name) && ![Scale::NORMAL, "0"].contains(&text.as_str())
                    } else {
                        !unit.starts_with('"') && !Scale::LETTERS.contains(&unit.as_str())
                    };
                    if stray {
                        self.0.push((number.span().start().line, format!("{name}: {text} is no step of the scale")));
                    }
                }
                TokenTree::Ident(word) if word == "cubic" => {
                    self.0.push((word.span().start().line, format!("{name}: a curve of its own in place of --ease")));
                }
                // A step is a path in brackets and holds no number, `calc()` may.
                TokenTree::Group(group) => self.value(name, group.stream().into_iter().peekable()),
                _ => {}
            }
        }
    }
}

impl Rule for Scale {
    const NAME: &'static str = "scale";

    fn breaches(repo: &Repo) -> Vec<(String, String)> {
        let ours = |name: &str| name.starts_with("crates/");
        let read = |(name, source): (&str, &syn::Result<syn::File>)| {
            let mut strays = Strays::default();
            // A file that does not parse is for `names` to tell.
            let sheet = source.as_ref().map(Sheet::of).unwrap_or_default();
            for Declaration { name, value } in sheet.0.into_iter().filter(|declaration| Scale::held(&declaration.name))
            {
                strays.value(&name, value.into_iter().peekable());
            }
            strays.0.into_iter().map(|(line, says)| (format!("{name}:{line}"), says)).collect::<Vec<_>>()
        };
        repo.sources().filter(|(name, _)| ours(name)).flat_map(read).collect()
    }
}
