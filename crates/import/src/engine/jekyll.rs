use model::{Path, Special};
use site::Tree;

use crate::body::{Tag, Turn};
use crate::front::Front;
use crate::stand::Stand;

/// The folder of posts, of which each folder may have its own.
pub const POSTS: &str = "_posts";
const DRAFTS: &str = "_drafts";

pub const CONFIGS: [&str; 3] = ["_config.yml", "_config.yaml", "_config.toml"];

pub fn stand(path: &Path, front: Option<&Front>, tree: &Tree) -> Option<Stand> {
    let written = |part: &&str| *part != POSTS && *part != DRAFTS;
    let to: Path = path.parts().filter(written).collect::<Vec<_>>().join("/").parse().ok()?;
    let has = |folder: &str| path.parts().any(|part| part == folder);
    if to.is_private() {
        return None;
    }
    let to = match front {
        None => return Some(Stand::at(to)),
        // One spelling of the extension: ink knows a home page by its whole name.
        Some(_) => to.sibling(&format!("{}.md", to.stem()))?,
    };
    // A post is filed under the folders above the one of posts, and not under those in it.
    let above = path.parts().take_while(written).count();
    if has(DRAFTS) {
        return Some(Stand::at(to).dated().drafted().filed(above));
    }
    if has(POSTS) {
        return Some(Stand::at(to).dated().filed(above));
    }
    // Without front matter it is no page to Jekyll, but for the readme of a folder that has no other home page.
    let index = |other: &Path| other.parent() == path.parent() && other.stem() == "index";
    let page = front.is_some_and(Front::given)
        || Special::of(&to) == Some(Special::Readme) && !tree.iter().any(|(other, _)| index(other));
    page.then(|| Stand::at(to))
}

/// What a tag of Liquid becomes.
pub fn turn(tag: &Tag) -> Turn {
    if tag.text {
        // Any other filter makes something else of it.
        let whole = ["relative_url", "absolute_url"].iter().any(|filter| tag.only(&["|", filter]));
        return if whole { Turn::Put(tag.name.clone()) } else { Turn::Leave };
    }
    match tag.name.as_str() {
        // Only what is said to be the site's own, at the start of an address.
        "site.baseurl" | "site.url" if tag.only(&[]) => Turn::Put(String::new()),
        "post_url" => {
            let post = tag.first().and_then(|post| format!("{POSTS}/{post}.md").parse::<Path>().ok());
            post.map_or(Turn::Leave, |post| Turn::place(&format!("/{post}")))
        }
        "link" => tag.first().map_or(Turn::Leave, |file| Turn::place(&format!("/{file}"))),
        "highlight" => Turn::Code(tag.first().unwrap_or_default().to_owned()),
        "raw" => Turn::Keep,
        "comment" => Turn::Drop,
        "include" if tag.first() == Some("embed/youtube.html") => tag.named("id").map_or(Turn::Leave, Turn::youtube),
        _ => Turn::Leave,
    }
}
