use crate::style::Tone;
use crate::words::Line;

/// The little guy, as a terminal can draw him: a round head on legs, in one line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Guy {
    /// All is well.
    Glad,
    /// He says hello or goodbye.
    Waving,
    /// Something good just happened.
    Cheering,
    /// Something is not as it should be.
    Sorry,
    /// He is at work, his pencil in his hand.
    Writing,
    /// There is nothing to do yet, and his pencil lies beside him.
    Asleep,
    /// His work went wrong, and his pencil is in two.
    Stuck,
}

impl Guy {
    /// How tall he is.
    pub const TALL: usize = 4;

    /// How many lines he says: they start at his face, for above it is only his hair.
    pub const SAYS: usize = Self::TALL - 1;

    /// Himself from hair to foot, each line as wide as the others, and nothing of what he holds.
    #[must_use]
    pub fn drawn(self) -> [&'static str; Self::TALL] {
        let (face, feet) = match self {
            Self::Glad => (" │ •‿• │ ", "   ╯ ╰   "),
            Self::Waving => (" │ •‿• ├╯", "   ╯ ╰   "),
            Self::Cheering => ("╰┤ ^‿^ ├╯", "  ╶╯ ╰╴  "),
            Self::Sorry | Self::Stuck => (" │ •_• │ ", "   ╵ ╵   "),
            Self::Writing => (" │ •‿• ├─", "   ╯ ╰   "),
            Self::Asleep => (" │ -‿- │ ", "   ╯ ╰   "),
        };
        [" ╭──╯──╮ ", face, " ╰─┬─┬─╯ ", feet]
    }

    /// What is beside each line of him.
    fn beside(self) -> [Line; Self::TALL] {
        let start = || Line::from(Tone::Rubber.say("▪"));
        let none = Line::default;
        match self {
            Self::Glad | Self::Waving | Self::Cheering | Self::Sorry => [none(), none(), none(), none()],
            Self::Writing => [none(), start().and(Tone::Pencil.say("━━")).and("▸"), none(), none()],
            Self::Asleep => [none(), "z".into(), none(), start().and(Tone::Pencil.say("━━")).and("▸")],
            Self::Stuck => [none(), "?".into(), none(), start().and(Tone::Pencil.say("━ ━")).and("▸")],
        }
    }

    /// His face with his eyes shut, if they are open as a rule.
    fn shut(self) -> Option<&'static str> {
        match self {
            Self::Glad => Some(" │ -‿- │ "),
            Self::Waving => Some(" │ -‿- ├╯"),
            Self::Writing => Some(" │ -‿- ├─"),
            Self::Sorry | Self::Stuck => Some(" │ -_- │ "),
            Self::Cheering | Self::Asleep => None,
        }
    }

    /// What he says, beside him.
    pub(crate) fn saying(self, says: [Line; Self::SAYS], blink: bool) -> [Line; Self::TALL] {
        let [first, second, third] = says;
        let mut says = [Line::default(), first, second, third].into_iter();
        let [hair, face, chin, feet] = self.drawn();
        let face = if blink { self.shut().unwrap_or(face) } else { face };
        let mut drawn = [hair, face, chin, feet].into_iter();
        let beside = self.beside();
        let wide = beside.iter().map(Line::width).max().unwrap_or_default();
        beside.map(|held| {
            let (part, line) = (drawn.next().unwrap_or_default(), says.next().unwrap_or_default());
            let gap = if line.width() == 0 { 0 } else { wide - held.width() + 2 };
            // Nothing after him leaves no blanks at the end of a line.
            let part = if gap + held.width() == 0 { part.trim_end() } else { part };
            Line::from(part).then(held).and(" ".repeat(gap)).then(line)
        })
    }
}

#[cfg(test)]
mod tests {
    use unicode_width::UnicodeWidthStr;

    use super::Guy;
    use crate::{Line, Screen};

    const ALL: [Guy; 7] = [Guy::Glad, Guy::Waving, Guy::Cheering, Guy::Sorry, Guy::Writing, Guy::Asleep, Guy::Stuck];

    #[test]
    fn what_he_says_starts_in_one_column() {
        for guy in ALL {
            assert_eq!(guy.drawn().map(UnicodeWidthStr::width), [9; Guy::TALL], "{guy:?}");
            let [hair, said @ ..] = guy.saying(["a", "b", "c"].map(Line::from), false);
            let [first, ..] = &said;
            assert!(said.iter().all(|line| line.width() == first.width()), "{guy:?}");
            assert!(hair.width() < first.width(), "{guy:?} says nothing beside his hair");
        }
    }

    #[test]
    fn he_leaves_no_blanks_where_he_says_nothing() {
        for guy in ALL {
            for line in guy.saying([Line::default(), "hi".into(), Line::default()], true) {
                let drawn = line.draw(&Screen::plain());
                assert_eq!(drawn.trim_end(), drawn, "{guy:?}");
            }
        }
    }
}
