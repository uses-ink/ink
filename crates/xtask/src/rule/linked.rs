use std::path::{Component, Path};

use pulldown_cmark::{Event, Parser, Tag};

use super::Rule;
use crate::repo::Repo;

/// What a document of the repository links to beside it is there.
pub struct Linked;

impl Linked {
    /// Its pages are for ink, which looks at their links itself: what writers are told, and what tests build.
    const SITES: &str = "crates/";

    /// The files a text links to or shows, as it writes them, with where each is said.
    fn links(text: &str) -> impl Iterator<Item = (usize, String)> {
        let events = Parser::new(text).into_offset_iter();
        let links = events.filter_map(|(event, at)| match event {
            Event::Start(Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. }) => Some((at.start, dest_url)),
            _ => None,
        });
        links.filter_map(|(at, to)| {
            let file = to.split_once('#').map_or(&*to, |(file, _)| file);
            let beside = !file.is_empty() && !file.starts_with("mailto:") && !file.contains("://");
            beside.then(|| (text.get(..at).unwrap_or_default().matches('\n').count() + 1, file.to_owned()))
        })
    }

    /// Where a link of this file leads, from the root of the repository; nowhere when it climbs out.
    fn target(from: &str, to: &str) -> Option<String> {
        let mut parts: Vec<&str> = from.split('/').collect();
        parts.pop();
        for part in Path::new(to).components() {
            match part {
                Component::ParentDir => {
                    parts.pop()?;
                }
                Component::Normal(name) => parts.push(name.to_str()?),
                Component::CurDir => {}
                Component::RootDir | Component::Prefix(_) => return None,
            }
        }
        Some(parts.join("/"))
    }
}

impl Rule for Linked {
    const NAME: &'static str = "linked";

    fn breaches(repo: &Repo) -> Vec<(String, String)> {
        let own = repo.ending(".md").filter(|(name, _)| !name.starts_with(Self::SITES));
        let links = own.flat_map(|(name, text)| Self::links(text).map(move |(line, to)| (name, line, to)));
        let lost = links.filter(|(name, _, to)| !Self::target(name, to).is_some_and(|target| repo.has(&target)));
        lost.map(|(name, line, to)| (format!("{name}:{line}"), format!("{to} is not there"))).collect()
    }
}
