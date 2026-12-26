//! The steps every size of a page is one of, on ink's own pages and on writers' sites.
//!
//! One `rem` is the text of the look, so a page of larger letters has more room between them too.

/// How large letters are.
pub mod text {
    use unspliced::css::{Dim, Num, unit};

    /// Blocks of code and terminals, whose letters look larger than those of a text.
    pub const CODE: Dim = Num::milli(813).of(unit::rem);
    /// Dates, tables, captions.
    pub const SMALL: Dim = Num::milli(875).of(unit::rem);
    /// What one reads.
    pub const BODY: Dim = Dim::rem(1);
    /// A heading inside a text.
    pub const LARGE: Dim = Num::milli(1250).of(unit::rem);
    /// The title of a page.
    pub const HEAD: Dim = Num::milli(1750).of(unit::rem);
    /// `TITLE`, on a phone.
    pub const BANNER: Dim = Num::milli(2500).of(unit::rem);
    /// The one line a front page opens with.
    pub const TITLE: Dim = Num::milli(3500).of(unit::rem);
}

/// How far apart the lines of a text are.
pub mod leading {
    use unspliced::css::Num;

    /// Those of a title so large and heavy that any more room would part them.
    pub const SOLID: Num = Num::whole(1);
    /// Those of a title.
    pub const TIGHT: Num = Num::milli(1150);
    /// Those of what is looked over: captions, notes, the titles in a list.
    pub const CLOSE: Num = Num::milli(1400);
    /// Those of what is read.
    pub const LOOSE: Num = Num::milli(1550);
}

/// How far apart things are: the nearer, the more they belong together.
pub mod gap {
    use unspliced::css::{Dim, Num, unit};

    /// A word and its mark.
    pub const HAIR: Dim = Num::milli(250).of(unit::rem);
    /// A heading and what it heads, an icon and its word.
    pub const THIN: Dim = Num::milli(500).of(unit::rem);
    /// Two paragraphs, and the margin of a page on a phone.
    pub const EVEN: Dim = Dim::rem(1);
    /// Two blocks, and the margin of a page.
    pub const WIDE: Dim = Num::milli(1500).of(unit::rem);
    /// Two parts of a text, two columns.
    pub const DEEP: Dim = Num::milli(2500).of(unit::rem);
    /// Two sections of a front page.
    pub const VAST: Dim = Dim::rem(5);
}

/// How thick a line is, and how round a corner.
pub mod line {
    use unspliced::css::Dim;

    /// Between the rows of a table.
    pub const HAIR: Dim = Dim::px(1);
    /// Under a link, and around what the keyboard is on.
    pub const RULE: Dim = Dim::px(2);
    /// Beside a quote.
    pub const BAR: Dim = Dim::px(4);
    /// The corner of a box.
    pub const CORNER: Dim = Dim::px(3);
}

/// How large an icon is, and what a finger can hit.
pub mod icon {
    use unspliced::css::{Dim, Num, unit};

    /// Beside a word.
    pub const WORD: Dim = Num::milli(1375).of(unit::rem);
    /// By itself.
    pub const ALONE: Dim = Num::milli(2500).of(unit::rem);
    /// The least height of all that is pressed.
    pub const TOUCH: Dim = Dim::px(44);
}

/// How long a change takes.
pub mod pace {
    use unspliced::css::Dim;

    /// A colour under the mouse.
    pub const QUICK: Dim = Dim::ms(160);
    /// Something comes or goes.
    pub const CALM: Dim = Dim::ms(320);
    /// Something is drawn, or beats.
    pub const SLOW: Dim = Dim::ms(640);
}

/// The widths of a window under which a page is laid out anew; a `rem` here is the browser's own.
pub mod until {
    use unspliced::css::Dim;

    /// A phone whose reader has set letters large.
    pub const SLIM: Dim = Dim::rem(15);
    /// A phone held upright.
    pub const PHONE: Dim = Dim::rem(40);
    /// A tablet, or half of a screen.
    pub const TABLET: Dim = Dim::rem(64);
    /// A screen with no room beside a text.
    pub const DESK: Dim = Dim::rem(80);
}
