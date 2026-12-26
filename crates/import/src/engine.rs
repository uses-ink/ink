mod astro;
mod eleventy;
mod hexo;
mod hugo;
mod jekyll;
mod liquid;
mod markdown;
mod obsidian;
mod program;
mod zola;

use model::Path;
use site::Tree;

use crate::config::Config;
pub use program::{Folder, Hiding, Program};

/// A program whose folders ink can take over, in the order a folder is looked at: files of one may be in a folder of the next.
#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::Display, strum::EnumString, strum::VariantArray)]
#[strum(serialize_all = "lowercase", ascii_case_insensitive)]
pub enum Engine {
    /// A site of Zola.
    Zola,
    /// A site of Hugo.
    Hugo,
    /// A site of Astro.
    Astro,
    /// A site of Hexo.
    Hexo,
    /// A site of Eleventy.
    Eleventy,
    /// A site of Jekyll, as GitHub Pages builds them.
    Jekyll,
    /// A vault of Obsidian.
    Obsidian,
    /// Any other folder of markdown.
    Markdown,
}

impl Engine {
    /// The program a folder is for, by the files only that program has; `None` when nothing is written in it, or it is for ink
    /// already.
    #[must_use]
    pub fn of(tree: &Tree) -> Option<Self> {
        let known =
            |engine: &&Self| engine.program().known(Folder { tree, config: &Config::of(engine.program(), tree) });
        <Self as strum::VariantArray>::VARIANTS.iter().find(known).copied()
    }

    /// The files of its settings that a scan leaves out, for their names begin with a dot.
    #[must_use]
    pub fn hidden(self) -> Vec<Path> {
        self.program().hidden().iter().filter_map(|name| name.parse().ok()).collect()
    }

    /// All that is known of it: nothing else asks which program one is.
    pub(crate) fn program(self) -> &'static dyn Program {
        match self {
            Self::Zola => &zola::Zola,
            Self::Hugo => &hugo::Hugo,
            Self::Astro => &astro::Astro,
            Self::Hexo => &hexo::Hexo,
            Self::Eleventy => &eleventy::Eleventy,
            Self::Jekyll => &jekyll::Jekyll,
            Self::Obsidian => &obsidian::Obsidian,
            Self::Markdown => &markdown::Markdown,
        }
    }
}
