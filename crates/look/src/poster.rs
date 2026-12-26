use model::Look;

use crate::Font;
use crate::sheet::{Palette, crayon, gallery, magazine, mono, quiet};

/// How a look draws a title on a picture, where there are no fonts but those it brings.
#[derive(Debug, Clone, Copy)]
pub struct Poster {
    /// The first that has a letter draws it.
    pub fonts: &'static [Font],
    /// How bold the title is.
    pub weight: f32,
    /// What else the title sets of the fonts.
    pub axes: &'static [([u8; 4], f32)],
    /// What stands before the title.
    pub before: &'static str,
    /// Its colours.
    pub palette: Palette,
}

impl Poster {
    const QUIET: Self = Self {
        fonts: &[Font::LITERATA, Font::LITERATA_REST],
        weight: 650.0,
        axes: &[(*b"opsz", 36.0)],
        before: "",
        palette: quiet::PALETTE,
    };
    /// The reader's browser picks its fonts and colours, and those are most often like these.
    const PLAIN: Self = Self { weight: 700.0, axes: &[], palette: Palette::PAPER, ..Self::QUIET };
    const MONO: Self =
        Self { fonts: &[Font::JETBRAINS], weight: 700.0, axes: &[], before: "# ", palette: mono::PALETTE };
    const MAGAZINE: Self = Self {
        fonts: &[Font::BRICOLAGE, Font::BRICOLAGE_REST, Font::NEWSREADER_REST],
        weight: 800.0,
        axes: &[],
        before: "",
        palette: magazine::PALETTE,
    };
    const GALLERY: Self = Self {
        fonts: &[Font::INSTRUMENT, Font::INSTRUMENT_REST],
        weight: 600.0,
        axes: &[],
        before: "",
        palette: gallery::PALETTE,
    };
    const CRAYON: Self = Self {
        fonts: &[Font::SHANTELL, Font::SHANTELL_REST],
        weight: 750.0,
        axes: &[(*b"INFM", 100.0), (*b"BNCE", 60.0)],
        before: "",
        palette: crayon::PALETTE,
    };

    /// That of a look.
    #[must_use]
    pub const fn of(look: Look) -> Self {
        match look {
            Look::Quiet => Self::QUIET,
            Look::Plain => Self::PLAIN,
            Look::Mono => Self::MONO,
            Look::Magazine => Self::MAGAZINE,
            Look::Gallery => Self::GALLERY,
            Look::Crayon => Self::CRAYON,
        }
    }
}
