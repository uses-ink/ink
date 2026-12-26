use model::{Route, Section, Site, Writing};
use unspliced::keyword::AriaCurrent;
use unspliced::{Render, html};

use crate::generated::drawing;
use crate::sheet::class;
use crate::shell::{MAIN, Shell};

/// One of the groups, and its pages in the order they are read.
pub struct Group<'a> {
    pub section: &'a Section,
    pub pages: Vec<&'a Writing>,
}

impl<'a> Group<'a> {
    /// What it is called.
    pub fn title(&self) -> &'a str {
        self.section.title.as_str()
    }

    /// Whether this is its first page, or one of the others.
    fn holds(&self, route: &Route) -> bool {
        self.section.route == *route || self.pages.iter().any(|page| page.route == *route)
    }
}

/// The groups beside a page of the docs, and which page that is.
pub struct Menu<'a> {
    pub site: &'a Site,
    pub groups: &'a [Group<'a>],
    pub route: &'a Route,
}

impl Menu<'_> {
    /// All groups, folded but for the one that is open. A link in a summary would be out of reach for some, so the first
    /// page of a group is the first in its list.
    fn list(&self) -> impl Render {
        let here = |route: &Route| *route == *self.route;
        html! {
            ul {
                @for group in self.groups {
                    li {
                        details open=(group.holds(self.route)) {
                            summary { (drawing::FOLD.shown(class::FOLD)) (group.title()) }
                            ul {
                                li { (Self::link(&group.section.route, "overview", here(&group.section.route))) }
                                @for page in &group.pages { li { (Self::link(&page.route, page.title.as_str(), here(&page.route))) } }
                            }
                        }
                    }
                }
            }
        }
    }

    fn link(route: &Route, title: &str, here: bool) -> impl Render {
        html! {
            a href=(route) aria-current=[here.then_some(AriaCurrent::Page)] {
                (title)
                @if here { (drawing::TAB.stretched(class::HERE)) }
            }
        }
    }

    /// The whole page: the menu, and beside it what it is about.
    pub fn page(&self, title: &str, description: Option<&str>, card: Option<Route>, text: impl Render) -> String {
        let group = self.groups.iter().find(|group| group.holds(self.route));
        let body = html! {
            main.class::DOCS {
                nav.class::SIDE aria-label="docs" { (self.list()) }
                // The same where there is no room beside the text. One of the two is ever shown.
                details.class::FOLDED {
                    summary { (drawing::FOLD.shown(class::FOLD)) "docs" @if let Some(group) = group { " / " (group.title()) } }
                    nav aria-label="all docs" { (self.list()) }
                }
                // Past the menu, which is as long as there are pages.
                div.class::TEXT id=(MAIN) { (text) }
            }
            (Shell::end())
        };
        let title = format!("{title}, ink docs");
        let (site, route) = (self.site, self.route);
        Shell { site, route, title: &title, description, prose: true, card, stray: false, framed: Vec::new() }
            .page(body)
    }
}
