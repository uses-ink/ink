use unspliced::{Id, Render, html};

use crate::generated::drawing;
use crate::sheet::class;
use crate::term::{enter, typed};

/// How a kind of computer opens a terminal.
struct System {
    id: Id<'static>,
    /// Its first three letters are how the script knows it.
    name: &'static str,
    keys: &'static str,
    /// What its terminal is called.
    program: &'static str,
}

const SYSTEMS: [System; 3] = [
    System { id: Id::new("system-1"), name: "mac", keys: "press cmd and space, then type", program: "terminal" },
    System {
        id: Id::new("system-2"),
        name: "windows",
        keys: "press the windows key, then type",
        program: "powershell",
    },
    System { id: Id::new("system-3"), name: "linux", keys: "press the super key, then type", program: "terminal" },
];

/// Where the visitor's computer finds its programs, with a terminal being looked for.
pub fn launcher() -> impl Render {
    html! {
        div.class::LAUNCH {
            @for (at, system) in SYSTEMS.iter().enumerate() {
                input type="radio" name="system" id=(system.id) data-system=(system.name) aria-label=(system.name) checked=(at == 0);
            }
            div.class::TABS {
                @for system in SYSTEMS { label for=(system.id) { (system.name) (drawing::TAB.stretched(class::TAB)) } }
            }
            p.class::HANDHELD { "this part wants a computer with a keyboard." }
            @for system in SYSTEMS {
                section.class::SYSTEM {
                    p { (system.keys) }
                    div.class::FINDER {
                        (drawing::SEARCH.stretched(class::BEHIND))
                        p.class::FIELD { (drawing::GLASS.shown(class::GLASS)) span data-line="" { (typed(system.program)) } }
                        p.class::FOUND data-bit="" { (drawing::SHELL.shown(class::PROGRAM)) (system.program) (enter()) }
                    }
                }
            }
        }
    }
}
