use super::jekyll::Jekyll;
use crate::body::{Code, Tag, Turn};
use crate::stand::letter;

/// What the text between two marks of Liquid becomes.
pub fn read(inside: &str) -> Turn {
    Tag::read(inside).map_or(Turn::Leave, |tag| turn(&tag))
}

/// What a tag of Liquid becomes: <https://jekyllrb.com/docs/liquid/tags/>
pub fn turn(tag: &Tag) -> Turn {
    if tag.text {
        // Any other filter makes something else of it.
        let whole = ["relative_url", "absolute_url"].iter().any(|filter| tag.only(&["|", filter]));
        return if whole { Turn::Put(tag.name.clone()) } else { Turn::Leave };
    }
    match (tag.name.as_str(), tag.first()) {
        // Only what is said to be the site's own, at the start of an address.
        ("site.baseurl" | "site.url", _) if tag.only(&[]) => Turn::Put(String::new()),
        // Without the end of its name: a post may be `.md` or `.markdown`.
        ("post_url", Some(post)) => Turn::place(&format!("/{}/{post}", Jekyll::POSTS)),
        ("link", Some(file)) => Turn::place(&format!("/{file}")),
        ("highlight", _) => Turn::Code(Code::of(tag)),
        // https://github.com/jekyll/jekyll-gist
        ("gist", Some(id)) => Turn::web("https://gist.github.com/", id),
        // https://jekyllrb.com/docs/variables/#page-variables: what a page says of itself.
        (name, _) if name.starts_with("page.") && tag.only(&[]) => {
            Turn::Said(name.trim_start_matches("page.").to_owned())
        }
        ("raw", _) => Turn::Keep,
        ("comment", _) => Turn::Drop,
        _ => Turn::Leave,
    }
}

/// One dash for all that stands between letters, digits and these signs, as in `Utils.slugify`:
/// <https://jekyllrb.com/docs/liquid/filters/#options-for-the-slugify-filter>
pub fn dashed(name: &str, signs: &str) -> String {
    let mut spelled = String::new();
    for c in name.chars() {
        if letter(c) || signs.contains(c) {
            spelled.push(c);
        } else if !spelled.ends_with('-') {
            spelled.push('-');
        }
    }
    let spelled = spelled.strip_prefix('-').unwrap_or(&spelled);
    spelled.strip_suffix('-').unwrap_or(spelled).to_owned()
}
