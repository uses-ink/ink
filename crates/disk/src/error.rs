mod coded;

use camino::Utf8PathBuf;
use model::Size;

/// A disk operation that failed; the io error is its cause.
///
/// Each variant names its stable code, documented in `docs/reference/codes.md`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, strum::IntoStaticStr, strum::VariantNames)]
#[non_exhaustive]
pub enum Error {
    /// A file or folder could not be read.
    #[error("could not read {path}")]
    #[strum(serialize = "disk.read")]
    Read {
        /// Where.
        path: Utf8PathBuf,
    },
    /// A file ink keeps for itself holds something else.
    #[error("{path} is not what ink wrote there")]
    #[strum(serialize = "disk.garbled")]
    Garbled {
        /// The file.
        path: Utf8PathBuf,
    },
    /// A file or folder could not be written.
    #[error("could not write {path}")]
    #[strum(serialize = "disk.write")]
    Write {
        /// Where.
        path: Utf8PathBuf,
    },
    /// The output folder holds files ink did not write, so ink will not replace it.
    #[error("{path} holds {file}, which ink did not write")]
    #[strum(serialize = "disk.foreign")]
    Foreign {
        /// The folder.
        path: Utf8PathBuf,
        /// The first such file.
        file: String,
    },
    /// A folder that was to be new has something in it.
    #[error("{path} is not empty")]
    #[strum(serialize = "disk.taken")]
    Taken {
        /// The folder.
        path: Utf8PathBuf,
    },
    /// The output is a link to a folder that does not exist.
    #[error("{path} is a link to nothing")]
    #[strum(serialize = "disk.link")]
    Link {
        /// The link.
        path: Utf8PathBuf,
    },
    /// A file where a folder of files belongs.
    #[error("{path} is a file, not a folder")]
    #[strum(serialize = "disk.file")]
    File {
        /// The file.
        path: Utf8PathBuf,
    },
    /// The output folder holds the folder being built; replacing it would delete the sources.
    #[error("{path} holds {folder}, the folder being built")]
    #[strum(serialize = "disk.holds")]
    Holds {
        /// The output folder.
        path: Utf8PathBuf,
        /// The folder being built.
        folder: Utf8PathBuf,
    },
    /// A folder of files and the folder of its unfinished uploads are not apart.
    #[error("{path} and {other} are one inside the other")]
    #[strum(serialize = "disk.nested")]
    Nested {
        /// The folder of files.
        path: Utf8PathBuf,
        /// The folder of unfinished uploads.
        other: Utf8PathBuf,
    },
    /// The new site is in place, and the one before it could not be deleted.
    #[error("the site is in place, but the one before it is still at {path}")]
    #[strum(serialize = "disk.old")]
    Old {
        /// Where the old one is.
        path: Utf8PathBuf,
    },
    /// The folder is past the host's limits; the cause says which.
    #[error("{path} was not read to the end")]
    #[strum(serialize = "disk.refused")]
    Refused {
        /// The folder.
        path: Utf8PathBuf,
    },
    /// Nothing is at a path.
    #[error("{path} is not there")]
    #[strum(serialize = "disk.missing")]
    Missing {
        /// The path.
        path: Utf8PathBuf,
    },
    /// Something is already at a path of a writer's folder.
    #[error("{path} is already there")]
    #[strum(serialize = "disk.exists")]
    Exists {
        /// The path.
        path: Utf8PathBuf,
    },
    /// A folder to delete still holds something.
    #[error("{path} is not empty")]
    #[strum(serialize = "disk.occupied")]
    Occupied {
        /// The folder.
        path: Utf8PathBuf,
    },
    /// A folder where a file belongs.
    #[error("{path} is a folder, not a file")]
    #[strum(serialize = "disk.folder")]
    Folder {
        /// The folder.
        path: Utf8PathBuf,
    },
    /// An uploaded file is larger than the host takes.
    #[error("{path} is larger than {limit}, the most one file may hold")]
    #[strum(serialize = "disk.big")]
    Big {
        /// The file.
        path: Utf8PathBuf,
        /// The most bytes of a file.
        limit: Size,
    },
    /// A writer's folder has no room for more bytes.
    #[error("your folder is full: it may hold {limit}")]
    #[strum(serialize = "disk.full")]
    Full {
        /// The most bytes of a folder.
        limit: Size,
    },
    /// A writer's folder has no room for more files.
    #[error("your folder is full: it may hold {limit} files and folders")]
    #[strum(serialize = "disk.many")]
    Many {
        /// The most files and folders of a folder.
        limit: usize,
    },
    /// There is room for the file in place of the one that is there, which another upload has taken already.
    #[error("{path} is still being sent by another session of yours, and there is no room for both")]
    #[strum(serialize = "disk.twice")]
    Twice {
        /// The file.
        path: Utf8PathBuf,
    },
    /// Something would be in more folders than a writer's folder takes.
    #[error("{path} is too many folders down: {limit} is the most")]
    #[strum(serialize = "disk.deep")]
    Deep {
        /// The path.
        path: Utf8PathBuf,
        /// The most folders one thing may be in.
        limit: usize,
    },
    /// The disk has no more room for anyone.
    #[error("the server is out of disk space, which is not your doing")]
    #[strum(serialize = "disk.short")]
    Short,
    /// The folder of a writer who is leaving, which takes nothing more.
    #[error("{path} is not taken: everything here is being deleted")]
    #[strum(serialize = "disk.shut")]
    Shut {
        /// What was sent.
        path: Utf8PathBuf,
    },
    /// Whoever asks could change the folder and may not any more.
    #[error("{path} is not changed: you may change nothing here any more")]
    #[strum(serialize = "disk.barred")]
    Barred {
        /// What was to change.
        path: Utf8PathBuf,
    },
    /// Somebody else keeps the lock of a writer's folder for longer than it is waited for.
    #[error("something else is changing these files: try again in a moment")]
    #[strum(serialize = "disk.changing")]
    Changing,
    /// What an undo would bring back is what is there.
    #[error("{path} is like that already: those changes took each other back")]
    #[strum(serialize = "disk.same")]
    Same {
        /// The folder.
        path: Utf8PathBuf,
    },
    /// The site has so many files that their list is longer than a server reads.
    #[error("the site has too many files: their list is longer than {limit}")]
    #[strum(serialize = "disk.crowded")]
    Crowded {
        /// The most bytes of the list.
        limit: Size,
    },
    /// The folder is not valid UTF-8 or has no parent to build beside.
    #[error("{path} cannot hold a site")]
    #[strum(serialize = "disk.place")]
    Place {
        /// The path, as far as it could be shown.
        path: String,
    },
}
