use std::io::Read as _;
use std::sync::Arc;

use disk::{Draft, Inbox, Tally};
use model::{Path, Place};

use crate::note::{Left, Note};

/// A writer's folder as a push changes it. What did not come from a push stays as it is.
pub struct Folder<'a> {
    inbox: &'a Arc<Inbox>,
    pub tally: Tally<Note>,
    /// Whether a file is missing that the same push could bring another time.
    pub lost: bool,
    /// Whether a file is still there that should be gone.
    pub stuck: bool,
    /// Files that wait to be kept together.
    waiting: Vec<Draft>,
}

impl<'a> Folder<'a> {
    /// How many files are kept together: the disk is asked for that many at once, and each is open until then.
    const TOGETHER: usize = 16;

    pub fn new(inbox: &'a Arc<Inbox>, notes: usize) -> Self {
        Self { inbox, tally: Tally::new(notes), lost: false, stuck: false, waiting: Vec::new() }
    }

    /// Deletes a file, and the folders that are empty without it, as git does.
    pub fn gone(&mut self, name: &str) {
        // What is in the folder decides what goes.
        self.land();
        let Ok(path) = name.parse::<Path>() else { return };
        // One that is not there may have been deleted another way, or never kept; and a folder there is not what was pushed.
        if self.inbox.find(&Place::At(path.clone())).is_ok_and(|there| there.folder) {
            return;
        }
        match self.inbox.remove(&path) {
            Ok(()) => {}
            Err(error) if matches!(*error, disk::Error::Missing { .. }) => return,
            Err(error) => {
                (self.lost, self.stuck) = (true, true);
                return self.tally.refuse(disk::Refusal::of(&error));
            }
        }
        self.tally.changed = true;
        let mut above = path.parent();
        while let Some(folder) = above.filter(|folder| self.inbox.clear(folder).is_ok()) {
            above = folder.parent();
        }
    }

    /// Puts a file where it goes, unless it is there already.
    pub fn file(&mut self, name: String, bytes: &[u8]) {
        let path = match name.parse::<Path>() {
            Ok(path) => path,
            Err(why) => return self.tally.refuse(disk::Refusal::Name { name, why }),
        };
        if self.same(&path, bytes) {
            return;
        }
        let written = self.inbox.draft(&path).and_then(|mut draft| {
            draft.write(0, bytes)?;
            Ok(draft)
        });
        match written {
            Ok(mut draft) => {
                draft.wait();
                self.waiting.push(draft);
            }
            Err(error) => self.refuse(&error),
        }
        if self.waiting.len() >= Self::TOGETHER {
            self.land();
        }
    }

    /// Keeps the files that wait.
    pub fn land(&mut self) {
        for kept in Draft::keep_all(std::mem::take(&mut self.waiting)) {
            match kept {
                Ok(()) => self.tally.changed = true,
                Err(error) => self.refuse(&error),
            }
        }
    }

    /// Says why something is not kept.
    pub fn refuse(&mut self, error: &exn::Exn<disk::Error>) {
        self.lost = true;
        self.tally.refuse(disk::Refusal::of(error));
    }

    /// Says why something in the commit is not in the folder.
    pub fn left(&mut self, name: String, why: Left) {
        let note = Note::Left { name, why };
        if why.short() { self.tally.refuse(note) } else { self.tally.note(note) }
    }

    fn same(&self, path: &Path, bytes: &[u8]) -> bool {
        let there = self
            .inbox
            .read(path)
            .ok()
            .filter(|there| there.metadata().is_ok_and(|there| there.len() == bytes.len() as u64));
        let mut held = Vec::with_capacity(bytes.len());
        there.is_some_and(|mut there| there.read_to_end(&mut held).is_ok()) && held == bytes
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt as _;
    use std::sync::Arc;

    use camino::Utf8PathBuf;
    use disk::{Inbox, Places, Room};

    use super::Folder;

    #[test]
    fn a_name_that_leads_out_is_not_followed() {
        let temp = tempfile::tempdir().unwrap();
        let at = |name: &str| Utf8PathBuf::from_path_buf(temp.path().join(name)).unwrap();
        let room = Room { files: 9, file_bytes: 9, total_bytes: 99, changes: std::num::NonZeroUsize::MIN, spare: 0 };
        let inbox = Arc::new(Inbox::open(Places::under(&at("")), room).unwrap());
        std::fs::write(at("beside.md"), "mine").unwrap();
        let mut folder = Folder::new(&inbox, 9);
        let names = ["../beside.md", "/beside.md", "a/../../beside.md", ".", "", "a//b", "a\\b"];
        for name in names {
            folder.gone(name);
            folder.file(name.to_owned(), b"theirs");
            folder.land();
        }
        assert_eq!((folder.tally.notes.len(), folder.tally.changed), (names.len(), false));
        assert_eq!(std::fs::read(at("beside.md")).unwrap(), b"mine");
        assert_eq!(std::fs::read_dir(at("files")).unwrap().count(), 0);
    }

    #[test]
    fn a_file_that_does_not_go_is_told() {
        let temp = tempfile::tempdir().unwrap();
        let at = |name: &str| Utf8PathBuf::from_path_buf(temp.path().join(name)).unwrap();
        let room = Room { files: 9, file_bytes: 9, total_bytes: 99, changes: std::num::NonZeroUsize::MIN, spare: 0 };
        let inbox = Arc::new(Inbox::open(Places::under(&at("")), room).unwrap());
        let mut folder = Folder::new(&inbox, 9);
        folder.file("a/b.md".to_owned(), b"x");
        folder.land();
        let may = |mode| std::fs::set_permissions(at("files/a"), std::fs::Permissions::from_mode(mode)).unwrap();
        may(0o500);
        folder.gone("a/c.md");
        assert!(!folder.stuck, "it was never there");
        folder.file("c".to_owned(), b"x");
        folder.land();
        folder.gone("c/d.md");
        assert!(!folder.stuck && at("files/c").exists(), "a file stands where its folder was");
        folder.gone("a/b.md");
        may(0o700);
        assert!(folder.stuck && folder.lost && folder.tally.short);
    }

    #[test]
    fn a_file_that_is_there_already_changes_nothing() {
        let temp = tempfile::tempdir().unwrap();
        let at = |name: &str| Utf8PathBuf::from_path_buf(temp.path().join(name)).unwrap();
        let room = Room { files: 9, file_bytes: 9, total_bytes: 99, changes: std::num::NonZeroUsize::MIN, spare: 0 };
        let inbox = Arc::new(Inbox::open(Places::under(&at("")), room).unwrap());
        let changed = |bytes: &[u8]| {
            let mut folder = Folder::new(&inbox, 9);
            folder.file("a.md".to_owned(), bytes);
            folder.land();
            folder.tally.changed
        };
        assert_eq!([&b"one"[..], b"one", b"two", b"twos"].map(changed), [true, false, true, true]);
        assert_eq!(std::fs::read(at("files/a.md")).unwrap(), b"twos");
    }

    #[test]
    fn a_folder_goes_with_its_last_file_and_no_sooner() {
        let temp = tempfile::tempdir().unwrap();
        let at = |name: &str| Utf8PathBuf::from_path_buf(temp.path().join(name)).unwrap();
        let room = Room { files: 9, file_bytes: 9, total_bytes: 99, changes: std::num::NonZeroUsize::MIN, spare: 0 };
        let inbox = Arc::new(Inbox::open(Places::under(&at("")), room).unwrap());
        let mut folder = Folder::new(&inbox, 9);
        for name in ["a/b/c.md", "a/d.md"] {
            folder.file(name.to_owned(), b"x");
        }
        folder.gone("a/b/c.md");
        assert!(!at("files/a/b").exists() && at("files/a/d.md").exists());
        folder.gone("a/d.md");
        assert!(!at("files/a").exists());
    }
}
