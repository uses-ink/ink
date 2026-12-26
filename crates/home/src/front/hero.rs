use model::Handle;
use unspliced::{Raw, Render, Url, html};

use crate::Here;
use crate::drawing::{Drawing, Guy};
use crate::front::join::PLACE;
use crate::front::ways;
use crate::generated::drawing;
use crate::sample::Sample;
use crate::sheet::class;
use crate::term::command;

/// What it is, how to send a folder, and what comes of it: the script plays that, and lets anyone put their name to it.
pub fn section(here: &Here, sample: &Sample) -> impl Render {
    let guy = Guy { name: "stage", pose: "sit", drawing: &drawing::SITTING, ground: false };
    let dots: [&Drawing; 3] = [&drawing::RED, &drawing::YELLOW, &drawing::GREEN];
    let fliers: [&Drawing; 3] = [&drawing::FLIER_1, &drawing::FLIER_2, &drawing::FLIER_3];
    html! {
        section.class::HERO.class::SPLIT data-hero="" data-seen="" {
            div.class::SAY {
                h1 { "a little website for your " span.class::WORD { "words" (drawing::WORDS.stretched(class::UNDERLINE)) } }
                p {
                    "write plain text files, send them, and it is a blog at your own address. you need "
                    a href=(Url::to(PLACE)) { "an invite" } " for now."
                }
                div.class::SENDING data-from="" {
                    (command(&here.gate.every("md"), &drawing::SEND))
                    button.class::SEND type="button" hidden data-send="" aria-label="send it" { (drawing::ENTER.shown(class::KEY)) }
                }
            }
            div.class::STAGE {
                a.class::PAST href=(Url::to(ways::PLACE)) { "skip the sample" }
                p.class::LIVE { "make it yours:" br; "type a name" }
                (drawing::ARROW.shown(class::AIM))
                figure.class::WINDOW data-browser="" {
                    div.class::BAR {
                        @for dot in dots { (dot.shown(class::DOT)) }
                        span.class::ADDRESS {
                            span { (Sample::WHO) }
                            (name("a name for the site"))
                            span { "." (here.domain.name()) } span data-path="" { }
                        }
                    }
                    // Its links lead nowhere until the script shows the pages they lead to.
                    (screen(sample.home(), "the site of wren"))
                    @for (route, page) in sample.pages() { template data-route=(route.href()) data-page=(page) { } }
                    (drawing::WINDOW.stretched(class::BEHIND))
                }
                (guy.shown(class::SEATED))
            }
            @for flier in fliers { span.class::FLIER data-flier="" { (flier.shown(class::KEY)) } }
        }
    }
}

/// Where a visitor types the name their site would have, `label` saying so.
pub fn name(label: &str) -> impl Render {
    html! {
        input.class::NAME data-name="" data-ask="" hidden value=(Sample::WHO) maxlength=(Handle::LONGEST) aria-label=(label) autocomplete="off" autocapitalize="none" spellcheck="false";
    }
}

/// A page of the sample, as a picture of itself: nothing in it can be reached.
pub fn screen(page: &str, title: &str) -> impl Render {
    html! {
        div.class::SCREEN inert { iframe srcdoc=(Raw::trusted(page)) title=(title) loading="lazy" { } }
    }
}

/// The same, whose page and fonts are fetched once its part of the page comes into view. Without the script it is there
/// from the start.
pub fn late(page: &str, title: &str) -> impl Render {
    html! {
        div.class::SCREEN inert {
            template data-late="" { iframe srcdoc=(Raw::trusted(page)) title=(title) { } }
            noscript { iframe srcdoc=(Raw::trusted(page)) title=(title) loading="lazy" { } }
        }
    }
}
