use std::collections::BTreeMap;
use std::sync::Arc;

use model::{
    FileId, Form, Home, List, Listed, Lost, Picture, Report, Section, SectionId, Settings, Site, Tag, Writing,
    WritingId,
};
use rayon::prelude::*;

use super::alias::Aliases;
use super::link::Links;
use super::list::Lists;
use super::section::Sections;
use super::series;
use super::tag::Tags;
use super::text::{Resolved, Text};
use super::writing::Placed;

/// Everything assembly found, ready to be ordered into a site.
pub struct Parts {
    /// Root settings.
    pub settings: Settings,
    /// Whether the site has a feed.
    pub feed: bool,
    /// Writings at their routes.
    pub placed: Vec<Placed>,
    /// Drafts at theirs.
    pub drafts: Vec<Placed>,
    /// Sections.
    pub sections: Sections,
    /// The root readme.
    pub home: Option<Text<FileId>>,
    /// The footer's text.
    pub footer: Option<Text<FileId>>,
    /// What the page for lost addresses says.
    pub lost: Option<Text<FileId>>,
    /// The writer's CSS.
    pub style: Option<Arc<str>>,
    /// Pictures.
    pub pictures: Vec<Picture>,
    /// Files to take home.
    pub files: Vec<model::File>,
    /// Old addresses and where they lead.
    pub aliases: Aliases,
    /// Tags.
    pub tags: Tags,
    /// Lists.
    pub lists: Lists,
}

impl Parts {
    /// The most entries a menu has. It is on every page, so a long one costs its length on each of them, and
    /// nobody reads it.
    const MENU: usize = 12;

    /// Orders the parts into a site: links resolved, lists sorted, the menu made.
    pub fn order(self, links: &Links, report: &mut Report) -> Site {
        let Self {
            settings,
            feed,
            placed,
            drafts,
            sections,
            home,
            footer,
            lost,
            style,
            pictures,
            files,
            aliases,
            tags,
            lists,
        } = self;
        let mut tagged = tags.each();
        let mut writing = |placed: Placed, tags| {
            let lang = placed.lang(&sections, &settings);
            let Placed { text, form, route, title, look, updated } = placed;
            let (description, source) = (text.description.clone(), text.path.clone());
            let section = source.parent().and_then(|folder| sections.id(&folder));
            let contents = text.contents;
            let (resolved, image) = text.resolve(links, report);
            // Most of the work, and it asks nothing of any other: left for who is free.
            move || {
                let doc = resolved.prose();
                Writing {
                    form,
                    updated,
                    contents,
                    route,
                    title,
                    description,
                    section,
                    source,
                    look,
                    lang,
                    tags,
                    image,
                    doc,
                }
            }
        };
        let named = placed.iter().map(|placed| placed.text.series.clone()).collect();
        let writings = placed.into_iter().enumerate();
        let writings: Vec<_> =
            writings.map(|(n, placed)| writing(placed, tagged.remove(&WritingId(n)).unwrap_or_default())).collect();
        let writings: Vec<Writing> = writings.into_par_iter().map(|fill| fill()).collect();
        let drafts = drafts.into_iter().map(|draft| writing(draft, Vec::new())()).collect();
        let sections = Self::sections(sections, lists.sections, &settings, links, report);
        let pages = Self::pages(&writings);
        let home = Self::home(home, lists.home, pages, &sections, &settings, links, report);
        let index = tags.index;
        let tags = tags.list.into_iter().zip(lists.tags).map(|(tag, list)| Tag { name: tag.name, list }).collect();
        Site {
            feed,
            settings,
            home,
            series: series::Named(named).all(&writings),
            writings,
            drafts,
            sections,
            tags,
            index,
            pictures: pictures.into_iter().map(|picture| (picture.route.clone(), picture)).collect(),
            cards: BTreeMap::new(),
            files,
            style,
            footer: footer.map(|text| text.resolve(links, report).0.prose()),
            lost: lost.map(|text| {
                let title = text.title.clone();
                Lost { title, intro: text.resolve(links, report).0.prose() }
            }),
            aliases: aliases.0,
        }
    }

    fn sections(
        found: Sections,
        lists: Vec<List>,
        settings: &Settings,
        links: &Links,
        report: &mut Report,
    ) -> Vec<Section> {
        let mut titled: Vec<(String, SectionId, Option<SectionId>)> =
            found.iter().enumerate().map(|(n, s)| (s.title.clone(), SectionId(n), s.parent)).collect();
        titled.sort();
        let mut children: BTreeMap<SectionId, Vec<SectionId>> = BTreeMap::new();
        for (_, id, parent) in titled {
            if let Some(parent) = parent {
                children.entry(parent).or_default().push(id);
            }
        }
        let list = found.into_list().into_iter().zip(lists).enumerate().map(|(n, (section, writings))| {
            let id = SectionId(n);
            let description = section.readme.as_ref().and_then(|r| r.description.clone());
            let (intro, image) = section.readme.map(|text| text.resolve(links, report)).unzip();
            Section {
                route: section.route,
                title: section.title,
                description,
                look: section.look.unwrap_or(settings.look),
                lang: section.lang.or_else(|| settings.lang.clone()),
                image: image.flatten(),
                intro: intro.map(Resolved::prose),
                children: children.remove(&id).unwrap_or_default(),
                writings,
                source: section.source,
            }
        });
        list.collect()
    }

    /// The pages that are in no section, by title.
    fn pages(writings: &[Writing]) -> Vec<Listed> {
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

    fn home(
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
