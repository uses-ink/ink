#[cfg(test)]
mod busy;
mod claim;
mod erase;
mod full;
mod gate;
#[cfg(test)]
mod killed;
#[cfg(test)]
mod shape;
mod still;
mod taken;
mod upgrade;
mod writer;

use std::fs::DirBuilder;
use std::io::ErrorKind;
use std::os::unix::fs::DirBuilderExt as _;
use std::sync::Arc;

use camino::{Utf8Path, Utf8PathBuf};
use disk::{Hold, Lock, Places, whole};
use exn::ResultExt;
use model::Handle;

use crate::error::Error;

pub use claim::Claim;
pub use full::Full;
pub use upgrade::Outlook;
#[cfg(test)]
pub(crate) use writer::Own;

/// Where the server keeps everything, under one folder: what is a writer's in `writers/<handle>`, all that can be made
/// again in `scratch`, and what is of all of them beside those. Both are on one file system, or a writer's folder could not
/// change places with the one of before.
#[derive(Debug, Clone)]
pub struct Layout {
    root: Utf8PathBuf,
    /// Held by a command for as long as it has the folder, so that no upgrade changes it meanwhile.
    _still: Option<Arc<Hold>>,
    /// How long a writer's folder, and the folder's layout, are waited for.
    lock: Lock,
}

impl Layout {
    /// Everything under `root`.
    #[must_use]
    pub fn new(root: impl Into<Utf8PathBuf>) -> Self {
        Self { root: root.into(), _still: None, lock: Places::WAIT }
    }

    /// The folder everything is in.
    #[must_use]
    pub fn root(&self) -> &Utf8Path {
        &self.root
    }

    /// The same, where a writer's folder and the layout are waited for no longer than `lock` says.
    #[must_use]
    pub fn waiting(mut self, lock: Lock) -> Self {
        self.lock = lock;
        self
    }

    /// The server's own key.
    #[must_use]
    pub fn host_key(&self) -> Utf8PathBuf {
        self.root.join("host_key")
    }

    /// What the addresses of all drafts are made from.
    #[must_use]
    pub fn secret(&self) -> Utf8PathBuf {
        self.root.join("secret")
    }

    /// The folder of writers' keys.
    #[must_use]
    pub fn keys(&self) -> Utf8PathBuf {
        self.root.join("keys")
    }

    /// The folder of what writers call the computers their keys are on.
    #[must_use]
    pub fn labels(&self) -> Utf8PathBuf {
        self.root.join("labels")
    }

    /// The folder of invites nobody has used.
    #[must_use]
    pub fn invites(&self) -> Utf8PathBuf {
        self.root.join("invites")
    }

    /// The folder that says whose each served domain is.
    #[must_use]
    pub fn names(&self) -> Utf8PathBuf {
        self.root.join("names")
    }

    /// The folder of the domains the host blocked.
    #[must_use]
    pub fn blocked(&self) -> Utf8PathBuf {
        self.root.join("blocked")
    }

    /// The folder of everyone there ever was, each in one of their own.
    #[must_use]
    pub fn writers(&self) -> Utf8PathBuf {
        self.root.join("writers")
    }

    /// The folder of all that can be made again, which a backup leaves out.
    #[must_use]
    pub fn scratch(&self) -> Utf8PathBuf {
        self.root.join("scratch")
    }

    /// The folder of all that builds and pushes write, where a program that was taken over could write without end. A host
    /// can give it a volume of its own: a full one takes no room from anything else.
    #[must_use]
    pub fn builds(&self) -> Utf8PathBuf {
        self.scratch().join("builds")
    }

    /// ink's own site.
    #[must_use]
    pub fn home(&self) -> Utf8PathBuf {
        self.scratch().join("home")
    }

    /// The folder that names whose folder changed since their site was built.
    #[must_use]
    pub fn dues(&self) -> Utf8PathBuf {
        self.scratch().join("due")
    }

    /// There while a writer's folder holds what their site does not.
    #[must_use]
    pub fn due(&self, handle: &Handle) -> Utf8PathBuf {
        self.dues().join(handle.as_str())
    }

    /// The day the numbers of everyone last aged.
    #[must_use]
    pub fn aged(&self) -> Utf8PathBuf {
        self.scratch().join("aged")
    }

    /// The folder of when each writer's next post is due, for those who have one that waits.
    #[must_use]
    pub fn aheads(&self) -> Utf8PathBuf {
        self.scratch().join("ahead")
    }

    /// When a writer's next post is due.
    #[must_use]
    pub fn ahead(&self, handle: &Handle) -> Utf8PathBuf {
        self.aheads().join(handle.as_str())
    }

    /// There once a writer is closed, deleted or let in again, until a backup that knows it is made
    /// (`deploy/ink-backup.service`): one from before would bring them back.
    #[must_use]
    pub fn parted(&self) -> Utf8PathBuf {
        self.scratch().join("parted")
    }

    /// Makes a folder and those above it, for this user alone, and waits until their names are safe on the disk: what is
    /// written into one is no safer than it.
    pub(crate) fn make(path: &Utf8Path) -> exn::Result<(), Error> {
        let failed = || Error::Keep { path: path.to_owned() };
        if path.is_dir() {
            return Ok(());
        }
        if let Some(above) = path.parent().filter(|above| !above.as_str().is_empty()) {
            Self::make(above)?;
        }
        match DirBuilder::new().mode(0o700).create(path) {
            Err(error) if error.kind() == ErrorKind::AlreadyExists && path.is_dir() => Ok(()),
            made => made.and_then(|()| whole::settle(path)).or_raise(failed),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Layout;

    #[test]
    fn the_backup_leaves_out_what_is_made_again_and_nothing_else() {
        let unit = include_str!("../../../deploy/ink-backup.service");
        let left: Vec<_> = unit.split_whitespace().filter_map(|word| word.strip_prefix("--exclude=")).collect();
        let layout = Layout::new("/var/lib/ink");
        // The keys of writers' domains are Caddy's to order again, and not ours to keep.
        assert_eq!(left, [layout.scratch().as_str(), "/var/lib/caddy/.local/share/caddy/certificates"]);
    }

    #[test]
    fn what_a_build_may_change_and_what_is_on_its_way_can_be_made_again_and_what_was_sent_cannot() {
        let layout = Layout::new("/var/lib/ink");
        let wren = "wren".parse().unwrap();
        let places = layout.places(&wren);
        let written = [layout.site(&wren), layout.cache(&wren), layout.incoming(&wren)];
        assert!(written.iter().all(|path| path.starts_with(layout.builds())), "{written:?}");
        let made = [layout.builds(), places.drafts, places.before, places.due, layout.home()];
        assert!(made.iter().all(|path| path.starts_with(layout.scratch())), "{made:?}");
        let own = [layout.who(&wren), layout.reads(&wren), layout.repo(&wren)];
        let kept = own.into_iter().chain([places.files, places.aside, layout.secret()]);
        kept.for_each(|path| assert!(!path.starts_with(layout.scratch()), "{path}"));
    }
}
