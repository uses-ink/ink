use camino::{Utf8Path, Utf8PathBuf};
use disk::Room;
use model::Address;

/// One folder to build.
#[derive(Debug)]
pub struct Job {
    /// What all of the others are in. A report names them from here: a writer has no use for the rest.
    pub root: Utf8PathBuf,
    /// What titles the site when its settings do not: whose it is.
    pub name: String,
    pub folder: Utf8PathBuf,
    pub site: Utf8PathBuf,
    pub cache: Utf8PathBuf,
    pub address: Address,
    /// Where the server itself is, which the site leads to.
    pub ink: Address,
    pub room: Room,
    /// The most notes a report shows.
    pub notes: usize,
}

impl Job {
    /// One of its folders, from the one all are in.
    pub(super) fn within<'a>(&'a self, path: &'a Utf8Path) -> &'a Utf8Path {
        path.strip_prefix(&self.root).unwrap_or(path)
    }
}
