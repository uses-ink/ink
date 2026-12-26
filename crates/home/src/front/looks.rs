use model::{Key, Look, Special};
use strum::VariantArray as _;
use unspliced::{Id, Render, html};

use super::hero::late;
use crate::generated::drawing;
use crate::sample::Sample;
use crate::sheet::class;

/// The same post in every look, held like a hand of cards; the one picked is in front.
pub fn section(sample: &Sample) -> impl Render {
    /// One for each look: they are no names, for a look may be called what something else on the page is.
    const IDS: [Id; Look::VARIANTS.len()] = [
        Id::new("look-1"),
        Id::new("look-2"),
        Id::new("look-3"),
        Id::new("look-4"),
        Id::new("look-5"),
        Id::new("look-6"),
    ];
    let papers: Vec<(Id, &'static str, &str)> =
        IDS.into_iter().zip(sample.posts()).map(|(id, (look, page))| (id, look.into(), page)).collect();
    html! {
        section.class::LOOKS.class::SPLIT {
            div.class::SAY {
                h2 { "six looks" }
                p { "pick one, or bring your own css." }
                fieldset.class::PICK {
                    legend.class::UNSEEN { "looks" }
                    (drawing::SETTINGS.stretched(class::BEHIND))
                    @for (at, (id, look, _)) in papers.iter().enumerate() { input type="radio" name="look" id=(id) aria-label=(*look) checked=(at == 0); }
                    p.class::LINE {
                        span.class::QUIET { (Special::Settings.to_string()) }
                        code { (Key::Look.to_string()) " = \"" @for (_, look, _) in papers.iter() { span.class::CHOSEN { (*look) } } "\"" }
                    }
                    div.class::TABS {
                        @for (id, look, _) in papers.iter() { label for=(id) { (*look) (drawing::TAB.stretched(class::TAB)) } }
                    }
                }
            }
            div.class::DECK {
                @for (id, look, page) in papers.iter() { label.class::DEALT for=(id) { (late(page, &format!("a post in the {look} look"))) } }
            }
        }
    }
}
