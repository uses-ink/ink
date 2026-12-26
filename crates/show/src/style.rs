use anstyle::{Ansi256Color, AnsiColor, Style};
use clap::builder::Styles;

/// What a word tells, which is all that colour is for but on the little guy: a page reads the same without it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// Something came or went well.
    Good,
    /// Something may not be what was meant.
    Odd,
    /// Something was done on purpose, and is good to know.
    Note,
    /// Something is gone or failed.
    Bad,
    /// Something to look past at first.
    Quiet,
    /// The words that matter on their line.
    Strong,
    /// What is ink's own: its name, and the addresses it gives.
    Ink,
    /// The little guy's pencil.
    Pencil,
    /// The rubber at its end.
    Rubber,
}

impl Tone {
    /// How it is written.
    #[must_use]
    pub const fn style(self) -> Style {
        match self {
            Self::Good => AnsiColor::Green.on_default(),
            // No colour of its own: cyan cannot be read on white.
            Self::Note => Style::new(),
            Self::Odd | Self::Pencil => AnsiColor::Yellow.on_default(),
            Self::Bad => AnsiColor::Red.on_default().bold(),
            Self::Quiet => Style::new().dimmed(),
            Self::Strong => Style::new().bold(),
            Self::Rubber => AnsiColor::Magenta.on_default(),
            // A crayon between orange and brick: no warmer one is read well on black as on white.
            Self::Ink => Ansi256Color(130).on_default().bold(),
        }
    }
}

/// The help screens and usage errors of every binary.
pub const HELP: Styles = Styles::styled()
    .header(Tone::Strong.style())
    .usage(Tone::Strong.style())
    .literal(Tone::Strong.style())
    .placeholder(Tone::Quiet.style())
    .valid(Tone::Good.style())
    .invalid(Tone::Odd.style())
    .error(Tone::Bad.style())
    .context(Tone::Quiet.style())
    .context_value(Tone::Quiet.style());

#[cfg(test)]
mod tests {
    use anstyle::Color;

    use super::Tone;

    /// How far a colour of the cube is from white and from black, as WCAG measures it.
    fn contrast(colour: u8) -> [f64; 2] {
        const STEPS: [u8; 6] = [0, 95, 135, 175, 215, 255];
        let at = |nth: u8| f64::from(STEPS[usize::from(nth % 6)]) / 255.0;
        let light = |part: f64| if part <= 0.040_45 { part / 12.92 } else { ((part + 0.055) / 1.055).powf(2.4) };
        let cube = colour - 16;
        let [red, green, blue] = [cube / 36, cube / 6, cube].map(|nth| light(at(nth)));
        let seen = 0.2126 * red + 0.7152 * green + 0.0722 * blue;
        [1.05 / (seen + 0.05), (seen + 0.05) / 0.05]
    }

    #[test]
    fn what_is_inks_own_is_read_on_white_and_on_black() {
        let Some(Color::Ansi256(own)) = Tone::Ink.style().get_fg_color() else { panic!("one of the 256") };
        assert!(contrast(own.0).iter().all(|far| *far > 4.4), "{:?}", contrast(own.0));
        assert!(contrast(166)[0] < 4.4, "a brighter orange is lost on white");
    }
}
