use crate::body::{Tag, Turn};

/// <https://kramdown.gettalong.org/syntax.html#extensions>
pub fn read(inside: &str) -> Turn {
    let alone = inside.ends_with('/');
    match Tag::read(inside).map(|tag| tag.name).as_deref() {
        Some("comment" | "options") if alone => Turn::Put(String::new()),
        Some("comment") => Turn::Drop,
        Some("nomarkdown") => Turn::Keep,
        _ => Turn::Leave,
    }
}
