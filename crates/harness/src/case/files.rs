use camino::{Utf8Path, Utf8PathBuf};
use site::Class;

use super::Case;
use crate::law::Law;
use crate::picture::Png;

impl<L: Law> Case<L> {
    /// Writes a text file, replacing any there.
    #[must_use]
    pub fn file(self, path: &str, text: &str) -> Self {
        self.bytes(path, text.as_bytes())
    }

    /// Writes a file of any bytes.
    ///
    /// # Panics
    /// When the file cannot be written.
    #[must_use]
    pub fn bytes(self, path: &str, bytes: &[u8]) -> Self {
        let at = self.root().join(path);
        if let Some(parent) = at.parent() {
            std::fs::create_dir_all(parent).unwrap_or_else(|e| panic!("case {}: {parent}: {e}", self.name));
        }
        std::fs::write(&at, bytes).unwrap_or_else(|e| panic!("case {}: {at}: {e}", self.name));
        self
    }

    /// Writes a real PNG of this size, a gradient so it compresses like a photo would not.
    #[must_use]
    pub fn picture(self, path: &str, width: u32, height: u32) -> Self {
        let png = Png::gradient(width, height);
        self.bytes(path, &png)
    }

    /// Makes a symbolic link at `path` to `target`.
    ///
    /// # Panics
    /// When the link cannot be made.
    #[must_use]
    pub fn link(self, path: &str, target: &str) -> Self {
        let at = self.root().join(path);
        std::os::unix::fs::symlink(target, &at).unwrap_or_else(|e| panic!("case {}: link {at}: {e}", self.name));
        self
    }

    /// Removes a file or a folder.
    ///
    /// # Panics
    /// When it is not there.
    #[must_use]
    pub fn remove(self, path: &str) -> Self {
        let at = self.root().join(path);
        let gone = if at.is_dir() { std::fs::remove_dir_all(&at) } else { std::fs::remove_file(&at) };
        gone.unwrap_or_else(|e| panic!("case {}: remove {at}: {e}", self.name));
        self
    }

    /// The folder with every page of it gone: its settings, pictures and files stay. `None` when it has no page.
    pub(super) fn bare(&self) -> Option<tempfile::TempDir> {
        let dir = tempfile::tempdir().ok()?;
        let to = Utf8Path::from_path(dir.path())?;
        Self::stripped(&self.root(), to).then_some(dir)
    }

    /// Copies what is no markdown from `from` to `to`, and says whether any was left behind.
    fn stripped(from: &Utf8Path, to: &Utf8Path) -> bool {
        let mut left = false;
        for entry in from.read_dir_utf8().into_iter().flatten().filter_map(Result::ok) {
            let to = to.join(entry.file_name());
            let kind = entry.file_type().unwrap_or_else(|e| panic!("{}: {e}", entry.path()));
            if kind.is_dir() {
                std::fs::create_dir(&to).unwrap_or_else(|e| panic!("{to}: {e}"));
                left |= Self::stripped(entry.path(), &to);
            } else if entry.path().extension().is_some_and(|extension| Class::MARKDOWN.contains(&extension)) {
                left = true;
            } else if kind.is_file() {
                std::fs::copy(entry.path(), &to).unwrap_or_else(|e| panic!("{to}: {e}"));
            }
        }
        left
    }

    pub(super) fn copy(&self, from: &Utf8Path, root: &Utf8Path) {
        let entries = std::fs::read_dir(from).unwrap_or_else(|e| panic!("fixture {from}: {e}"));
        for entry in entries {
            let entry = entry.unwrap_or_else(|e| panic!("fixture {from}: {e}"));
            let path =
                Utf8PathBuf::from_path_buf(entry.path()).unwrap_or_else(|p| panic!("{} is not UTF-8", p.display()));
            let relative = path.strip_prefix(root).unwrap_or(&path);
            let to = self.root().join(relative);
            if path.is_dir() {
                std::fs::create_dir_all(&to).unwrap_or_else(|e| panic!("fixture {to}: {e}"));
                self.copy(&path, root);
            } else {
                std::fs::copy(&path, &to).unwrap_or_else(|e| panic!("fixture {to}: {e}"));
            }
        }
    }
}
