//! What all that is on a site shows and links to.

use std::collections::BTreeSet;
use std::sync::Arc;

use model::{Address, Code, Diagnostic, Fate, FileId, Media, Name, Path, Secret, Settings};

use super::raw::Raw;
use super::{On, Shown};
use crate::assemble::text::Text;
use crate::assemble::writing::Pending;
use crate::classify::Class;
use crate::scan::Tree;
use crate::table::Typed;

/// The texts of a site that is being put together.
pub struct Texts<'t, P> {
    /// Those of every page for everyone.
    pub pages: P,
    pub drafts: &'t [Pending],
    /// Those of a later day.
    pub ahead: &'t [Text<FileId>],
    /// What is in those that are not on the site, unread or private.
    pub unread: &'t [&'t [u8]],
    /// What was sent, with the texts ink was never given.
    pub tree: &'t Tree,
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
        let Texts { pages, drafts, ahead, unread, tree, style } = texts;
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
        // One that was not read may be a draft, and in one that was not all that names a file is a link to ink.
        let waiting = drafts.iter().map(|draft| &draft.text.path).chain(ahead.iter().map(|text| &text.path));
        let waiting = waiting.filter_map(|path| tree.get(path)).map(|blob| Raw(&blob.bytes));
        let raw = unread.iter().map(|bytes| Raw(bytes)).chain(waiting).filter(|_| !unlinked.is_empty());
        let named = Raw::named(&raw.collect::<Vec<_>>(), files);
        let kept = |path: &Path| later.has(path) || named.contains(path);
        let notes = shown.open(unlinked, sent, missing(tree), kept);
        (shown.finish(), notes)
    }
}

/// What was sent that ink cannot look into, and that may be a text or hold one.
fn missing(tree: &Tree) -> Option<&Name> {
    let left = tree.report().files().iter().find(|file| {
        let end = std::path::Path::new(file.name.as_str()).extension().map(|end| end.to_string_lossy().to_lowercase());
        let end = end.unwrap_or_default();
        match file.fate {
            // A folder has either too, and no other line for what is in it.
            Fate::Skipped(Code::FileName | Code::FileLink) => {
                Media::picture(&end).or_else(|| Media::file(&end)).is_none()
            }
            Fate::Skipped(_) => Class::MARKDOWN.contains(&end.as_str()),
            _ => false,
        }
    });
    left.map(|file| &file.name)
}
