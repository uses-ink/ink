mod menu;

use model::{Artifacts, Emit, Failed, Media, Report, Route, Section, Site, Writing};
use site::{Body, Scope};
use unspliced::{Render, html};

use crate::Home;
use crate::docs::menu::{Group, Menu};
use crate::generated::drawing;
use crate::preview::Previews;
use crate::sheet::class;
use crate::shell::{MAIN, Shell};

/// The docs: groups of pages by what one wants to do, each a folder with a first page of its own.
pub struct Docs;

impl Docs {
    /// The groups in the order one who is new reads them, each with its pages, all by the last part of their address: a
    /// new page goes here too, and a test says so.
    pub const TREE: &[(&str, &[&str])] = &[
        ("start", &["join", "first", "moving", "program"]),
        ("write", &["markdown", "pictures", "drafts", "lines", "code"]),
        ("send", &["scp", "rsync", "git", "others", "answers"]),
        ("site", &["folder", "looks", "css", "settings", "domain"]),
        ("care", &["undo", "computers", "invites", "kept", "leaving"]),
        ("readers", &["follow", "stats"]),
        ("help", &["post", "key", "signup", "commands", "report"]),
    ];

    /// The one on how to write a first post.
    pub fn first() -> Route {
        Route::file("docs/start/first").paged().unwrap_or_else(Route::home)
    }

    /// The one on what a writer can take with them.
    pub fn yours() -> Route {
        Route::file("docs/care/leaving").paged().unwrap_or_else(Route::home)
    }

    /// The groups, with what no order is known of last.
    fn groups(site: &Site) -> Vec<Group<'_>> {
        let last = |known: Option<usize>| known.unwrap_or(usize::MAX);
        let mut groups: Vec<Group<'_>> = Vec::new();
        for (id, section) in site.sections.iter().enumerate().filter(|(_, section)| section.route != Home::docs()) {
            let mine = |page: &&Writing| page.section.is_some_and(|section| section.0 == id);
            let mut pages: Vec<&Writing> = site.writings.iter().filter(mine).collect();
            let order = Self::TREE.iter().find(|(name, _)| Some(*name) == section.route.name());
            pages.sort_by_key(|page| {
                last(order.and_then(|(_, order)| order.iter().position(|name| Some(*name) == page.route.name())))
            });
            groups.push(Group { section, pages });
        }
        groups.sort_by_key(|group| {
            last(Self::TREE.iter().position(|(name, _)| Some(*name) == group.section.route.name()))
        });
        groups
    }

    /// Boxes that lead on, each with a line on what is behind it.
    fn topics<'a>(topics: Vec<(&'a Route, &'a str, Option<&'a str>)>) -> impl Render {
        html! {
            nav.class::TOPICS aria-label="what is in here" {
                @for (route, title, description) in &topics {
                    a.class::TOPIC href=(*route) {
                        b { (*title) }
                        @if let Some(description) = description { span { (description) } }
                    }
                }
            }
        }
    }

    /// What a page is called, with a crayon run under it.
    fn title(title: &str) -> impl Render {
        html! { h1 { (title) (drawing::WORDS.stretched(class::STREAK)) } }
    }

    /// The first page of all, which shows the groups.
    fn index(site: &Site, section: &Section, groups: &[Group<'_>], card: Option<Route>) -> String {
        let topics = Self::topics(
            groups
                .iter()
                .map(|group| (&group.section.route, group.title(), group.section.description.as_deref()))
                .collect(),
        );
        let body = html! {
            main.class::INDEX id=(MAIN) {
                article {
                    (Self::title(section.title.as_str()))
                    @if let Some(intro) = &section.intro { (Body::new(intro, site, section.look, Scope::Main)) }
                }
                (topics)
            }
            (Shell::end())
        };
        let (route, title, description) = (&section.route, "ink docs", section.description.as_deref());
        Shell { site, route, title, description, prose: true, card, stray: false, framed: Vec::new() }.page(body)
    }

    /// The first page of a group.
    fn group(menu: &Menu<'_>, group: &Group<'_>, card: Option<Route>) -> String {
        let Group { section, pages } = group;
        let topics = Self::topics(
            pages.iter().map(|page| (&page.route, page.title.as_str(), page.description.as_deref())).collect(),
        );
        let text = html! {
            article {
                (Self::title(group.title()))
                @if let Some(intro) = &section.intro { (Body::new(intro, menu.site, section.look, Scope::Main)) }
            }
            (topics)
        };
        menu.page(group.title(), section.description.as_deref(), card, text)
    }

    fn page(menu: &Menu<'_>, page: &Writing, [before, after]: [Option<&&Writing>; 2], card: Option<Route>) -> String {
        let text = html! {
            article {
                (Self::title(page.title.as_str()))
                (Body::new(&page.doc, menu.site, page.look, Scope::Main))
            }
            nav.class::STEPS aria-label="before and after" {
                @if let Some(before) = before { a href=(&before.route) { small { "before" } (before.title.as_str()) } }
                @if let Some(after) = after { a.class::AFTER href=(&after.route) { small { "next" } (after.title.as_str()) } }
            }
        };
        menu.page(page.title.as_str(), page.description.as_deref(), card, text)
    }
}

impl Emit for Docs {
    fn emit(&self, site: &Site, out: &mut Artifacts, _: &mut Report) -> exn::Result<(), Failed> {
        let groups = Self::groups(site);
        let pages: Vec<&Writing> = groups.iter().flat_map(|group| group.pages.iter().copied()).collect();
        let titles = groups.iter().map(Group::title).chain(pages.iter().map(|page| page.title.as_str()));
        let titles: Vec<&str> = ["ink docs"].into_iter().chain(titles).collect();
        let mut cards = Previews::draw(site, &titles, out)?.into_iter();
        let index = cards.next().flatten();
        for section in site.sections.iter().filter(|section| section.route == Home::docs()) {
            let text = Self::index(site, section, &groups, index.clone());
            out.put(section.route.clone(), Media::Html, text.into_bytes())?;
        }
        for group in &groups {
            let route = &group.section.route;
            let text = Self::group(&Menu { site, groups: &groups, route }, group, cards.next().flatten());
            out.put(route.clone(), Media::Html, text.into_bytes())?;
        }
        for (at, page) in pages.iter().enumerate() {
            let near = [at.checked_sub(1), at.checked_add(1)].map(|at| at.and_then(|at| pages.get(at)));
            let menu = Menu { site, groups: &groups, route: &page.route };
            let text = Self::page(&menu, page, near, cards.next().flatten());
            out.put(page.route.clone(), Media::Html, text.into_bytes())?;
        }
        Ok(())
    }
}
