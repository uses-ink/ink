mod home;

use std::collections::BTreeMap;
use std::num::NonZeroU32;
use std::sync::Arc;

use model::{FileId, List, Lost, Picture, Report, Section, SectionId, Settings, Site, Tag, Writing, WritingId};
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
    /// Whether it can be searched.
    pub search: bool,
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
    /// The narrowest width copies of them are made in.
    pub narrowest: Option<NonZeroU32>,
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
    /// Orders the parts into a site: links resolved, lists sorted, the menu made.
    pub fn order(self, links: &Links, report: &mut Report) -> Site {
        let Self {
            settings,
            feed,
            search,
            placed,
            drafts,
            sections,
            home,
            footer,
            lost,
            style,
            pictures,
            narrowest,
            files,
            aliases,
            tags,
            lists,
        } = self;
        let mut tagged = tags.each();
        let mut writing = |placed: Placed, tags| {
            let lang = placed.lang(&sections, &settings);
            let Placed { text, form, route, title, look, updated } = placed;
            let (description, source, contents) = (text.description.clone(), text.path.clone(), text.contents);
            let section = source.parent().and_then(|folder| sections.id(&folder));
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
            feeds: Vec::new(),
            search,
            settings,
            home,
            series: series::Named(named).all(&writings),
            writings,
            drafts,
            sections,
            tags,
            index,
            pictures: pictures.into_iter().map(|picture| (picture.route.clone(), picture)).collect(),
            narrowest,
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
}
