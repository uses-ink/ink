use crate::body::{Code, Tag, Turn};

/// Those Hugo brings along: <https://gohugo.io/shortcodes/>
pub fn read(inside: &str) -> Turn {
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
