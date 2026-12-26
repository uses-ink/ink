use model::Near;

use super::Day;

/// Ink's own word for it.
const DRAFT: &str = "draft";
/// Keys of other programs that keep a file off a site when they say yes.
const KEPT: [&str; 3] = ["unpublished", "hidden", "private"];
/// Those that do when they say no.
const SHOWN: [&str; 3] = ["published", "publish", "public"];

/// Days that may be read in two ways, which matters to a date and not to whether there is one.
const EITHER: [&str; 2] = ["%m/%d/%Y", "%d/%m/%Y"];
/// Keys that say who may read a file, and what they say to keep it off a site.
const SIGHT: [&str; 2] = ["visibility", "status"];
const AWAY: [&str; 2] = ["private", "hidden"];

fn among(words: &[&str], name: &str) -> bool {
    words.iter().any(|word| word.eq_ignore_ascii_case(name))
}

/// The letters of a key: one that was pasted may hold others that nobody sees.
fn letters(name: &str) -> String {
    name.chars().filter(|c| c.is_alphanumeric()).collect()
}

fn away(name: &str, value: &str) -> bool {
    among(&[DRAFT], value) || among(&SIGHT, name) && among(&AWAY, value)
}

/// A yes or a no, in any of the words people have for them.
pub fn answer(text: &str) -> Option<bool> {
    let text = text.trim_matches(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | ',' | '}'));
    match text.to_lowercase().as_str() {
        "true" | "yes" | "y" | "on" | "1" => Some(true),
        "false" | "no" | "n" | "off" | "0" => Some(false),
        _ => None,
    }
}

/// Whether a line with this key is about being a draft at all.
pub fn named(name: &str, value: &str) -> bool {
    let name = &letters(name);
    among(&[DRAFT], name) || among(&KEPT, name) || among(&SHOWN, name) || away(name, value.trim())
}

/// Whether a key that is none of ink's says that the file is a draft: `Draft: true`, `published: false`, `status: draft`,
/// `visibility: private`.
/// A slip in the word counts only with a yes, for `craft` is a word too.
pub fn meant(name: &str, value: &str) -> bool {
    let name = &letters(name);
    let says = answer(value);
    if among(&[DRAFT], name) {
        says != Some(false)
    } else if among(&SHOWN, name) {
        // Some keep the day there.
        says != Some(true) && value.parse::<Day>().is_err() && Day::written(value, &EITHER).is_none()
    } else {
        away(name, value) || says == Some(true) && (among(&KEPT, name) || Near::far(name, DRAFT).is_some())
    }
}

/// What the note on such a line says to do.
pub fn wanted(name: &str) -> String {
    let unlisted = if letters(name).to_lowercase().starts_with("hidden") {
        "; ink has no page that is up and in no list"
    } else {
        ""
    };
    format!("draft: true, or this line taken out to have it on the site{unlisted}")
}
