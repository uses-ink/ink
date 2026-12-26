//! What all that is on a site shows and links to.

use std::collections::BTreeSet;
use std::sync::Arc;

use model::{Address, Diagnostic, FileId, Path, Secret, Settings};
use percent_encoding::percent_decode;

use super::{On, Shown};
use crate::assemble::text::Text;
use crate::assemble::writing::Pending;
use crate::table::Typed;

/// The texts of a site that is being put together.
pub struct Texts<'t, P> {
    /// Those of every page for everyone.
    pub pages: P,
    pub drafts: &'t [Pending],
    /// Those of a later day.
    pub ahead: &'t [Text<FileId>],
    /// What is in those that were left out unread.
    pub unread: &'t [&'t [u8]],
    /// The writer's CSS, and the file it is.
    pub style: Option<&'t (Path, Arc<str>)>,
}

impl<'a> Shown<'a> {
    /// What these texts, the settings and the names `unlinked` put on the site, and what is to be said of those names.
    pub fn of<'t>(
        texts: Texts<'t, impl Iterator<Item = &'t Text<FileId>>>,
        files: &[&'a Path],
        settings: &'a Settings,
        secret: Option<Secret>,
        unlinked: &[Typed<String>],
        sent: &BTreeSet<Path>,
    ) -> (Self, Vec<Diagnostic>) {
        let Texts { pages, drafts, ahead, unread, style } = texts;
        let addresses: [&Address; 2] = [&settings.address, &settings.given];
        let mut shown = Self::new(addresses, files.iter().copied());
        pages.for_each(|text| shown.read(text, On::Everyone));
        for draft in drafts {
            let at = secret.map(|secret| secret.route(&draft.text.path));
            shown.read(&draft.text, On::Draft(at.as_ref()));
        }
        // What every page holds of the settings.
        let signup = settings.newsletter.iter().map(|signup| &signup.0);
        for url in settings.pages().chain(&settings.mentions).chain(signup) {
            shown.web(url.as_str(), On::Everyone);
        }
        if let Some((path, css)) = style {
            shown.style(path, css);
        }
        let mut later = Self::new(addresses, files.iter().copied());
        for text in ahead {
            later.read(text, On::Everyone);
        }
        // Of one that was not read, a draft maybe, all there is to go by is the names in it.
        let unread: Vec<String> = unread.iter().filter(|_| !unlinked.is_empty()).map(|bytes| plain(bytes)).collect();
        let kept = |path: &Path| later.has(path) || unread.iter().any(|text| names(text, path.name()));
        let notes = shown.open(unlinked, sent, kept);
        (shown.finish(), notes)
    }
}

/// What is in a text of any kind, as far as its names go: in UTF-16 each letter of most has an empty byte beside it.
fn plain(bytes: &[u8]) -> String {
    let bytes: Vec<u8> = bytes.iter().copied().filter(|byte| *byte != 0).collect();
    percent_decode(&bytes).decode_utf8_lossy().into_owned()
}

/// Whether `text` has this name of a file, and not only as the end of a longer one.
fn names(text: &str, name: &str) -> bool {
    let longer = |letter: char| letter.is_alphanumeric() || matches!(letter, '-' | '_' | '.');
    text.match_indices(name).any(|(at, _)| !text.get(..at).is_some_and(|before| before.ends_with(longer)))
}

#[cfg(test)]
mod tests {
    use super::{names, plain};

    #[test]
    fn a_name_is_found_whole_in_a_text_of_any_kind() {
        let wide: Vec<u8> = "![](pics/a.png)".encode_utf16().flat_map(u16::to_le_bytes).collect();
        assert!(names(&plain(&wide), "a.png"));
        assert!(names(&plain(b"![](%61.png)"), "a.png") && names("a.png", "a.png"));
        assert!(!names("![](data.png)", "a.png"));
    }
}
