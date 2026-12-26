use model::{Key, Path, Route};
use pulldown_cmark::Options;
use site::Tree;

use super::{Folder, Program};
use crate::body::{Code, Mark, Tag, Turn};
use crate::config::{Config, Root};
use crate::field::Field;
use crate::front::Front;
use crate::pattern::{Filling, Pattern};
use crate::said::Said;
use crate::stand::{Stand, letter};
use crate::table::Value;

#[derive(Debug)]
pub struct Hugo;

impl Hugo {
    /// <https://gohugo.io/configuration/introduction/#project-configuration>
    const NAMES: [&'static str; 2] = ["hugo", "config"];
    const ENDS: [&'static str; 4] = ["toml", "yaml", "yml", "json"];
    /// <https://gohugo.io/configuration/introduction/#configuration-directory>: `hugo` builds for `production`.
    const FOLDERS: [&'static str; 2] = ["config/production", "config/_default"];
    /// <https://gohugo.io/content-management/organization/#index-pages-_indexmd>
    const INDEX: &'static str = "_index.";

    /// The setting a file of the folder is the text of: `params.fr.toml` is the `params` of the language `fr`.
    fn part(path: &Path) -> String {
        let (name, lang) = path.stem().split_once('.').unwrap_or((path.stem(), ""));
        match lang {
            _ if Self::NAMES.contains(&path.stem()) => String::new(),
            "" => name.to_owned(),
            lang if name == "languages" => format!("languages.{lang}"),
            lang => format!("languages.{lang}.{name}"),
        }
    }

    fn page(rest: &Path, front: &Front) -> Option<Stand> {
        let stand = Stand::page(rest, Some(front))?;
        // What is at the root is about the site, whatever day it was written.
        Some(if stand.to.depth() > 0 { stand.dated() } else { stand })
    }
}

impl Program for Hugo {
    fn known(&self, folder: Folder<'_>) -> bool {
        folder.set()
    }

    fn files(&self, tree: &Tree) -> Vec<(String, Path)> {
        let ends = |path: &Path| path.extension().is_some_and(|end| Self::ENDS.contains(&end.as_str()));
        let paths = || tree.iter().map(|(path, _)| path).filter(|path| ends(path));
        let parts = Self::FOLDERS.iter().flat_map(|folder| {
            paths().filter(|path| path.below(folder).is_some()).map(|path| (Self::part(path), path.clone()))
        });
        let roots = Self::NAMES.iter().flat_map(|name| Self::ENDS.iter().map(move |end| format!("{name}.{end}")));
        let root = roots.filter_map(|name| name.parse().ok()).find(|path| tree.get(path).is_some());
        parts.chain(root.map(|path| (String::new(), path))).collect()
    }

    fn read(&self, said: &mut Said, _: &Tree) -> Config {
        // https://gohugo.io/configuration/languages/: what is said of the first counts for its pages before the rest.
        let named = said.word(&["defaultContentLanguage"]);
        let first = named.clone().unwrap_or_else(|| "en".to_owned());
        let languages = said.keys("languages");
        said.lift(&format!("languages.{first}"));
        // https://gohugo.io/configuration/all/#contentdir and #staticdir
        let content = said.word(&["contentDir"]);
        let mut roots = vec![Root::new(content.as_deref().unwrap_or("content"))];
        for lang in &languages {
            let content = said.word(&[format!("languages.{lang}.contentDir")]);
            roots.push(content.and_then(|content| Root::new(&content)).map(|root| root.of(lang)));
        }
        let served = said.words(&["staticDir"]).unwrap_or_else(|| vec!["static".to_owned()]);
        roots.extend(served.iter().map(|folder| Root::new(folder).map(Root::served)));
        // https://gohugo.io/configuration/output-formats/#basename
        let feed = said.word(&["outputFormats.RSS.baseName"]).unwrap_or_else(|| "index".to_owned());
        // https://gohugo.io/configuration/all/, the author by https://gohugo.io/configuration/params/
        let mut own = said.own(&[
            (Key::Title, &["title"]),
            (Key::Description, &["params.description"]),
            (Key::Lang, &["locale", "languageCode"]),
            (Key::Author, &["params.author.name", "params.author", "author.name", "author"]),
            (Key::Timezone, &["timeZone"]),
        ]);
        own.or(Key::Lang, named.map(Value::Text));
        Config {
            own,
            site: said.url("baseURL"),
            // https://gohugo.io/configuration/markup/#hardwraps
            breaks: said.flag(&["markup.goldmark.renderer.hardWraps"]) == Some(true),
            // https://gohugo.io/configuration/permalinks/
            patterns: said.table("permalinks").into_iter().chain(said.table("permalinks.page")).collect(),
            feeds: vec![format!("{feed}.xml")],
            languages,
            first,
            roots: roots.into_iter().flatten().collect(),
            ..Config::default()
        }
    }

    fn stand(&self, path: &Path, front: Option<&Front>, folder: Folder<'_>) -> Option<Stand> {
        let (rest, root) = folder.config.below(path)?;
        if root.served {
            return Some(Stand::at(rest));
        }
        // To ink a name that begins with `_` is private, and to Hugo it is one like others.
        let open = |part: &str| {
            if part.starts_with(Self::INDEX) { part.to_owned() } else { part.trim_start_matches('_').to_owned() }
        };
        let rest = rest.parts().map(open).collect::<Vec<_>>().join("/").parse::<Path>().ok()?;
        // `about.fr.md` is `about.md` in French: https://gohugo.io/content-management/multilingual/#translate-your-content
        let named = rest
            .stem()
            .split_once('.')
            .filter(|(_, lang)| folder.config.languages.iter().any(|known| known.eq_ignore_ascii_case(lang)))
            .filter(|_| front.is_some());
        let lang = root.lang.as_deref().or(named.map(|(_, lang)| lang)).filter(|lang| *lang != folder.config.first);
        let plain = named.map_or_else(|| Some(rest.clone()), |(stem, _)| rest.sibling(&format!("{stem}.md")))?;
        let stand = front.map_or_else(|| Some(Stand::at(plain.clone())), |front| Self::page(&plain, front))?;
        Some(if let Some(lang) = lang { stand.under(&lang.to_lowercase().parse().ok()?) } else { stand })
    }

    /// <https://gohugo.io/configuration/permalinks/#tokens>
    fn route(&self, stand: &Stand, front: &Front, config: &Config) -> Option<Route> {
        let folders = stand.folders(|name| self.spelled(name));
        let section = folders.first().map_or("", String::as_str);
        // Its name whole: Hugo keeps a date in it.
        let Some(pattern) = front.address.as_deref().or_else(|| config.patterns.get(section).map(String::as_str))
        else {
            return stand.address(front.slug.as_deref().unwrap_or(&stand.name), |name| self.spelled(name));
        };
        let name = self.spelled(&stand.name);
        let title = front.title.as_ref().map_or_else(|| name.clone(), |title| self.spelled(&title.replace('/', "-")));
        let slug = front.slug.as_ref().map(|slug| self.spelled(slug));
        let day = front.day.or_else(|| stand.day());
        Pattern::read(pattern)?.fill(&Filling { day, name, title, slug, folders, ..Filling::default() })
    }

    /// A dash for blanks unless one stands there, and nothing for other signs, as in `helpers.Sanitize`:
    /// <https://gohugo.io/functions/urls/urlize/>
    fn spelled(&self, name: &str) -> String {
        let mut spelled = String::new();
        let mut blank = false;
        for c in name.chars() {
            if letter(c) || "./\\_+~-@".contains(c) {
                if blank && c != '-' {
                    spelled.push('-');
                }
                blank = false;
                spelled.push(c);
            } else {
                blank |= c.is_whitespace() && !spelled.is_empty() && !spelled.ends_with('-');
            }
        }
        spelled.to_lowercase()
    }

    /// <https://gohugo.io/content-management/front-matter/#fields>, the days in the order of
    /// <https://gohugo.io/configuration/front-matter/#dates>, the pictures by <https://gohugo.io/templates/embedded/#open-graph>
    fn names(&self, field: Field) -> &'static [&'static str] {
        match field {
            Field::Own(Key::Date) => &["publishDate", "pubDate", "published", "lastmod", "modified"],
            Field::Own(Key::Updated) => &["lastmod", "modified"],
            Field::Own(Key::Description) => &["summary"],
            Field::Own(Key::Contents) => &["toc"],
            Field::Own(Key::Image) => &["images"],
            Field::Filed => &["categories"],
            Field::Slug => &["slug"],
            Field::Address => &["url"],
            _ => &[],
        }
    }

    /// <https://gohugo.io/shortcodes/ref/>
    fn named(&self) -> bool {
        true
    }

    /// <https://gohugo.io/content-management/markdown-attributes/>
    fn options(&self) -> Options {
        Options::ENABLE_HEADING_ATTRIBUTES
    }

    /// <https://gohugo.io/content-management/shortcodes/#notation>
    fn marks(&self) -> &'static [Mark] {
        &[Mark::Angled, Mark::Percent]
    }

    /// Those Hugo brings along: <https://gohugo.io/shortcodes/>
    fn turn(&self, _: Mark, inside: &str) -> Turn {
        Tag::read(inside).map_or(Turn::Leave, |tag| match (tag.name.as_str(), tag.closes) {
            ("figure", false) => Turn::figure(&tag),
            ("ref" | "relref", false) => tag.either("path").map_or(Turn::Leave, Turn::place),
            // https://gohugo.io/shortcodes/param/
            ("param", false) => tag.first().map_or(Turn::Leave, |name| Turn::Said(name.to_owned())),
            ("highlight", false) => Turn::Code(Code::of(&tag)),
            ("details", false) => Turn::Under(tag.named("summary").unwrap_or("Details").to_owned()),
            ("comment", false) => Turn::Drop,
            ("vimeo", false) => Turn::film("https://vimeo.com/", &tag),
            ("youtube", false) => Turn::film(Turn::YOUTUBE, &tag),
            ("gist", false) => {
                // The first word is whose it is, and may be left out.
                let words: Vec<&str> = tag.words().take(2).collect();
                if words.is_empty() { Turn::Leave } else { Turn::web("https://gist.github.com/", &words.join("/")) }
            }
            _ => Turn::Leave,
        })
    }
}
