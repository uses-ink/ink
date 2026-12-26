use std::ops::Range;

use model::Key;

use super::draft;

/// How front matter is typed, which its fence says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fence {
    /// `---`, around YAML.
    Yaml,
    /// `+++`, around TOML.
    Toml,
}

/// A text cut in two at the fence that closes its front matter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cut<'a> {
    /// How it is typed.
    pub fence: Fence,
    /// What is between the fences.
    pub inside: &'a str,
    /// The text after them.
    pub body: &'a str,
    /// The line of the fence that opens it, counted from 1.
    pub opens: usize,
    /// The line that text starts on.
    pub line: usize,
}

/// Front matter that is not between two fences.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    /// The fence that opens it and is never closed; `None` when it opens in a way of other programs, like JSON.
    pub fence: Option<Fence>,
    /// The line it opens on, counted from 1.
    pub line: usize,
    /// The bytes of that line that open it.
    pub columns: Range<usize>,
}

impl Fence {
    const ALL: [Self; 2] = [Self::Yaml, Self::Toml];

    /// The line that opens and closes it.
    #[must_use]
    pub fn text(self) -> &'static str {
        match self {
            Self::Yaml => "---",
            Self::Toml => "+++",
        }
    }
}

/// The lines under what may be a fence and may be a line that is drawn.
#[derive(Clone, Copy)]
struct Under<'a> {
    text: &'a str,
    /// Whether what is above them is all that the first line of the file holds.
    top: bool,
}

impl<'a> Under<'a> {
    /// Whether they say something of the file: the first of them has a key, whatever that is, or any has one of ink's
    /// or a word for a draft.
    fn speak(self) -> bool {
        let first = self.text.lines().next().filter(|_| self.top);
        first.and_then(Self::pair).is_some() || self.text.lines().any(Self::known)
    }

    /// A key and its value, be they typed as YAML, as TOML or in a mix of them.
    fn pair(line: &'a str) -> Option<(&'a str, &'a str)> {
        let (name, value) = line.split_once([':', '='])?;
        let name = name.trim_matches(|c: char| c.is_whitespace() || matches!(c, '{' | '"' | '\''));
        let word = name.starts_with(char::is_alphabetic)
            && name.chars().all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | '.'));
        // `https://` is no key.
        (word && !value.starts_with("//")).then_some((name, value))
    }

    fn known(line: &'a str) -> bool {
        // `draft true`, where the colon was forgotten.
        let spaced = || line.trim().split_once(char::is_whitespace).filter(|(_, value)| draft::answer(value).is_some());
        let Some((name, value)) = Self::pair(line).or_else(spaced) else { return false };
        draft::named(name, value) || Key::WRITING.iter().any(|key| key.to_string().eq_ignore_ascii_case(name))
    }

    /// Up to the line that closes them, or else to the first blank one.
    fn block(self, fence: Fence) -> Self {
        let ends = |line: &&str| line.starts_with(fence.text()) || line.trim().is_empty();
        let len = self.text.split_inclusive('\n').take_while(|line| !ends(line)).map(str::len).sum();
        Self { text: self.text.get(..len).unwrap_or_default(), ..self }
    }
}

impl<'a> Cut<'a> {
    /// Cuts a text; `None` when it has no front matter. Two fences around it are front matter when the first is all
    /// that the first line holds. Any other may be a line that is drawn, and is one unless what is under it says
    /// something of the file.
    ///
    /// # Errors
    /// Front matter that is never closed, or that opens as ink does not have it.
    #[must_use]
    pub fn of(text: &'a str) -> Option<Result<Self, Open>> {
        // White space, and what editors leave that has no width.
        let unseen = |c: char| c.is_whitespace() || matches!(c, '\u{200b}'..='\u{200d}' | '\u{2060}' | '\u{feff}');
        let mut lines = text.split_inclusive('\n');
        let (mut start, mut opens) = (0, 1);
        let opening = loop {
            let line = lines.next()?;
            start += line.len();
            if !line.trim_matches(unseen).is_empty() {
                break line.trim_end_matches(unseen);
            }
            opens += 1;
        };
        let bare = opening.trim_start_matches(unseen);
        let columns = opening.len() - bare.len()..opening.len();
        let top = opens == 1 && columns.start == 0;
        let under = Under { text: text.get(start..)?, top };
        let Some(fence) = Fence::ALL.into_iter().find(|fence| fence.text() == bare) else {
            let like = Fence::ALL.into_iter().find(|fence| bare.starts_with(fence.text()));
            let unlike = like.map_or_else(|| Self::json(bare, under.text), |fence| under.block(fence).speak());
            return unlike.then_some(Err(Open { fence: None, line: opens, columns }));
        };
        let mut end = start;
        let closing = lines.zip(opens + 1..).find_map(|(line, at)| {
            let closes = [opening, fence.text()].contains(&line.trim_end());
            if !closes {
                end += line.len();
            }
            closes.then_some((line.len(), at))
        });
        let inside = text.get(start..end)?;
        let speaks = || Under { text: inside, top }.speak();
        match closing {
            Some((len, at)) if top || speaks() => {
                Some(Ok(Self { fence, inside, body: text.get(end + len..)?, opens, line: at + 1 }))
            }
            None if speaks() => Some(Err(Open { fence: Some(fence), line: opens, columns })),
            _ => None,
        }
    }

    /// Whether a text is JSON from its first line on, as Hugo takes it: a brace, and a key in quotes.
    fn json(first: &str, rest: &str) -> bool {
        let Some(after) = first.strip_prefix('{').map(str::trim_start) else { return false };
        let after = if after.is_empty() { rest.trim_start() } else { after };
        let key = after.strip_prefix('"').and_then(|after| after.split_once('"'));
        key.is_some_and(|(_, after)| after.trim_start().starts_with(':'))
    }
}
