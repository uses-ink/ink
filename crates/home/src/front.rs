mod hero;
pub mod join;
mod looks;
mod ways;

use model::{Artifacts, Emit, Failed, Keep, Media, Report, Route, Site};
use unspliced::{Render, html};

use crate::Here;
use crate::docs::Docs;
use crate::generated::drawing;
use crate::preview::Previews;
use crate::sample::Sample;
use crate::sheet::class;
use crate::shell::{MAIN, Shell};

/// The front page, and the sheets and fonts of all that is shown on it.
pub struct Front {
    here: Here,
    sample: Sample,
}

impl Front {
    /// The front page of a server, that shows this site.
    pub fn new(here: Here, sample: Sample) -> Self {
        Self { here, sample }
    }

    fn body(&self) -> impl Render {
        html! {
            main id=(MAIN) {
                (hero::section(&self.here, &self.sample))
                (ways::section(&self.here))
                (looks::section(&self.sample))
                section.class::PROMISE.class::SPLIT {
                    h2 { (drawing::HEART.shown(class::HEART)) "pinky promise" }
                    ul {
                        @for no in ["free, and nothing is sold", "no ads, no tracking", "no scripts on your pages"] { li { (drawing::CHECK.shown(class::TICK)) (no) } }
                        li { (drawing::CHECK.shown(class::TICK)) a href=(Docs::yours()) { "leave any time" } }
                    }
                }
                (join::section(&self.here, &self.sample))
            }
            (Shell::end())
        }
    }
}

impl Emit for Front {
    fn emit(&self, site: &Site, out: &mut Artifacts, _: &mut Report) -> exn::Result<(), Failed> {
        let home = Route::home();
        let card = Previews::draw(site, &["a little website for your words"], out)?.pop().flatten();
        let page = Shell {
            site,
            route: &home,
            title: "ink: a little website for your words",
            card,
            description: None,
            prose: false,
            stray: false,
            framed: self.sample.sheets().collect(),
        }
        .page(self.body());
        out.put(home, Media::Html, page.into_bytes())?;
        for (route, media, bytes) in Shell::dress() {
            out.keep(route, media, bytes)?;
        }
        for (route, file) in self.sample.dress() {
            let put = if file.keep == Keep::Forever { Artifacts::keep } else { Artifacts::put };
            put(out, route.clone(), file.media, file.bytes.clone())?;
        }
        Ok(())
    }
}
