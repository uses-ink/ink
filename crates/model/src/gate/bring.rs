//! The lines that bring files here to a writer's computer, and back.

use super::Gate;
use crate::{Path, Quoted};

impl Gate {
    /// `scp -p uses.ink:/notes/a.md notes/`: these files of one folder, each with its date, into the folder of the
    /// same name. `None` is the folder itself.
    #[must_use]
    pub fn bring(&self, files: &[Path], folder: Option<&Path>) -> String {
        let files: Vec<String> = files.iter().map(|file| self.there(file)).collect();
        let to = folder.map_or_else(|| ".".to_owned(), |folder| format!("{folder}/"));
        let to = Quoted::path(&to);
        let words: Vec<&str> =
            ["-p"].into_iter().chain(files.iter().map(String::as_str)).chain([to.as_ref()]).collect();
        self.call("scp", "-P", &words)
    }

    /// `scp -rp uses.ink:/trips .`: a whole folder that is not at home, into the one it is in.
    #[must_use]
    pub fn bring_folder(&self, folder: &Path) -> String {
        let above = folder.parent().map_or_else(|| ".".to_owned(), |above| format!("{above}/"));
        self.call("scp", "-P", &["-rp", &self.there(folder), &Quoted::path(&above)])
    }

    /// `scp a.md uses.ink:/notes/`: a file of the folder one is in, to where it was brought from. Where scp is to put
    /// it is no pattern, unlike what it is to fetch.
    #[must_use]
    pub fn back(&self, file: &Path) -> String {
        let folder = file.parent().map_or_else(String::new, |folder| format!("{folder}/"));
        let there = format!("{}{folder}", self.root());
        self.call("scp", "-P", &[&Quoted::path(file.name()), &there])
    }

    /// A file here as scp names it, which takes a name for a pattern: what would be read as one is told apart.
    fn there(&self, path: &Path) -> String {
        let mut name = self.root();
        for sign in path.as_str().chars() {
            if matches!(sign, '*' | '?' | '[' | ']' | '\\') {
                name.push('\\');
            }
            name.push(sign);
        }
        name
    }
}
