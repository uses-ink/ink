//! The home page: its posts, and the pages and sections its header or itself names.

use model::{FileId, Form, Home, List, Listed, Report, Section, Settings, Writing};

use super::Parts;
use crate::assemble::link::Links;
use crate::assemble::text::{Resolved, Text};

impl Parts {
    /// The most entries a menu has. It is on every page, so a long one costs its length on each of them, and
    /// nobody reads it.
    const MENU: usize = 12;

    /// The pages that are in no section, by title.
    pub(super) fn pages(writings: &[Writing]) -> Vec<Listed> {
        let pages = writings.iter().filter(|writing| writing.section.is_none() && writing.form == Form::Page);
        let mut pages: Vec<_> = pages
            .map(|page| Listed {
                title: page.title.clone(),
                route: page.route.clone(),
                description: page.description.clone(),
                lang: page.lang.clone(),
            })
            .collect();
        pages.sort();
        pages
    }

    pub(super) fn home(
        readme: Option<Text<FileId>>,
        posts: List,
        pages: Vec<Listed>,
        sections: &[Section],
        settings: &Settings,
        links: &Links,
        report: &mut Report,
    ) -> Home {
        let tops = sections.iter().filter(|section| section.source.depth() == 0);
        let mut tops: Vec<Listed> = tops
            .map(|section| Listed {
                title: section.title.clone(),
                route: section.route.clone(),
                description: section.description.clone(),
                lang: section.lang.clone(),
            })
            .collect();
        tops.sort();
        let entries: Vec<Listed> = pages.into_iter().chain(tops).collect();
        let many = entries.len() > Self::MENU;
        let menu = entries.iter().filter(|_| !many).map(|entry| (entry.title.clone(), entry.route.clone())).collect();
        let bare = readme.is_none() && posts.ids().next().is_none();
        let list = if many || bare { entries } else { Vec::new() };
        let title = readme.as_ref().and_then(|r| r.title.clone()).filter(|title| *title != settings.title);
        let description = readme.as_ref().and_then(|r| r.description.clone());
        let look = readme.as_ref().and_then(|r| r.look).unwrap_or(settings.look);
        let (intro, image) = readme.map(|text| text.resolve(links, report)).unzip();
        Home { title, description, look, image: image.flatten(), intro: intro.map(Resolved::prose), posts, menu, list }
    }
}
