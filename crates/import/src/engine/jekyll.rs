mod collection;
mod extension;
mod given;

use std::collections::BTreeMap;

use model::{Key, Path, Route, Special};
use pulldown_cmark::Options;
use site::{Named, Tree};

use super::{Folder, Program, liquid};
use crate::body::{Mark, Turn};
use crate::config::{Config, Root};
use crate::field::Field;
use crate::front::Front;
use crate::pattern::{Filling, Pattern};
use crate::said::Said;
use crate::stand::Stand;
use crate::table::Value;

#[derive(Debug)]
pub struct Jekyll;

impl Jekyll {
    /// The folder of posts, of which each folder may have its own: <https://jekyllrb.com/docs/posts/>
    pub const POSTS: &'static str = "_posts";
    const DRAFTS: &'static str = "_drafts";
    /// <https://jekyllrb.com/docs/permalinks/#built-in-formats>, the first being the one when nothing is said.
    const NAMED: [(&'static str, &'static str); 4] = [
        ("date", "/:categories/:year/:month/:day/:title:output_ext"),
        ("pretty", "/:categories/:year/:month/:day/:title/"),
        ("ordinal", "/:categories/:year/:y_day/:title:output_ext"),
        ("none", "/:categories/:title:output_ext"),
    ];
    /// <https://jekyllrb.com/docs/permalinks/#collections>
    const COLLECTION: &'static str = "/:collection/:path:output_ext";

    fn pattern(text: &str) -> Option<Pattern> {
        let named = Self::NAMED.iter().find(|(name, _)| *name == text).map(|(_, pattern)| *pattern);
        Pattern::read(named.unwrap_or(text))
    }
}

impl Program for Jekyll {
    fn known(&self, folder: Folder<'_>) -> bool {
        folder.config.found() || folder.tree.iter().any(|(path, _)| path.below(Self::POSTS).is_some())
    }

    /// <https://jekyllrb.com/docs/configuration/>
    fn files(&self, tree: &Tree) -> Vec<(String, Path)> {
        super::program::first(tree, &["_config.yml", "_config.yaml", "_config.toml"])
    }

    fn read(&self, said: &mut Said, _: &Tree) -> Config {
        // https://jekyllrb.com/docs/collections/
        let made = said.whole("collections");
        let defaults = said.whole("defaults");
        let mut patterns = given::patterns(&defaults, &made);
        // https://jekyllrb.com/docs/configuration/options/#global-configuration, `exclude`
        let rules = given::excluded(said).chain(defaults.items().iter().filter_map(given::rule)).collect();
        let mut collections = BTreeMap::new();
        for (name, one) in made.entries() {
            // One whose addresses do not name it holds pages of the site itself.
            let pattern = patterns.get(name).map_or(Self::COLLECTION, String::as_str);
            let named = pattern.contains(":collection") || pattern.contains(name.as_str());
            collections
                .extend((one.at(&["output"]).and_then(Value::flag) == Some(true)).then(|| (name.clone(), named)));
        }
        // https://jekyllrb.com/docs/configuration/options/#global-configuration: a folder that is let in has pages that say where
        // they are, for its name is no part of an address anybody wants.
        let included = said.words(&["include"]).unwrap_or_default();
        let included = included
            .iter()
            .map(|name| name.trim_matches('/'))
            .filter(|name| ![Self::POSTS, Self::DRAFTS].contains(name));
        for name in included.filter_map(|name| name.strip_prefix('_')) {
            patterns.entry(name.to_owned()).or_insert_with(|| format!("/_{name}/:path:output_ext"));
            collections.entry(name.to_owned()).or_insert(false);
        }
        let source = said.word(&["source"]).unwrap_or_default();
        let inner = said.word(&["collections_dir"]).map(|inner| format!("{source}/{inner}"));
        Config {
            // The last of them by https://github.com/jekyll/jekyll-seo-tag/blob/master/docs/usage.md
            own: said.own(&[
                (Key::Title, &["title"]),
                (Key::Description, &["description", "tagline"]),
                (Key::Lang, &["lang", "locale", "language"]),
                (Key::Author, &["author.name", "author"]),
                (Key::Timezone, &["timezone"]),
            ]),
            site: said.url("url"),
            path: said.word(&["baseurl"]),
            roots: [Some(source), inner].iter().flatten().filter_map(|folder| Root::new(folder)).collect(),
            // https://kramdown.gettalong.org/options.html
            breaks: said.flag(&["kramdown.hard_wrap"]) == Some(true),
            pattern: said.word(&["permalink"]),
            patterns,
            rules,
            collections,
            // https://github.com/jekyll/jekyll-feed#optional-configuration-options
            feeds: said.words(&["feed.path"]).unwrap_or_default(),
            ..Config::default()
        }
    }

    fn stand(&self, path: &Path, front: Option<&Front>, folder: Folder<'_>) -> Option<Stand> {
        let (path, _) = folder.config.below(path)?;
        let first = path.parts().next()?;
        if let Some((name, named)) =
            first.strip_prefix('_').and_then(|name| folder.config.collections.get_key_value(name))
        {
            return collection::stand(&path.below(first)?, front, name, *named);
        }
        let written = |part: &&str| *part != Self::POSTS && *part != Self::DRAFTS;
        let to: Path = path.parts().filter(written).collect::<Vec<_>>().join("/").parse().ok()?;
        let has = |folder: &str| path.parts().any(|part| part == folder);
        let to = match front {
            _ if to.is_private() => return None,
            None => return Some(Stand::at(to)),
            // One spelling of the extension: ink knows a home page by its whole name.
            Some(_) => to.sibling(&format!("{}.md", to.stem()))?,
        };
        // A post is filed under the folders above the one of posts, and not under those in it.
        let above = path.parts().take_while(written).count();
        if has(Self::DRAFTS) {
            return Some(Stand::at(to).dated().drafted().filed(above));
        }
        if has(Self::POSTS) {
            return Some(Stand::at(to).dated().filed(above));
        }
        // Without front matter it is no page to Jekyll, but for the readme of a folder that has no other home page.
        let beside = |other: Path| other.parent() == path.parent() && other.stem() == "index";
        let index = |other: &Path| folder.config.below(other).is_some_and(|(other, _)| beside(other));
        let read = || Special::of(&to) == Some(Special::Readme) && !folder.tree.iter().any(|(other, _)| index(other));
        (front.is_some_and(|front| front.given) || read()).then(|| Stand::at(to))
    }

    /// <https://jekyllrb.com/docs/permalinks/#placeholders>
    fn route(&self, stand: &Stand, front: &Front, config: &Config) -> Option<Route> {
        let above = stand.folders(str::to_owned);
        let named = front.slug.as_deref().unwrap_or_else(|| Named::undated(&stand.name));
        let slug = liquid::dashed(named, "").to_lowercase();
        let filling = Filling {
            day: front.day.or_else(|| stand.day()),
            title: self.spelled(named),
            name: slug.clone(),
            slug: Some(slug),
            ..Filling::default()
        };
        let own = front.address.as_deref();
        if let Some(among) = &stand.among {
            let folders = above.into_iter().skip_while(|folder| folder == among).collect();
            let pattern = own.or_else(|| config.patterns.get(among).map(String::as_str)).unwrap_or(Self::COLLECTION);
            let filling = Filling { name: stand.name.clone(), folders, among: Some(among.clone()), ..filling };
            return Self::pattern(pattern)?.fill(&filling);
        }
        let posts = config.patterns.get("posts").filter(|_| stand.dated).or(config.pattern.as_ref());
        let pattern = Self::pattern(posts.map_or(Self::NAMED[0].0, String::as_str))?;
        if own.is_none() && !stand.dated {
            let end = if pattern.closes() { "/" } else { ".html" };
            return format!("/{}{end}", [above, vec![stand.name.clone()]].concat().join("/")).parse().ok();
        }
        // In small letters: https://jekyllrb.com/docs/posts/#categories
        let folders = above.iter().chain(&front.filed).map(|name| name.to_lowercase()).collect();
        own.map_or(Some(pattern), Self::pattern)?.fill(&Filling { folders, ..filling })
    }

    fn spelled(&self, name: &str) -> String {
        liquid::dashed(name, "._~!$&'()+,;=@")
    }

    /// <https://jekyllrb.com/docs/front-matter/>, `image` by jekyll-seo-tag and `redirect_from` by
    /// <https://github.com/jekyll/jekyll-redirect-from#redirect-from>
    fn names(&self, field: Field) -> &'static [&'static str] {
        match field {
            Field::Own(Key::Tags) => &["tag"],
            Field::Own(Key::Description) => &["excerpt"],
            Field::Own(Key::Contents) => &["toc"],
            Field::Own(Key::Aliases) => &["redirect_from"],
            Field::Filed => &["categories", "category"],
            Field::Slug => &["slug"],
            Field::Address => &["permalink"],
            _ => &[],
        }
    }

    /// <https://kramdown.gettalong.org/syntax.html#specifying-a-header-id>
    fn options(&self) -> Options {
        Options::ENABLE_HEADING_ATTRIBUTES
    }

    /// Liquid, and <https://kramdown.gettalong.org/syntax.html#attribute-list-definitions>
    fn marks(&self) -> &'static [Mark] {
        &[Mark::Run, Mark::Show, Mark::Extension, Mark::Attribute]
    }

    fn turn(&self, mark: Mark, inside: &str) -> Turn {
        match mark {
            // The end of an extension that is not turned stays with it.
            Mark::Attribute if inside.starts_with('/') => Turn::Leave,
            Mark::Attribute => Turn::Put(String::new()),
            Mark::Extension => extension::read(inside),
            _ => liquid::read(inside),
        }
    }
}
