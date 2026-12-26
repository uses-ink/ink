mod launch;
mod window;

use unspliced::{Id, Render, html};

use self::window::{Caption, Stage, Window};
use crate::Here;
use crate::drawing::{Drawing, Guy};
use crate::generated::drawing;
use crate::sample::Sample;
use crate::sheet::class;
use crate::term::shown::Shown;

/// The part of the page on how to get in.
pub const PLACE: Id = Id::new("join");

/// One part of the way in.
struct Rung {
    id: Id<'static>,
    name: &'static str,
    ring: &'static Drawing,
    /// How the little guy takes it.
    pose: &'static str,
    window: Window,
}

impl Rung {
    /// All of them, from nothing to a first page.
    fn all(here: &Here, sample: &Sample) -> [Self; 4] {
        let shown = Shown { here };
        [
            Self {
                id: Id::new("step-1"),
                name: "open a terminal",
                ring: &drawing::RING_1,
                pose: "wave",
                window: Window { stage: Stage::Launcher, caption: Caption::Says("it came with your computer.") },
            },
            Self {
                id: Id::new("step-2"),
                name: "make a key",
                ring: &drawing::RING_2,
                pose: "think",
                window: Window {
                    stage: Stage::Terminal(Shown::key()),
                    caption: Caption::Says(
                        "press enter at all of it. asked to overwrite? say n: you have a key already.",
                    ),
                },
            },
            Self {
                id: Id::new("step-3"),
                name: "sign up",
                ring: &drawing::RING_3,
                pose: "hold",
                window: Window { stage: Stage::Terminal(shown.join()), caption: Caption::Name },
            },
            Self {
                id: Id::new("step-4"),
                name: "say hello",
                ring: &drawing::RING_4,
                pose: "cheer",
                window: Window {
                    stage: Stage::Sent { said: shown.pipe(), at: here.now(), page: sample.now().to_owned() },
                    caption: Caption::Words,
                },
            },
        ]
    }
}

/// From nothing to a first page, a step at a time.
pub fn section(here: &Here, sample: &Sample) -> impl Render {
    let guy = Guy { name: "join", pose: "wave", drawing: &drawing::WAVING, ground: true };
    let steps = Rung::all(here, sample);
    html! {
        section id=(PLACE) {
            fieldset.class::GUIDE.class::SPLIT data-steps="" {
                legend.class::UNSEEN { "how to get in" }
                div.class::SAY {
                    h2 { "come say hi" }
                    p {
                        "bring an invite from a friend"
                        @if let Some(contact) = &here.contact { ", or " a href=(contact) { "write to " (contact.written()) } }
                        ". no email, no password."
                    }
                    @for (at, step) in steps.iter().enumerate() { input type="radio" name="step" id=(step.id) data-pose=(step.pose) aria-label=(step.name) checked=(at == 0); }
                    div.class::STAIRS {
                        @for (at, step) in steps.iter().enumerate() {
                            label for=(step.id) { span.class::COUNT { (at + 1) (step.ring.shown(class::RING)) } (step.name) }
                        }
                        (guy.shown(class::GREETER))
                    }
                }
                // What the script says to one who is read to, as the window changes.
                p.class::UNSEEN role="status" data-step="" { }
                div.class::WALK {
                    @for (at, step) in steps.iter().enumerate() { (step.window.shown(steps.get(at + 1).map(|next| (next.id, next.name)))) }
                }
            }
        }
    }
}
