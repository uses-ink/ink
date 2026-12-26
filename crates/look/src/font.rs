mod script;

use std::collections::BTreeMap;
use std::sync::LazyLock;

use model::{Hash, Look, Route};
use strum::VariantArray;
use unspliced::Url;

pub use script::Script;

/// A font file a look serves.
///
/// A typeface comes in up to three files, each a family of its own: `English` for a page that needs no more, `Latin`,
/// which has all of that and draws the words of any other alone, so letters stand as their makers spaced them, and
/// `Rest`, for a page with a character of it. A page names only those it needs. `cargo xtask fonts` cuts them from
/// `fonts/source`.
#[derive(Debug, Clone, Copy)]
pub struct Font {
    /// Its name, as in `fonts/` and in its route.
    pub name: &'static str,
    /// Where a sheet finds it: the start of the hash of its bytes is written here, and a test holds it.
    pub url: Url<'static>,
    /// The WOFF2 bytes.
    pub bytes: &'static [u8],
    /// Its characters.
    pub script: Script,
    /// Whether it draws most of a page, which then asks for it before its sheet is read.
    pub first: bool,
}

/// One file of `fonts/`.
macro_rules! font {
    ($file:literal, $stamp:literal, $script:ident, $first:literal) => {
        Font {
            name: $file,
            url: Url::new(concat!("/ink/", $file, ".", $stamp, ".woff2")),
            bytes: include_bytes!(concat!("../fonts/", $file, ".woff2")),
            script: Script::$script,
            first: $first,
        }
    };
}

impl Font {
    pub(crate) const LITERATA_ENGLISH: Self = font!("literata-english", "e2ee7811751d", English, true);
    pub(crate) const LITERATA: Self = font!("literata", "e663dfe7228b", Latin, true);
    pub(crate) const LITERATA_REST: Self = font!("literata-rest", "e3f231aee3a8", Rest, false);
    pub(crate) const LITERATA_ITALIC_ENGLISH: Self = font!("literata-italic-english", "b743f7227dd5", English, false);
    pub(crate) const LITERATA_ITALIC: Self = font!("literata-italic", "f9936cf140d9", Latin, false);
    pub(crate) const LITERATA_ITALIC_REST: Self = font!("literata-italic-rest", "f61c62f6e618", Rest, false);
    pub(crate) const SHANTELL_ENGLISH: Self = font!("shantell-english", "6046dcbe2bde", English, true);
    pub(crate) const SHANTELL: Self = font!("shantell", "9f6fe53b5936", Latin, true);
    pub(crate) const SHANTELL_REST: Self = font!("shantell-rest", "de382dc3e990", Rest, false);
    pub(crate) const COMIC_MONO: Self = font!("comic-mono", "ae83a7af3419", Latin, false);

    pub(crate) const NEWSREADER_ENGLISH: Self = font!("newsreader-english", "3d25b0c50a59", English, true);
    pub(crate) const NEWSREADER: Self = font!("newsreader", "876c2d03ba39", Latin, true);
    pub(crate) const NEWSREADER_REST: Self = font!("newsreader-rest", "4619fc8622a2", Rest, false);
    pub(crate) const NEWSREADER_ITALIC_ENGLISH: Self =
        font!("newsreader-italic-english", "3dc9d165f45f", English, false);
    pub(crate) const NEWSREADER_ITALIC: Self = font!("newsreader-italic", "3d97ea5ca497", Latin, false);
    pub(crate) const NEWSREADER_ITALIC_REST: Self = font!("newsreader-italic-rest", "d4c3010740aa", Rest, false);
    pub(crate) const BRICOLAGE_ENGLISH: Self = font!("bricolage-english", "c6409993e4df", English, true);
    pub(crate) const BRICOLAGE: Self = font!("bricolage", "697b2b7afe2d", Latin, true);
    pub(crate) const BRICOLAGE_REST: Self = font!("bricolage-rest", "219310ccb721", Rest, false);
    pub(crate) const INSTRUMENT_ENGLISH: Self = font!("instrument-english", "87f8f88c8b94", English, true);
    pub(crate) const INSTRUMENT: Self = font!("instrument", "9687dbc89e55", Latin, true);
    pub(crate) const INSTRUMENT_REST: Self = font!("instrument-rest", "7dd99eb53a1d", Rest, false);
    pub(crate) const INSTRUMENT_ITALIC_ENGLISH: Self =
        font!("instrument-italic-english", "5dba751ce4ab", English, false);
    pub(crate) const INSTRUMENT_ITALIC: Self = font!("instrument-italic", "102dc30a807c", Latin, false);
    pub(crate) const INSTRUMENT_ITALIC_REST: Self = font!("instrument-italic-rest", "4a0b57c04cf0", Rest, false);
    /// For pictures alone: a page in the `mono` look is shown in what the reader has.
    pub(crate) const JETBRAINS: Self = font!("jetbrains", "9d48a7c5d9df", Latin, false);

    /// Whose they are and what anybody may do with them. The licences ask that this goes wherever the fonts go.
    pub const LICENSE: &'static str = concat!(include_str!("../fonts/OFL.txt"), "\n", include_str!("../fonts/MIT.txt"));

    /// Where it is served, named by what it holds: a font that changes is another file. The look's sheet names the
    /// same route.
    #[must_use]
    pub fn route(&self) -> Route {
        static ROUTES: LazyLock<BTreeMap<&str, Route>> = LazyLock::new(|| {
            let fonts = Look::VARIANTS.iter().flat_map(|look| Font::of(*look));
            fonts.chain([&Font::JETBRAINS]).map(|font| (font.name, font.stamped())).collect()
        });
        ROUTES.get(self.name).cloned().unwrap_or_else(|| self.stamped())
    }

    fn stamped(&self) -> Route {
        Route::stamped(self.name, Hash::of(self.bytes).stamp(), "woff2")
    }

    /// The fonts a look loads, none for looks that use the reader's own.
    #[must_use]
    pub fn of(look: Look) -> &'static [Self] {
        match look {
            Look::Quiet => &[
                Self::LITERATA_ENGLISH,
                Self::LITERATA,
                Self::LITERATA_REST,
                Self::LITERATA_ITALIC_ENGLISH,
                Self::LITERATA_ITALIC,
                Self::LITERATA_ITALIC_REST,
            ],
            Look::Crayon => &[Self::SHANTELL_ENGLISH, Self::SHANTELL, Self::SHANTELL_REST, Self::COMIC_MONO],
            Look::Magazine => &[
                Self::BRICOLAGE_ENGLISH,
                Self::BRICOLAGE,
                Self::BRICOLAGE_REST,
                Self::NEWSREADER_ENGLISH,
                Self::NEWSREADER,
                Self::NEWSREADER_REST,
                Self::NEWSREADER_ITALIC_ENGLISH,
                Self::NEWSREADER_ITALIC,
                Self::NEWSREADER_ITALIC_REST,
            ],
            Look::Gallery => &[
                Self::INSTRUMENT_ENGLISH,
                Self::INSTRUMENT,
                Self::INSTRUMENT_REST,
                Self::INSTRUMENT_ITALIC_ENGLISH,
                Self::INSTRUMENT_ITALIC,
                Self::INSTRUMENT_ITALIC_REST,
            ],
            Look::Plain | Look::Mono => &[],
        }
    }

    /// Those a page of `script` asks for before its sheet is read. One of `Rest` needs `Latin`
    /// too, for its spaces and points at least.
    pub fn first(look: Look, script: Script) -> impl Iterator<Item = &'static Self> {
        let script = if script == Script::English { script } else { Script::Latin };
        Self::of(look).iter().filter(move |font| font.first && font.script == script)
    }
}

#[cfg(test)]
mod tests;
