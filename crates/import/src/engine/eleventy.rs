use model::{Key, Path};
use site::Tree;

use super::markdown::Markdown;
use super::{Folder, Program, liquid};
use crate::body::{Mark, Tag, Turn};
use crate::config::Config;
use crate::field::Field;
use crate::front::Front;
use crate::said::Said;
use crate::stand::Stand;

#[derive(Debug)]
pub struct Eleventy;

impl Program for Eleventy {
    /// <https://www.11ty.dev/docs/config/#default-filenames>
    fn known(&self, folder: Folder<'_>) -> bool {
        folder.has(".eleventy.") || folder.has("eleventy.config.")
    }

    /// Its folders are said in code, or nowhere: they are looked for like those of any other.
    fn read(&self, said: &mut Said, tree: &Tree) -> Config {
        Markdown.read(said, tree)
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

    /// What a page says of itself goes by its name alone: <https://www.11ty.dev/docs/data-frontmatter/>. `verbatim` is `raw` by
    /// <https://mozilla.github.io/nunjucks/templating.html#verbatim>
    fn turn(&self, mark: Mark, inside: &str) -> Turn {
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
