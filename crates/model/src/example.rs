//! A folder that gets each note and one that does not, from the files of `codes/`, which the harness builds, so that
//! none can go stale.

use include_dir::{Dir, include_dir};

use crate::{Code, Entry, Txtar};

static CODES: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/codes");

/// Two small folders about one code.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Example {
    /// What the folder held at a build before, for a note that is about what has changed since: either half is written
    /// over it.
    pub before: Vec<Sample>,
    /// The files that get the note.
    pub bad: Vec<Sample>,
    /// The same, put right.
    pub good: Vec<Sample>,
    /// What the host has to be for the note to be given, where that is not as usual: a key and its value.
    pub host: Vec<(String, String)>,
}

/// One file of an example.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sample {
    /// Its path in the folder.
    pub name: String,
    /// What is in it.
    pub holds: Holds,
}

/// What is in a file of an example.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Holds {
    /// This text.
    Text(String),
    /// This text, with its line `at` written so many times.
    Long {
        /// The text.
        text: String,
        /// The line that is written again and again, from 0.
        at: usize,
        /// How often.
        times: usize,
    },
    /// This text saved in Latin-1.
    Latin(String),
    /// A picture of this size.
    Picture(u32, u32),
    /// An AVIF that says where it was taken.
    Tagged,
    /// A symbolic link to this.
    Link(String),
}

impl Example {
    /// The line that marks the one before it as written many times.
    const AGAIN: &'static str = "...";

    /// Reads one; `None` when a part of it is no file of any folder.
    #[must_use]
    pub fn read(text: &str) -> Option<Self> {
        let mut example = Self::default();
        for Entry { name, text, .. } in Txtar::parse(text).files {
            let words: Vec<&str> = name.split(' ').collect();
            let (path, holds) = match words.as_slice() {
                ["@host", key, value] => {
                    example.host.push(((*key).to_owned(), (*value).to_owned()));
                    continue;
                }
                ["@picture", path, size] => {
                    let (width, height) = size.split_once('x')?;
                    (*path, Holds::Picture(width.parse().ok()?, height.parse().ok()?))
                }
                ["@tagged", path] => (*path, Holds::Tagged),
                ["@link", path, target] => (*path, Holds::Link((*target).to_owned())),
                ["@latin", path] => (*path, Holds::Latin(text)),
                ["@long", path, times] => {
                    let at = text.lines().position(|line| line == Self::AGAIN)?.checked_sub(1)?;
                    let text = text.lines().filter(|line| *line != Self::AGAIN).flat_map(|line| [line, "\n"]).collect();
                    (*path, Holds::Long { text, at, times: times.parse().ok()? })
                }
                _ => (name.as_str(), Holds::Text(text)),
            };
            let (half, name) = path.split_once('/')?;
            let half = match half {
                "before" => &mut example.before,
                "bad" => &mut example.bad,
                "good" => &mut example.good,
                _ => return None,
            };
            half.push(Sample { name: name.to_owned(), holds });
        }
        Some(example)
    }
}

impl Code {
    /// A folder that gets this note and one that does not.
    #[must_use]
    pub fn example(self) -> Option<Example> {
        Example::read(CODES.get_file(format!("{self}.txtar"))?.contents_utf8()?)
    }
}

#[cfg(test)]
mod tests {
    use strum::VariantArray as _;

    use super::{CODES, Example, Holds};
    use crate::Code;

    #[test]
    fn every_code_has_an_example_and_there_is_no_other() {
        for &code in Code::VARIANTS {
            let example = code.example().unwrap_or_else(|| panic!("codes/{code}.txtar is missing or unreadable"));
            assert!(!example.bad.is_empty() && !example.good.is_empty(), "{code} has both folders");
        }
        assert_eq!(CODES.files().count(), Code::VARIANTS.len(), "a file of codes/ is about no code");
    }

    #[test]
    fn a_part_of_neither_folder_is_refused() {
        assert_eq!(Example::read("-- ugly/a.md --\n"), None);
        assert_eq!(Example::read("-- a.md --\n"), None);
        assert_eq!(Example::read("-- @long bad/a.md 3 --\nno mark\n"), None);
        let long = Example::read("-- @long bad/a.md 3 --\n- a\n...\nb\n").unwrap();
        assert_eq!(long.bad[0].holds, Holds::Long { text: "- a\nb\n".to_owned(), at: 0, times: 3 });
    }
}
