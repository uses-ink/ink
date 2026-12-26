use model::{Hash, Route};
use unspliced::css::{Color, Num};
use unspliced::svg::ViewBox;
use unspliced::{Render, html};

use crate::drawing::{Stroke, Tone};
use crate::generated::drawing;

/// What a tab of the browser shows: the little guy's face on a piece of paper, which stands out in light and dark.
pub struct Icon;

impl Icon {
    /// The picture, a file of its own.
    pub fn text() -> String {
        // Square, around the head and its curl.
        let side = Num::whole(72);
        let (left, top) = (Num::whole(44), Num::whole(6));
        html! {
            svg xmlns viewBox=(ViewBox::new(side, side).at(left, top)) {
                rect x=(left) y=(top) width=(side) height=(side) rx=(Num::whole(14)) fill=(Color::hex(Tone::Sheet.light()));
                @for Stroke { path, .. } in drawing::MARK.strokes { path d=(*path) fill=(Color::hex(Tone::Ink.light())); }
            }
        }
        .html()
    }

    /// Where it is served.
    pub fn route(text: &str) -> Route {
        Route::stamped("icon", Hash::of(text.as_bytes()).stamp(), "svg")
    }
}
