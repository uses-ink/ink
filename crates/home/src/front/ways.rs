use unspliced::{Id, Render, html};

use crate::Here;
use crate::generated::drawing;
use crate::sheet::class;
use crate::term::panel;
use crate::term::shown::{Shown, Way};

/// The part of the page on how to send.
pub const PLACE: Id = Id::new("send");

/// Every way to send a folder, each in the terminal it is typed in.
pub fn section(here: &Here) -> impl Render {
    const IDS: [Id; 4] = [Id::new("way-1"), Id::new("way-2"), Id::new("way-3"), Id::new("way-4")];
    let ways: Vec<(Id, Way)> = IDS.into_iter().zip(Shown { here }.ways()).collect();
    html! {
        section.class::SPLIT id=(PLACE) {
            div.class::SAY {
                h2 { "send it however you like" }
                p { "your files stay yours. ink gets a copy." }
            }
            fieldset.class::TERM data-who="" {
                legend.class::UNSEEN { "ways to send it" }
                (drawing::WAYS.stretched(class::BEHIND))
                @for (at, (id, _)) in ways.iter().enumerate() { input type="radio" name="way" id=(id) checked=(at == 0); }
                div.class::TABS {
                    (drawing::RULE.stretched(class::RULE))
                    @for (id, way) in ways.iter() { label for=(id) { (way.name) (drawing::TAB.stretched(class::TAB)) } }
                }
                @for (_, way) in ways.iter() { (panel(&way.shown)) }
            }
        }
    }
}
