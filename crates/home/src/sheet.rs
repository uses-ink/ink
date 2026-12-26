mod docs;
mod end;
mod hero;
mod looks;
pub mod page;
mod term;
mod walk;

use look::Sheets;
use model::{Hash, Route};

/// The classes of ink's own pages, by the part of the page they are for.
pub mod class {
    pub use super::docs::docs::*;
    pub use super::end::end::*;
    pub use super::hero::hero::*;
    pub use super::looks::looks::*;
    pub use super::page::page::*;
    pub use super::term::term::*;
    pub use super::walk::walk::*;
    // Two sheets speak of each of these, and mean one class.
    pub use super::hero::hero::SCREEN;
    pub use super::page::page::{END, SAY};
    pub use super::term::term::TABS;
}

/// The stylesheet of ink's own pages, over the colours and fonts of the crayon look.
pub struct Sheet;

impl Sheet {
    /// Every part, in the order that lets a later one have the last word.
    pub fn text() -> String {
        let parts = [
            &page::page::SHEET,
            &hero::hero::SHEET,
            &term::term::SHEET,
            &walk::walk::SHEET,
            &looks::looks::SHEET,
            &docs::docs::SHEET,
            &end::end::SHEET,
        ];
        [Sheets::code()].into_iter().chain(parts.map(|part| part.text())).collect()
    }

    /// Where it is served.
    pub fn route(text: &str) -> Route {
        Route::stamped("home", Hash::of(text.as_bytes()).stamp(), "css")
    }
}
