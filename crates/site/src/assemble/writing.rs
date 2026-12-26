use jiff::civil::Date;
use model::{
    Fate, FileId, Form, Holder, Kind, Lang, Look, Media, Path, Problem, Report, Route, Secret, Settings, Slug,
};

use super::outputs::{Outputs, Refused};
use super::section::Sections;
use super::text::Text;
use crate::classify::Named;

/// A writing read from its file, not yet placed at a route.
pub struct Pending {
    /// What it says.
    pub text: Text,
    slug: Slug,
    form: Form,
    updated: Option<Date>,
}

/// A writing at its route.
pub struct Placed {
    /// What it says.
    pub text: Text<FileId>,
    /// Post or page.
    pub form: Form,
    /// Where it lives.
    pub route: Route,
    /// Its title.
    pub title: String,
    /// Its look.
    pub look: Look,
    /// The day it last changed.
    pub updated: Option<Date>,
}

impl Placed {
    /// The language it is in: its own, or else that of its section or of the site.
    pub fn lang(&self, sections: &Sections, settings: &Settings) -> Option<Lang> {
        let section = || sections.get(sections.id(&self.text.path.parent()?)?)?.lang.clone();
        self.text.lang.clone().or_else(section).or_else(|| settings.lang.clone())
    }
}

impl Pending {
    /// A writing of this name; the date in its front matter goes over the one in its name.
    pub fn new(named: Named, text: Text) -> Self {
        let form = text.date.or(named.date).map_or(Form::Page, Form::Post);
        let updated = text.updated;
        Self { text, slug: named.slug, form, updated }
    }

    /// Leaves out the posts of a day after `today`, and gives them, with the first of those days. A day of change that no reader
    /// could believe is left out too, and one that says nothing, being that of the post.
    pub fn due(pending: Vec<Self>, today: Date, report: &mut Report) -> (Vec<Self>, Vec<Text<FileId>>, Option<Date>) {
        let (mut due, mut ahead, mut next) = (Vec::new(), Vec::new(), None);
        for mut writing in pending {
            let published = writing.form.date();
            if let Some(day) = writing.updated.take_if(|day| *day > today || published.is_some_and(|out| *day < out)) {
                writing.text.add(Problem::Updated(day));
            }
            writing.updated.take_if(|day| published == Some(*day));
            match writing.form {
                Form::Post(day) if day > today => {
                    ahead.push(writing.text.settle(Fate::Ahead(day), report));
                    next = Some(next.map_or(day, |next: Date| next.min(day)));
                }
                _ => due.push(writing),
            }
        }
        (due, ahead, next)
    }

    /// The order in which writings get to pick their address: pages, which have no date to tell them apart, then posts
    /// from the first day on, so that a new one never takes the address of an old one. Of two alike, the one whose name
    /// already is its slug (`about.md` over `About.md`), then by path.
    pub fn rank(&self) -> (Option<Date>, bool, Path) {
        (self.form.date(), self.text.path.stem() != self.slug.as_str(), self.text.path.clone())
    }

    /// The address of the folder this page would open, which has its name; `None` for a post, which has its
    /// own address.
    pub fn opens(&self) -> Option<Route> {
        if self.form != Form::Page {
            return None;
        }
        let above = self.text.path.parent();
        let mut slugs = above.map_or(Ok(Vec::new()), |folder| Slug::all(&folder)).ok()?;
        slugs.push(self.slug.clone());
        Some(Route::page(&slugs))
    }

    fn title(&self) -> String {
        self.text.title.clone().unwrap_or_else(|| self.slug.words())
    }
}

impl Placed {
    /// Gives each draft an address made from `secret`, which only its writer is told. Without one it has none.
    pub fn hide(
        drafts: Vec<Pending>,
        secret: Option<Secret>,
        sections: &Sections,
        site: Look,
        outputs: &mut Outputs,
        report: &mut Report,
    ) -> Vec<Self> {
        let hide = |draft: Pending| {
            let path = &draft.text.path;
            let route = secret.map(|secret| secret.route(path));
            let free = |route: &Route| outputs.take(route, Media::Html, Holder::File(path.clone())).is_ok();
            let Some(route) = route.filter(free) else {
                draft.text.settle(Fate::Draft(None), report);
                return None;
            };
            // A folder of drafts alone is no section yet.
            let section = path.parent().and_then(|folder| sections.find(&folder).ok());
            Some(Self {
                form: draft.form,
                updated: draft.updated,
                title: draft.title(),
                look: draft.text.look.or_else(|| section?.look).unwrap_or(site),
                text: draft.text.settle(Fate::Draft(Some(route.clone())), report),
                route,
            })
        };
        drafts.into_iter().filter_map(hide).collect()
    }

    /// Gives each writing its route under its section, in the order they come. A post whose address is held
    /// has its date in its own; anything else is left out.
    pub fn place(
        pending: Vec<Pending>,
        sections: &Sections,
        site: Look,
        outputs: &mut Outputs,
        report: &mut Report,
    ) -> Vec<Self> {
        let mut placed = Vec::new();
        for mut writing in pending {
            let section = match writing.text.path.parent().map(|folder| sections.find(&folder)).transpose() {
                Ok(section) => section,
                Err(problem) => {
                    writing.text.leave(problem, report);
                    continue;
                }
            };
            let at = |slug: &Slug| Route::page(section.iter().flat_map(|s| &s.slugs).chain([slug]));
            let mut take = |route: &Route| outputs.take(route, Media::Html, Holder::File(writing.text.path.clone()));
            let mut route = at(&writing.slug);
            if let Err(refused) = take(&route) {
                // Two posts may well have one name; their dates tell them apart.
                let dated = writing.form.date().map(|day| at(&writing.slug.dated(day)));
                match (refused, dated.filter(|dated| take(dated).is_ok())) {
                    (Refused::Taken(by), Some(dated)) => {
                        route = dated;
                        writing.text.add(Problem::RouteDated(by));
                    }
                    (refused, _) => {
                        writing.text.leave(refused.into(), report);
                        continue;
                    }
                }
            }
            let kind = if writing.form == Form::Page { Kind::Page } else { Kind::Post };
            placed.push(Self {
                form: writing.form,
                updated: writing.updated,
                title: writing.title(),
                look: writing.text.look.or_else(|| section.and_then(|s| s.look)).unwrap_or(site),
                text: writing.text.settle(Fate::Published(kind, route.clone()), report),
                route,
            });
        }
        placed
    }
}
