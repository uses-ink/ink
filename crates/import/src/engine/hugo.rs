use model::{Path, Special};

use crate::body::{Tag, Turn};
use crate::config::Config;
use crate::field::Field;
use crate::front::Front;
use crate::stand::Stand;

/// The folder of what is written.
pub const CONTENT: &str = "content";
/// The folder of what is served as it is.
pub const STATIC: &str = "static";

pub const CONFIGS: [&str; 9] = [
    "hugo.toml",
    "hugo.yaml",
    "hugo.yml",
    "config.toml",
    "config.yaml",
    "config.yml",
    "config/_default/hugo.toml",
    "config/_default/config.toml",
    "config/_default/config.yaml",
];

/// The folder its settings may be in, in parts.
pub const SETTINGS: &str = "config";

/// The file of its own that the languages of a site may be in.
pub const LANGUAGES: &str = "config/_default/languages.toml";

/// A folder with this in it is one page, and the other files are its own.
const BUNDLE: &str = "index";

pub fn stand(path: &Path, front: Option<&Front>, config: &Config) -> Option<Stand> {
    let mut parts = path.parts();
    let root = parts.next()?;
    let rest = parts.collect::<Vec<_>>().join("/").parse::<Path>().ok()?;
    if root == STATIC {
        return Some(Stand::at(rest));
    }
    if root != CONTENT {
        return None;
    }
    let Some(front) = front else { return Some(Stand::at(rest)) };
    // `about.fr.md` is `about.md` in French, whose address has `fr` before it.
    let lang = rest.stem().rfind('.').and_then(|dot| Some((rest.stem().get(..dot)?, rest.stem().get(dot + 1..)?)));
    let Some((stem, lang)) = lang.filter(|(_, lang)| config.speaks(lang)) else { return page(&rest, front) };
    let plain = rest.sibling(&format!("{stem}.md"))?;
    let stand = page(&plain, front)?;
    if config.first(lang) { Some(stand) } else { Some(stand.under(&lang.parse().ok()?)) }
}

fn page(rest: &Path, front: &Front) -> Option<Stand> {
    let page = rest.parent().filter(|_| rest.stem() == BUNDLE).unwrap_or_else(|| rest.clone());
    if Special::of(&page).is_some() {
        return Some(Stand::at(rest.clone()));
    }
    // A folder has no extension, and what looks like one is a part of its name.
    let stem = if page == *rest { page.stem() } else { page.name() };
    let stem = front.word(Field::Slug).unwrap_or_else(|| stem.to_owned());
    let stand = Stand::at(page.sibling(&format!("{stem}.md"))?);
    // What is at the root is about the site, whatever day it was written.
    Some(if page.depth() > 0 { stand.dated() } else { stand })
}

/// What a shortcode becomes.
pub fn turn(tag: &Tag) -> Turn {
    match (tag.name.as_str(), tag.closes) {
        ("figure", false) => {
            let Some(src) = tag.named("src") else { return Turn::Leave };
            let caption = tag.named("caption").or_else(|| tag.named("title"));
            Turn::picture(tag.named("alt").or(caption).unwrap_or_default(), src, caption).leading(tag.named("link"))
        }
        ("ref" | "relref", false) => tag.named("path").or(tag.first()).map_or(Turn::Leave, Turn::place),
        ("highlight", false) => Turn::Code(tag.first().unwrap_or_default().to_owned()),
        ("youtube", false) => tag.named("id").or(tag.first()).map_or(Turn::Leave, Turn::youtube),
        _ => Turn::Leave,
    }
}
