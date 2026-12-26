use model::{Key, Path, Route};
use pulldown_cmark::Options;
use site::{Named, Tree};

use super::{Folder, Hiding, Program, hugo};
use crate::body::{Mark, Tag, Turn};
use crate::config::{Config, Root};
use crate::field::Field;
use crate::front::Front;
use crate::rule::Rule;
use crate::said::Said;
use crate::stand::Stand;
use crate::table::Value;

#[derive(Debug)]
pub struct Zola;

impl Program for Zola {
    fn known(&self, folder: Folder<'_>) -> bool {
        folder.config.address().is_some() && folder.set()
    }

    /// <https://www.getzola.org/documentation/getting-started/configuration/>
    fn files(&self, tree: &Tree) -> Vec<(String, Path)> {
        super::program::first(tree, &["zola.toml", "config.toml"])
    }

    fn read(&self, said: &mut Said, tree: &Tree) -> Config {
        let languages = said.keys("languages");
        let first = said.word(&["default_language"]);
        said.lift(&format!("languages.{}", first.as_deref().unwrap_or("en")));
        let feeds = said.flag(&["generate_feeds", "generate_feed"]) == Some(true);
        let names = said.words(&["feed_filenames", "feed_filename"]).unwrap_or_else(|| vec!["atom.xml".to_owned()]);
        let mut own =
            said.own(&[(Key::Title, &["title"]), (Key::Description, &["description"]), (Key::Author, &["author"])]);
        own.say(Key::Lang, first.clone().map(Value::Text));
        Config {
            own,
            site: said.url("base_url"),
            feeds: if feeds { names } else { Vec::new() },
            // https://www.getzola.org/documentation/getting-started/configuration/, `ignored_content`
            rules: Rule::globs(said, &["ignored_content"]).chain(Rule::sections(self, tree)).collect(),
            languages,
            first: first.unwrap_or_else(|| "en".to_owned()),
            // https://www.getzola.org/documentation/getting-started/directory-structure/
            roots: [Root::new("content"), Root::new("static").map(Root::served)].into_iter().flatten().collect(),
            ..Config::default()
        }
    }

    /// <https://www.getzola.org/documentation/content/page/#output-paths>: a day in a name may have `_` after it.
    fn stand(&self, path: &Path, front: Option<&Front>, folder: Folder<'_>) -> Option<Stand> {
        let stand = hugo::Hugo.stand(path, front, folder)?;
        let dashed = stand.to.name().replacen('_', "-", 1);
        let dated = stand.day().is_none() && front.is_some() && Named::undated(&dashed) != dashed;
        if dated { Some(Stand { to: stand.to.sibling(&dashed)?, ..stand }) } else { Some(stand) }
    }

    fn route(&self, stand: &Stand, front: &Front, _: &Config) -> Option<Route> {
        if let Some(own) = &front.address {
            return format!("/{}/", own.trim_matches('/')).parse().ok();
        }
        let dashed = stand.name.replacen('_', "-", 1);
        let name = [stand.name.as_str(), dashed.as_str()].into_iter().map(|name| (name, Named::undated(name)));
        let name = name.into_iter().find(|(name, plain)| name != plain).map_or(stand.name.as_str(), |(_, plain)| plain);
        stand.address(front.slug.as_deref().unwrap_or(name), |name| self.spelled(name))
    }

    /// <https://www.getzola.org/documentation/content/page/#front-matter>
    fn names(&self, field: Field) -> &'static [&'static str] {
        match field {
            Field::Own(Key::Tags) => &["taxonomies.tags"],
            Field::Filed => &["taxonomies.categories"],
            Field::Slug => &["slug"],
            Field::Address => &["path"],
            _ => &[],
        }
    }

    /// <https://www.getzola.org/documentation/content/section/#front-matter>
    fn hides(&self) -> &'static [Hiding] {
        &[("render", Value::denies), ("extra.password", Value::holds)]
    }

    /// <https://www.getzola.org/documentation/content/linking/#heading-id-and-anchor-insertion>
    fn options(&self) -> Options {
        Options::ENABLE_HEADING_ATTRIBUTES
    }

    /// Those it brought along until 0.17: <https://github.com/getzola/zola/blob/master/CHANGELOG.md>
    fn turn(&self, _: Mark, inside: &str) -> Turn {
        Tag::call(inside).map_or(Turn::Leave, |tag| match (tag.name.as_str(), tag.named("id"), tag.named("url")) {
            ("youtube", Some(id), _) => Turn::youtube(id),
            ("vimeo", Some(id), _) => Turn::web("https://vimeo.com/", id),
            ("gist", _, Some(url)) => Turn::web(url, ""),
            _ => Turn::Leave,
        })
    }
}
