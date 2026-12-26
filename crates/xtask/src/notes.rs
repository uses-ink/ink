use std::io::{Error, Result};
use std::ops::Range;
use std::path::Path;

use pulldown_cmark::{Event, HeadingLevel, Parser, Tag};

use crate::at;

/// What a release says of itself: the part of the changelog under its version.
pub struct Notes;

impl Notes {
    const FILE: &str = "CHANGELOG.md";
    /// What every crate of ink has.
    const VERSION: &str = env!("CARGO_PKG_VERSION");

    /// Those of the release that this tag names, which has to be of the version that would be built.
    pub fn of(root: &Path, tag: &str) -> Result<String> {
        let version = Self::VERSION;
        if tag.strip_prefix('v') != Some(version) {
            return Err(Error::other(format!(
                "the tag is {tag}, and Cargo.toml says {version}: they go together, as v{version}"
            )));
        }
        let file = root.join(Self::FILE);
        let text = std::fs::read_to_string(&file).map_err(at(&file))?;
        let part = Self::part(&text, version);
        let part = part.ok_or_else(|| Error::other(format!("{} has nothing under a heading {version}", Self::FILE)))?;
        Ok(part.to_owned())
    }

    /// What is under the heading that begins with this version, up to the next one of its kind.
    fn part<'a>(text: &'a str, version: &str) -> Option<&'a str> {
        let headings: Vec<Range<usize>> = Parser::new(text)
            .into_offset_iter()
            .filter(|(event, _)| matches!(event, Event::Start(Tag::Heading { level: HeadingLevel::H2, .. })))
            .map(|(_, at)| at)
            .collect();
        // The marks of the heading, then the version, which a comma may set apart from the day.
        let words = |at: &Range<usize>| {
            let heading = text.get(at.clone()).unwrap_or_default();
            heading.split(|c: char| c.is_whitespace() || c == ',').filter(|word| !word.is_empty())
        };
        let own = headings.iter().position(|at| words(at).nth(1) == Some(version))?;
        let end = headings.get(own + 1).map_or(text.len(), |next| next.start);
        let part = text.get(headings.get(own)?.end..end)?.trim();
        (!part.is_empty()).then_some(part)
    }
}

#[cfg(test)]
mod tests {
    use super::Notes;

    const LOG: &str =
        "# changelog\n\n## unreleased\n\n## 0.2.0, 1 may 2027\n\n- new\n\n### more\n\n- old\n\n## 0.1.0\n\nfirst\n";

    #[test]
    fn a_version_has_what_is_under_its_heading() {
        assert_eq!(Notes::part(LOG, "0.2.0"), Some("- new\n\n### more\n\n- old"));
        assert_eq!(Notes::part(LOG, "0.1.0"), Some("first"));
    }

    #[test]
    fn one_that_is_not_there_or_says_nothing_has_none() {
        assert_eq!(Notes::part(LOG, "0.3.0"), None);
        assert_eq!(Notes::part(LOG, "unreleased"), None);
    }

    #[test]
    fn a_changelog_that_cannot_be_read_is_named() {
        let root = tempfile::tempdir().unwrap();
        let error = Notes::of(root.path(), &format!("v{}", Notes::VERSION)).unwrap_err().to_string();
        assert!(error.contains(Notes::FILE), "{error}");
    }

    #[test]
    fn a_tag_of_another_version_is_refused() {
        let root = tempfile::tempdir().unwrap();
        for tag in [Notes::VERSION.to_owned(), "v99.0.0".to_owned()] {
            assert!(Notes::of(root.path(), &tag).unwrap_err().to_string().contains("they go together"), "{tag}");
        }
    }
}
