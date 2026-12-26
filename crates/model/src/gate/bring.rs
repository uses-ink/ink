//! The lines that bring files here into a writer's folder at home, typed in that folder.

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
