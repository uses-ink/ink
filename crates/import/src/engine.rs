pub mod hugo;
pub mod jekyll;
pub mod obsidian;

use model::Path;
use pulldown_cmark::{Event, Parser};
use site::Tree;

use crate::body::{Mark, Tag, Turn};
use crate::config::Config;
use crate::field::Field;
use crate::front::Front;
use crate::stand::Stand;

/// A program whose folders ink can take over.
#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::Display, strum::EnumString, strum::VariantArray)]
#[strum(serialize_all = "lowercase", ascii_case_insensitive)]
pub enum Engine {
    /// A site of Hugo.
    Hugo,
    /// A site of Jekyll, as GitHub Pages builds them.
    Jekyll,
    /// A vault of Obsidian.
    Obsidian,
}

/// A folder of one of them.
#[derive(Debug, Clone, Copy)]
pub struct Folder<'a> {
    /// Its files.
    pub tree: &'a Tree,
    /// Its settings.
    pub config: &'a Config,
}

impl Engine {
    /// The program a folder is for, by the files only that program has.
    #[must_use]
    pub fn of(tree: &Tree) -> Option<Self> {
        let below = |folder: &str| tree.iter().any(|(path, _)| path.depth() > 0 && path.parts().next() == Some(folder));
        if Config::has(Self::Hugo, tree) && below(hugo::CONTENT) {
            Some(Self::Hugo)
        } else if Config::has(Self::Jekyll, tree) || below(jekyll::POSTS) {
            Some(Self::Jekyll)
        } else if tree.report().files().iter().any(|file| file.name.as_str().starts_with(obsidian::SETTINGS)) {
            Some(Self::Obsidian)
        } else {
            None
        }
    }

    /// The files that may hold its settings, the first of them that is there counting.
    pub(crate) fn configs(self) -> &'static [&'static str] {
        match self {
            Self::Hugo => &hugo::CONFIGS,
            Self::Jekyll => &jekyll::CONFIGS,
            Self::Obsidian => &[],
        }
    }

    /// Where a file goes in a folder of ink's; `None` when it is a part of the program and not of what was written.
    pub(crate) fn stand(self, path: &Path, front: Option<&Front>, folder: Folder<'_>) -> Option<Stand> {
        match self {
            Self::Hugo => hugo::stand(path, front, folder.config),
            Self::Jekyll => jekyll::stand(path, front, folder.tree),
            Self::Obsidian => Some(Stand::at(path.clone()).dated()),
        }
    }

    /// The folders an address may be a file of, beside the root.
    pub(crate) fn roots(self) -> &'static [&'static str] {
        match self {
            Self::Hugo => &[hugo::CONTENT, hugo::STATIC],
            Self::Jekyll | Self::Obsidian => &[],
        }
    }

    /// What it reads in a text that markdown does not.
    pub(crate) fn marks(self) -> &'static [Mark] {
        match self {
            Self::Hugo => &[Mark::Angled, Mark::Percent],
            Self::Jekyll => &[Mark::Run, Mark::Show, Mark::Attribute],
            Self::Obsidian => &[Mark::Comment, Mark::Pen],
        }
    }

    /// Whether a text for ink has something in it that may have kept words off a page: a mark with an end of its own that
    /// was not understood, or HTML that hides what is in it.
    pub(crate) fn veils(self, text: &str) -> bool {
        let marks: &[(&str, &str)] = match self {
            Self::Hugo => &[("{{<", "/"), ("{{%", "/"), ("{{/*", "")],
            Self::Jekyll => &[("{%", "end"), ("{::", "")],
            Self::Obsidian => &[("%%", "")],
        };
        let ends =
            |rest: &str, end: &str| rest.trim_start_matches(|c: char| c == '-' || c.is_whitespace()).starts_with(end);
        let marked = marks.iter().any(|(open, end)| text.split(open).skip(1).any(|rest| ends(rest, end)));
        marked
            || Parser::new(text).any(|event| {
                let (Event::Html(html) | Event::InlineHtml(html)) = event else { return false };
                let html: String = html.to_ascii_lowercase().split_whitespace().collect();
                html.contains("hidden") || html.contains("display:none")
            })
    }

    /// What such a mark becomes.
    pub(crate) fn turn(self, mark: Mark, inside: &str) -> Turn {
        match (self, mark) {
            // `{::comment}` is no attribute, and what comes after it is not to be seen.
            (_, Mark::Attribute) if inside.starts_with([':', '/']) => Turn::Leave,
            (_, Mark::Attribute | Mark::Comment) => Turn::Put(String::new()),
            (_, Mark::Pen) => obsidian::pen(inside),
            (Self::Hugo, _) => Tag::read(inside).map_or(Turn::Leave, |tag| hugo::turn(&tag)),
            (Self::Jekyll, _) => Tag::read(inside).map_or(Turn::Leave, |tag| jekyll::turn(&tag)),
            (Self::Obsidian, _) => Turn::Leave,
        }
    }

    /// Whether a word in front matter means to it what it means elsewhere. The aliases of a note in Obsidian are other
    /// names for it, not addresses.
    pub(crate) fn means(self, field: Field) -> bool {
        self != Self::Obsidian || field != Field::Aliases
    }
}
