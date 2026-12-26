mod block;
pub mod crayon;
mod feed;
pub mod gallery;
mod list;
pub mod magazine;
mod metrics;
pub mod mono;
mod palette;
mod plain;
mod print;
pub mod quiet;
mod search;
mod shades;
mod shape;
mod text;
mod tint;

use std::collections::BTreeMap;
use std::sync::LazyLock;

use metrics::Metrics;
use model::Look;
pub use palette::Palette;
use strum::VariantArray;
use unspliced::css::{Dim, Num, unit};
use unspliced::image::{Size, Sizes, Viewport};

use crate::scale::{gap, until};

/// The page structure every look shares; its classes are what pages are built from.
pub mod structure {
    pub use super::block::sheet::{
        CENTER, FORMULA, FRAMED, LEFT, LINE, LINE_ABOVE, LINE_BELOW, LINE_END, LINE_START, LISTING, PAIRS, RIGHT,
        STRUCK_DOWN, STRUCK_UP, TIGHT, WHOLE, WIDE,
    };
    pub use super::list::sheet::{ENTRIES, LEAD, NEAR, OLDER, POSTS, TILES, YEAR, YEARS};
    pub use super::print::sheet::{BARE, LENGTH, PRINTED};
    pub use super::search::sheet::SEARCH;
    pub use super::shape::sheet::{BELOW, CREDIT, END, NAME, TOP};
    pub use super::text::sheet::{
        ALARM, ANCHOR, CALLOUT, CONTENTS, INITIAL, INTRO, LEAP, META, NOTES, OUTLINE, PAPER, REPLY, TAGS,
    };
}

/// The colour of a picture's box until it is there.
pub mod tints {
    pub use super::tint::sheet::*;
}

/// The colours of code, which pages without the rest of the structure can have too.
pub mod code {
    pub use super::shades::sheet::*;
}

/// The stylesheets of a look, in the order a page links them.
pub struct Sheets;

/// The horizontal padding of the page, both sides of it, in rem.
const GUTTER: Num = sides(gap::WIDE);
/// The same under `until::PHONE`.
const NARROW: Num = sides(gap::EVEN);

const fn sides(padding: Dim) -> Num {
    Num::milli(2 * padding.num().thousandths())
}

impl Sheets {
    /// The widest a page is, in rem, padding included, as the look's `--measure` sets it.
    #[must_use]
    pub fn measure(look: Look) -> i32 {
        match look {
            Look::Quiet | Look::Crayon => 38,
            Look::Plain => 33,
            Look::Mono => 44,
            Look::Magazine => 34,
            Look::Gallery => 72,
        }
    }

    /// The size of the look's text, in thousandths of what the browser's is, as its `--size` sets it.
    fn scale(look: Look) -> i32 {
        match look {
            Look::Quiet | Look::Crayon => 1125,
            Look::Plain => 1000,
            Look::Mono => 950,
            Look::Magazine => 1200,
            Look::Gallery => 1063,
        }
    }

    /// So many rem of the look's sheet, where a browser counts in its own: before layout it knows no other.
    fn rem(look: Look, count: Num) -> Dim {
        Num::milli(count.thousandths() * i64::from(Self::scale(look)) / 1000).of(unit::rem)
    }

    /// How wide a picture as wide as the text is: what a browser needs to pick a copy before layout.
    #[must_use]
    pub fn sizes(look: Look) -> Sizes<2> {
        let measure = Num::whole(Self::measure(look));
        let text = Num::milli(measure.thousandths() - GUTTER.thousandths());
        Self::within(look, Self::rem(look, measure), text)
    }

    /// How wide a picture in a list is, in the looks that show one beside each post.
    #[must_use]
    pub fn tiles(look: Look) -> Option<Sizes<2>> {
        const COLUMN: i32 = 23;
        (look == Look::Gallery).then(|| Self::within(look, Self::rem(look, Num::whole(2 * COLUMN)), Num::whole(COLUMN)))
    }

    /// How wide the picture of the post that leads such a list is: two thirds of the page where its words are beside it.
    #[must_use]
    pub fn lead(look: Look) -> Option<Sizes<2>> {
        const COLUMNS: i32 = 45;
        (look == Look::Gallery).then(|| Self::within(look, until::TABLET, Num::whole(COLUMNS)))
    }

    /// So wide in a window of at least `least`, and as wide as the page in a narrower one.
    fn within(look: Look, least: Dim, wide: Num) -> Sizes<2> {
        let page = |gutter| Size::less(Dim::vw(100), Self::rem(look, gutter));
        let phone = (Viewport::most(until::PHONE), page(NARROW));
        Sizes::new([phone, (Viewport::least(least), Size::new(Self::rem(look, wide)))], page(GUTTER))
    }

    /// Whether a list of posts in this look has room for what each says of itself. A terminal's list does not.
    #[must_use]
    pub fn summaries(look: Look) -> bool {
        look != Look::Mono
    }

    /// The sheet a browser shows a feed in.
    #[must_use]
    pub fn feed() -> &'static str {
        feed::sheet::SHEET.text()
    }

    /// The structure every look shares.
    #[must_use]
    pub fn structure() -> &'static str {
        static TEXT: LazyLock<String> = LazyLock::new(|| {
            let pages = [shape::sheet::SHEET.text(), list::sheet::SHEET.text(), text::sheet::SHEET.text()];
            let search = search::sheet::SHEET.text();
            [&pages[..], &[search, block::sheet::SHEET.text(), tint::sheet::SHEET.text(), Sheets::code()]]
                .concat()
                .concat()
        });
        &TEXT
    }

    /// The colours of code alone, which are in the structure already.
    #[must_use]
    pub fn code() -> &'static str {
        shades::sheet::SHEET.text()
    }

    /// The sheet of one look, and after it that of paper, which has the last word but for the writer's own.
    #[must_use]
    pub fn look(look: Look) -> &'static str {
        static TEXTS: LazyLock<BTreeMap<Look, String>> = LazyLock::new(|| {
            let whole = |look: &Look| (*look, [Sheets::own(*look), print::sheet::SHEET.text()].concat());
            Look::VARIANTS.iter().map(whole).collect()
        });
        TEXTS.get(&look).map_or_else(|| Self::own(look), String::as_str)
    }

    /// The variables and touches of one look.
    fn own(look: Look) -> &'static str {
        match look {
            Look::Quiet => quiet::look::SHEET.text(),
            Look::Plain => plain::look::SHEET.text(),
            Look::Mono => mono::look::SHEET.text(),
            Look::Magazine => magazine::look::SHEET.text(),
            Look::Gallery => gallery::look::SHEET.text(),
            Look::Crayon => crayon::look::SHEET.text(),
        }
    }
}

#[cfg(test)]
mod contrast;
#[cfg(test)]
mod tests;
