//! What stands after the fence that opens a block of code: its language, what it is called and the lines pointed at.

#[cfg(test)]
mod tests;

use std::ops::RangeInclusive;

use model::Highlight;
use winnow::ascii::{dec_uint, space0};
use winnow::combinator::{alt, delimited, separated};
use winnow::error::{ContextError, ErrMode};
use winnow::token::{one_of, take_till, take_while};
use winnow::{ModalResult, Parser};

/// The words after a fence, as far as ink reads them: `rust title="main.rs" {2,4-6}`. Other words, like the `ignore`
/// of `rust,ignore`, are left alone.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Fence {
    /// The language.
    pub lang: Option<String>,
    /// What the block is called.
    pub title: Option<String>,
    /// What stands between braces, when it starts like a number.
    pub marked: Option<String>,
}

/// One of the words after the language.
enum Word<'a> {
    Title(&'a str),
    Braces(&'a str),
    Other,
}

impl Fence {
    /// Reads the line after a fence.
    pub fn read(line: &str) -> Self {
        let mut rest = line.trim();
        // A block may have a title and no language.
        let named = rest.strip_prefix("title").is_none_or(|after| !after.trim_start().starts_with('='));
        let lang =
            named.then(|| Self::plain(&mut rest).ok()).flatten().filter(|lang| !lang.is_empty()).map(str::to_owned);
        let mut fence = Self { lang, ..Self::default() };
        loop {
            let _: ModalResult<&str> = take_while(0.., [' ', '\t', ',']).parse_next(&mut rest);
            match Self::word(&mut rest) {
                Ok(Word::Title(title)) => fence.title = Some(title.to_owned()).filter(|title| !title.is_empty()),
                Ok(Word::Braces(inside)) => {
                    let numbered = inside.trim_start().starts_with(|c: char| c.is_ascii_digit());
                    fence.marked = numbered.then(|| inside.trim().to_owned()).or(fence.marked);
                }
                Ok(Word::Other) if !rest.is_empty() => {}
                _ => return fence,
            }
        }
    }

    fn plain<'a>(input: &mut &'a str) -> ModalResult<&'a str> {
        take_till(0.., [' ', '\t', ',', '{']).parse_next(input)
    }

    fn word<'a>(input: &mut &'a str) -> ModalResult<Word<'a>> {
        alt((
            Self::title.map(Word::Title),
            delimited('{', take_till(0.., '}'), '}').map(Word::Braces),
            take_till(1.., [' ', '\t', ',']).map(|_| Word::Other),
        ))
        .parse_next(input)
    }

    /// `title="a"`, with either quote and with room around the `=`. Markdown has taken the backslashes off by now, so
    /// a quote that does not end a word is one of the title's.
    fn title<'a>(input: &mut &'a str) -> ModalResult<&'a str> {
        let (.., quote) = ("title", space0, '=', space0, one_of(['"', '\''])).parse_next(input)?;
        let ends = |after: &str| after.chars().next().is_none_or(|next| [' ', '\t', ',', '{'].contains(&next));
        let mut quotes = input.match_indices(quote).map(|(at, _)| at);
        let parts = quotes.find_map(|at| {
            let (title, after) = input.split_at_checked(at)?;
            let after = after.strip_prefix(quote)?;
            ends(after).then_some((title, after))
        });
        let (title, after) = parts.ok_or_else(|| ErrMode::Backtrack(ContextError::new()))?;
        *input = after;
        Ok(title)
    }

    /// The lines it points at in code of `lines` lines; `None` when one of them is not there or the braces do not read.
    pub fn highlight(&self, lines: usize) -> (Highlight, bool) {
        let Some(marked) = &self.marked else { return (Highlight::default(), true) };
        let Ok(ranges) = Self::ranges.parse(marked.as_str()) else { return (Highlight::default(), false) };
        let there = |range: &RangeInclusive<usize>| {
            *range.start() >= 1 && range.start() <= range.end() && *range.end() <= lines
        };
        let all = ranges.iter().all(there);
        (Highlight(ranges.into_iter().filter(there).collect()), all)
    }

    fn ranges(input: &mut &str) -> ModalResult<Vec<RangeInclusive<usize>>> {
        separated(1.., Self::range, (space0, ',', space0)).parse_next(input)
    }

    fn range(input: &mut &str) -> ModalResult<RangeInclusive<usize>> {
        let first: usize = dec_uint.parse_next(input)?;
        let last = winnow::combinator::opt(((space0, '-', space0), dec_uint::<_, usize, _>)).parse_next(input)?;
        Ok(first..=last.map_or(first, |(_, last)| last))
    }
}
