use model::{Key, Path, Route};
use pulldown_cmark::Options;
use site::Tree;

use super::{Folder, Program};
use crate::body::{Mark, Turn};
use crate::config::{Config, Root};
use crate::field::Field;
use crate::front::Front;
use crate::said::Said;
use crate::stand::Stand;

#[derive(Debug)]
pub struct Obsidian;

impl Program for Obsidian {
    /// <https://help.obsidian.md/configuration-folder>
    fn known(&self, folder: Folder<'_>) -> bool {
        folder.has(".obsidian/")
    }

    fn hidden(&self) -> &'static [&'static str] {
        &[".obsidian/app.json", ".obsidian/templates.json", ".obsidian/daily-notes.json"]
    }

    fn files(&self, tree: &Tree) -> Vec<(String, Path)> {
        let paths = self.hidden().iter().filter_map(|name| name.parse::<Path>().ok());
        paths.filter(|path| tree.get(path).is_some()).map(|path| (path.stem().to_owned(), path)).collect()
    }

    /// A line that ends: <https://help.obsidian.md/syntax#Line+breaks>, templates: <https://help.obsidian.md/plugins/templates>,
    /// daily notes: <https://help.obsidian.md/plugins/daily-notes>
    fn read(&self, said: &mut Said, _: &Tree) -> Config {
        let mut folder = |place: &str| said.word(&[place])?.trim_matches('/').parse().ok();
        let (forms, diary) = (folder("templates.folder"), folder("daily-notes.folder"));
        let breaks = said.flag(&["app.strictLineBreaks"]) != Some(true);
        // The rest is about writing in it, and not about what is written.
        for name in ["app", "templates", "daily-notes"] {
            said.whole(name);
        }
        Config { breaks, forms, diary, roots: Root::new("").into_iter().collect(), ..Config::default() }
    }

    fn stand(&self, path: &Path, _: Option<&Front>, folder: Folder<'_>) -> Option<Stand> {
        let form = folder.config.forms.as_ref().is_some_and(|forms| path.below(forms.as_str()).is_some());
        (!form).then(|| Stand::at(path.clone()).dated())
    }

    /// A link in a property is what it leads to: <https://help.obsidian.md/properties#Text>
    fn said<'a>(&self, text: &'a str) -> &'a str {
        let link = text.trim().strip_prefix("[[").and_then(|text| text.strip_suffix("]]"));
        link.filter(|link| !link.contains("[[")).map_or(text, |link| link.split('|').next().unwrap_or(link))
    }

    /// <https://help.obsidian.md/publish/permalinks>
    fn route(&self, _: &Stand, front: &Front, _: &Config) -> Option<Route> {
        front.address.as_ref().and_then(|own| format!("/{}/", own.trim_matches('/')).parse().ok())
    }

    /// <https://help.obsidian.md/properties#Default+properties> and `#Properties+for+Obsidian+Publish`. What it calls aliases are
    /// names of a note, and no addresses.
    fn names(&self, field: Field) -> &'static [&'static str] {
        match field {
            Field::Own(Key::Tags) => &["tag"],
            Field::Own(Key::Image) => &["cover"],
            Field::Names => &["aliases", "alias"],
            Field::Address => &["permalink"],
            _ => &[],
        }
    }

    fn options(&self) -> Options {
        Options::ENABLE_WIKILINKS
    }

    /// <https://help.obsidian.md/syntax#Comments> and `#Bold,+italics,+highlights`
    fn marks(&self) -> &'static [Mark] {
        &[Mark::Comment, Mark::Pen]
    }

    fn turn(&self, mark: Mark, words: &str) -> Turn {
        let whole = !words.is_empty() && words.trim() == words && !words.contains(['\n', '=']) && !words.contains("%%");
        match mark {
            Mark::Comment => Turn::Put(String::new()),
            Mark::Pen if whole => Turn::Put(format!("**{words}**")),
            _ => Turn::Leave,
        }
    }
}
