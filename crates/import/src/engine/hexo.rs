use model::{Key, Media, Path, Route};
use site::{Named, Tree};

use super::{Folder, Program};
use crate::body::{Cited, Code, Mark, Tag, Turn};
use crate::config::{Config, Root};
use crate::field::Field;
use crate::front::Front;
use crate::pattern::{Filling, Pattern};
use crate::rule::Rule;
use crate::said::Said;
use crate::stand::Stand;
use crate::table::{Value, yaml};

#[derive(Debug)]
pub struct Hexo;

impl Hexo {
    /// <https://hexo.io/docs/writing>
    const POSTS: &'static str = "_posts";
    const DRAFTS: &'static str = "_drafts";

    /// Whether another program reads its texts, which ends no line where the text does: the default of
    /// <https://github.com/hexojs/hexo-renderer-pandoc>.
    fn pandoc(tree: &Tree) -> Option<bool> {
        let package = tree.get(&"package.json".parse().ok()?)?.text().ok().and_then(|text| yaml(&text))?;
        let Some(Value::Table(uses)) = package.get("dependencies") else { return None };
        Some(uses.contains_key("hexo-renderer-pandoc"))
    }
}

impl Program for Hexo {
    fn known(&self, folder: Folder<'_>) -> bool {
        let post = |path: &Path| folder.config.below(path).is_some_and(|(rest, _)| rest.below(Self::POSTS).is_some());
        folder.config.found()
            && folder.config.roots.iter().any(|root| root.place != model::Place::Root)
            && folder.tree.iter().any(|(path, _)| post(path))
    }

    /// <https://hexo.io/docs/configuration>
    fn files(&self, tree: &Tree) -> Vec<(String, Path)> {
        super::program::first(tree, &["_config.yml", "_config.yaml", "_config.json"])
    }

    fn read(&self, said: &mut Said, tree: &Tree) -> Config {
        // https://github.com/hexojs/hexo-renderer-marked#options and https://github.com/hexojs/hexo-renderer-markdown-it#options
        let breaks = said.flag(&["marked.breaks", "markdown.render.breaks", "markdown.breaks"]);
        Config {
            own: said.own(&[
                (Key::Title, &["title"]),
                (Key::Description, &["description", "subtitle"]),
                (Key::Lang, &["language"]),
                (Key::Author, &["author.name", "author"]),
                (Key::Timezone, &["timezone"]),
            ]),
            site: said.url("url"),
            // https://hexo.io/docs/configuration#Include-Exclude-Files-or-Folders
            rules: Rule::globs(said, &["exclude", "ignore"]).collect(),
            path: said.word(&["root"]),
            roots: Root::new(said.word(&["source_dir"]).as_deref().unwrap_or("source")).into_iter().collect(),
            breaks: Self::pandoc(tree) != Some(true) && breaks != Some(false),
            // https://hexo.io/docs/permalinks
            pattern: said.word(&["permalink"]),
            // https://hexo.io/docs/configuration#Writing: what a post is called has a day in it unless its name says where that is.
            dated: said.word(&["new_post_name"]).is_some_and(|name| name.starts_with(":year-:month-:day-")),
            // https://github.com/hexojs/hexo-generator-feed#options
            feeds: said.words(&["feed.path"]).unwrap_or_else(|| vec!["atom.xml".to_owned()]),
            ..Config::default()
        }
    }

    fn stand(&self, path: &Path, front: Option<&Front>, folder: Folder<'_>) -> Option<Stand> {
        let (rest, _) = folder.config.below(path)?;
        let (post, draft) = (rest.below(Self::POSTS), rest.below(Self::DRAFTS));
        let (posts, drafts) = (post.is_some() || draft.is_some(), draft.is_some());
        let rest = post.or(draft).unwrap_or(rest);
        if front.is_none() {
            return Some(Stand::at(rest));
        }
        let stand = Stand::page(&rest, None)?;
        let stand = if posts { stand.dated() } else { stand };
        Some(if drafts { stand.drafted() } else { stand })
    }

    /// <https://hexo.io/docs/permalinks#Variables>
    fn route(&self, stand: &Stand, front: &Front, config: &Config) -> Option<Route> {
        let folders: Vec<&str> = stand.above().collect();
        let whole = |name: &str| folders.iter().copied().chain([name]).collect::<Vec<_>>().join("/");
        if !stand.dated {
            let page = front.address.clone().unwrap_or_else(|| whole(&stand.name));
            return format!("/{}/", page.trim_matches('/')).parse().ok();
        }
        // What a post is called there begins with its folders.
        let name = if config.dated { Named::undated(&stand.name) } else { &stand.name };
        let pattern = front.address.as_deref().or(config.pattern.as_deref()).unwrap_or(":year/:month/:day/:title/");
        Pattern::read(pattern)?.fill(&Filling {
            day: front.day.or_else(|| stand.day()),
            name: name.to_owned(),
            title: whole(name),
            folders: front.filed.clone(),
            said: Some(front),
            ..Filling::default()
        })
    }

    fn spelled(&self, name: &str) -> String {
        name.to_owned()
    }

    /// <https://hexo.io/docs/front-matter>, `tag` and `category` by
    /// <https://github.com/hexojs/hexo/blob/master/lib/plugins/processor/post.ts>
    fn names(&self, field: Field) -> &'static [&'static str] {
        match field {
            Field::Own(Key::Tags) => &["tag"],
            Field::Own(Key::Description) => &["excerpt"],
            Field::Own(Key::Contents) => &["toc"],
            Field::Filed => &["categories", "category"],
            Field::Address => &["permalink"],
            _ => &[],
        }
    }

    /// A tab is a blank to it, which YAML does not allow: <https://github.com/hexojs/hexo-front-matter>
    fn front<'a>(&self, text: &'a str) -> std::borrow::Cow<'a, str> {
        text.replace('\t', "  ").into()
    }

    /// Those of Nunjucks: <https://mozilla.github.io/nunjucks/templating.html#comments>
    fn marks(&self) -> &'static [Mark] {
        &[Mark::Run, Mark::Show, Mark::Aside]
    }

    /// <https://hexo.io/docs/tag-plugins>
    fn turn(&self, mark: Mark, inside: &str) -> Turn {
        if mark == Mark::Aside {
            return Turn::Put(String::new());
        }
        let picture = |word: &&str| {
            let name = word.parse::<Path>().ok().or_else(|| word.trim_start_matches('/').parse().ok());
            name.and_then(|name| Media::picture(&name.extension()?)).is_some() || word.contains("://")
        };
        Tag::read(inside).map_or(Turn::Leave, |tag| match (tag.name.as_str(), tag.first()) {
            // A class or a size may stand before or after the name.
            ("asset_img" | "img", _) => tag.words().find(picture).map_or(Turn::Leave, |place| {
                let size = |word: &&str| word.bytes().all(|digit| digit.is_ascii_digit());
                let words = tag.words().skip_while(|word| *word != place).skip(1).skip_while(size);
                Turn::picture(&words.collect::<Vec<_>>().join(" "), place, None)
            }),
            ("asset_path", Some(place)) => Turn::place(place),
            ("post_link", Some(post)) => {
                let words = tag.words().nth(1).unwrap_or(post);
                Turn::link(words, &format!("/{}/{post}.md", Self::POSTS))
            }
            ("youtube", Some(id)) => Turn::youtube(id),
            ("gist", Some(id)) => Turn::web("https://gist.github.com/", id),
            ("vimeo", Some(id)) => Turn::web("https://vimeo.com/", id),
            ("blockquote" | "quote", _) => {
                let words: Vec<&str> = tag.words().collect();
                Turn::Quote(Cited::of(&words).below())
            }
            ("pullquote", _) => Turn::Quote(String::new()),
            ("codeblock" | "code", _) => {
                // What is set has a colon behind its name, and an address one before two slashes.
                let set = |word: &&str| word.split_once(':').is_some_and(|(_, value)| !value.starts_with("//"));
                let (set, words): (Vec<&str>, Vec<&str>) = tag.words().partition(set);
                let lang = set.iter().find_map(|word| word.strip_prefix("lang:"));
                Turn::Code(Code {
                    lang: lang.unwrap_or_default().to_owned(),
                    above: Cited::of(&words).above(),
                    plainer: set.len() > usize::from(lang.is_some()),
                })
            }
            ("raw", _) => Turn::Keep,
            _ => Turn::Leave,
        })
    }
}
