use model::{Absolute, Artifacts, Contact, Emit, Failed, Media, Report, Route, Site};
use site::Missing;
use unspliced::html;

use crate::Home;
use crate::drawing::Guy;
use crate::front::join::PLACE;
use crate::generated::drawing;
use crate::sheet::class;
use crate::shell::{MAIN, Shell};

/// The pages for whoever is lost: at an address of ink's that leads nowhere, or at a name without a site.
pub struct Lost {
    /// Where to write to whoever runs the server.
    pub contact: Option<Contact>,
}

impl Lost {
    /// Where the page for a name without a site lives. There is one, whether the name is free or not, so it tells
    /// no stranger that a writer was closed.
    pub fn nobody() -> Route {
        Route::file("nobody.html")
    }

    fn page(&self, site: &Site, route: &Route, says: &str, then: &str, way: (&str, Absolute)) -> String {
        let guy = Guy { name: "lost", pose: "think", drawing: &drawing::THINKING, ground: true };
        let home = site.settings.address.at(&Route::home());
        let (does, to) = way;
        let body = html! {
            main id=(MAIN) {
                section.class::LOST {
                    (guy.shown(class::THINKING))
                    div.class::SAY {
                        h1 { (says) }
                        p { (then) }
                        p { a href=(&to) { (does) } }
                        p { a href=(&home) { "what is ink?" } }
                        @if let Some(contact) = &self.contact {
                            p { a href=(contact) { "write to " (contact.written()) } }
                        }
                    }
                }
            }
        };
        let (title, description, card) = (says, Some(then), None);
        Shell { site, route, title, description, prose: false, card, stray: true, framed: Vec::new() }.page(body)
    }
}

impl Emit for Lost {
    fn emit(&self, site: &Site, out: &mut Artifacts, _: &mut Report) -> exn::Result<(), Failed> {
        let address = &site.settings.address;
        let docs = ("look in the docs", address.at(&Home::docs()));
        let missing = Missing::route();
        let page = self.page(site, &missing, "hm, nothing here", "no page lives at this address.", docs);
        out.put(missing, Media::Html, page.into_bytes())?;
        let nobody = Self::nobody();
        let then = "nobody made one at this name, or it is gone.";
        let join = ("make one of your own", address.at(&Route::home()).part(PLACE.as_str()));
        let page = self.page(site, &nobody, "no site here", then, join);
        out.put(nobody, Media::Html, page.into_bytes())
    }
}
