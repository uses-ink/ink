use html5gum::{HtmlString, Token};

use super::{Given, said, tokens};

/// By what a browser shows nothing of a tag: <https://html.spec.whatwg.org/multipage/rendering.html#hidden-elements>. What the
/// style of a theme does to a class is not in a text, and nobody can tell it from there.
pub fn by(name: &HtmlString, given: &Given) -> Option<String> {
    let style = || css(&String::from_utf8_lossy(given.get("style".as_bytes())?));
    match name.as_slice() {
        name @ (b"template" | b"datalist" | b"noembed" | b"noframes") => {
            Some(format!("<{}>", String::from_utf8_lossy(name)))
        }
        b"dialog" if !given.contains_key("open".as_bytes()) => Some("<dialog>".to_owned()),
        _ if given.contains_key("hidden".as_bytes()) => Some("hidden".to_owned()),
        _ => style(),
    }
}

/// The same for all that is in a piece of HTML, and for the rules of a style in it.
pub fn all(html: &str) -> Vec<String> {
    let mut styled = false;
    let hidden = |token| match &token {
        Token::StartTag(tag) => {
            styled = tag.name.as_slice() == b"style";
            by(&tag.name, &tag.attributes)
        }
        Token::EndTag(_) => {
            styled = false;
            None
        }
        token => said(token).filter(|_| styled).and_then(|rules| css(&rules)),
    };
    tokens(html).filter_map(hidden).collect()
}

/// What in a style shows nothing.
fn css(style: &str) -> Option<String> {
    let set = style.split([';', '{', '}']).filter_map(|one| one.split_once(':'));
    let mut set = set.map(|(name, value)| {
        let value = value.split('!').next().unwrap_or_default();
        (name.trim().to_lowercase(), value.trim().to_lowercase())
    });
    let none = |value: &str| value.starts_with('0') && !value.contains(|c| matches!(c, '1'..='9'));
    let hidden = set.find(|(name, value)| match name.as_str() {
        "display" => value == "none",
        "visibility" | "content-visibility" => value == "hidden" || value == "collapse",
        "opacity" | "font-size" => none(value),
        _ => false,
    });
    hidden.map(|(name, value)| format!("{name}:{value}"))
}
