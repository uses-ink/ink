use model::{Key, Path};
use site::Tree;

use super::markdown::Markdown;
use super::{Folder, Hiding, Program, liquid};
use crate::body::{Mark, Tag, Turn};
use crate::config::Config;
use crate::field::Field;
use crate::front::Front;
use crate::rule::Rule;
use crate::said::Said;
use crate::stand::Stand;
use crate::table::{Value, yaml};

#[derive(Debug)]
pub struct Eleventy;

impl Eleventy {
    const IGNORES: &'static str = ".eleventyignore";
}

impl Program for Eleventy {
    /// <https://www.11ty.dev/docs/config/#default-filenames>
    fn known(&self, folder: Folder<'_>) -> bool {
        folder.has(".eleventy.") || folder.has("eleventy.config.")
    }

    fn hidden(&self) -> &'static [&'static str] {
        &[Self::IGNORES]
    }

    /// <https://www.11ty.dev/docs/permalinks/#skip-writing-to-the-file-system> and
    /// <https://www.11ty.dev/docs/collections/#option-exclude-content-from-collections>
    fn hides(&self) -> &'static [Hiding] {
        &[("permalink", Value::denies), ("eleventyExcludeFromCollections", Value::holds)]
    }

    /// Its folders are said in code, or nowhere: they are looked for like those of any other.
    fn read(&self, said: &mut Said, tree: &Tree) -> Config {
        // https://www.11ty.dev/docs/ignores/
        let ignored =
            tree.iter().filter(|(path, _)| Self::IGNORES == path.as_str()).filter_map(|(_, blob)| blob.text().ok());
        let ignored: Vec<Rule> = ignored
            .flat_map(|text| text.lines().filter_map(|line| Rule::glob(Self::IGNORES, line)).collect::<Vec<_>>())
            .collect();
        // https://www.11ty.dev/docs/data-template-dir/: a file named as its folder says it for all in that.
        let folders = tree.iter().filter_map(|(path, blob)| {
            let folder = path.parent()?;
            let own = path.extension()? == "json" && path.stem().split('.').next() == Some(folder.name());
            let table = yaml(&blob.text().ok().filter(|_| own)?)?;
            Some(Rule::below(path.as_str(), folder.as_str())?.given(table))
        });
        Config { rules: ignored.into_iter().chain(folders).collect(), ..Markdown.read(said, tree) }
    }

    fn coded(&self) -> bool {
        true
    }

    fn stand(&self, path: &Path, front: Option<&Front>, folder: Folder<'_>) -> Option<Stand> {
        Markdown.stand(path, front, folder)
    }

    /// <https://www.11ty.dev/docs/permalinks/>: the name of the file as it is.
    fn spelled(&self, name: &str) -> String {
        name.to_owned()
    }

    /// Which of its languages a text is in is said in code: what one of them leaves out another shows.
    fn marks(&self) -> &'static [Mark] {
        &[Mark::Run, Mark::Show, Mark::Aside]
    }

    /// What a page says of itself goes by its name alone: <https://www.11ty.dev/docs/data-frontmatter/>. `verbatim` is `raw` by
    /// <https://mozilla.github.io/nunjucks/templating.html#verbatim>
    fn turn(&self, mark: Mark, inside: &str) -> Turn {
        if mark.remarks() {
            return Turn::Leave;
        }
        Tag::read(inside).map_or(Turn::Leave, |tag| match liquid::turn(&tag) {
            Turn::Leave if mark == Mark::Show && tag.only(&[]) => Turn::Said(tag.name.clone()),
            Turn::Leave if tag.name == "verbatim" => Turn::Keep,
            turn => turn,
        })
    }

    /// <https://www.11ty.dev/docs/data-frontmatter/> and <https://www.11ty.dev/docs/data-frontmatter-customize/>
    fn names(&self, field: Field) -> &'static [&'static str] {
        match field {
            Field::Own(Key::Description) => &["excerpt"],
            Field::Address => &["permalink"],
            _ => &[],
        }
    }
}
