#[cfg(test)]
mod tests;

use std::collections::BTreeSet;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use notify::event::{AccessKind, AccessMode, CreateKind, ModifyKind, RenameMode};
use notify::{Event, EventKind, EventKindMask, RecommendedWatcher, RecursiveMode, Watcher as _};
use tokio::time::Instant;

/// A folder being watched. Changes queue from the moment it is made, so one that comes while a build runs
/// is still there after it.
pub struct Watch {
    changes: Receiver<Result<Step, io::Error>>,
    send: Sender<Result<Step, io::Error>>,
    watcher: RecommendedWatcher,
    root: PathBuf,
    /// The device and inode being watched: a folder moved away and made again is another one.
    seen: Option<(u64, u64)>,
    settle: Duration,
}

/// Why to build again.
pub struct Round {
    /// Whether files changed.
    pub saved: bool,
    /// What the watcher could not see.
    pub missed: Vec<io::Error>,
}

/// What became of files.
enum Step {
    /// They are new, and empty.
    New(Vec<PathBuf>),
    /// They are written to.
    Open(Vec<PathBuf>),
    /// They are whole: closed by who wrote them, or moved here.
    Whole(Vec<PathBuf>),
    /// They are no longer there.
    Gone(Vec<PathBuf>),
    /// Something else, or nobody knows what.
    Other,
    /// None changed: what a build left for later was made.
    Made,
}

impl Step {
    /// What this says happened to these files; `None` when it was said already.
    fn of(kind: EventKind, paths: Vec<PathBuf>) -> Option<Self> {
        Some(match kind {
            EventKind::Create(CreateKind::File) => Self::New(paths),
            EventKind::Modify(ModifyKind::Data(_)) => Self::Open(paths),
            EventKind::Access(AccessKind::Close(AccessMode::Write))
            | EventKind::Modify(ModifyKind::Name(RenameMode::To)) => Self::Whole(paths),
            EventKind::Modify(ModifyKind::Name(RenameMode::From)) | EventKind::Remove(_) => Self::Gone(paths),
            // Where it came from and where it went were each told alone.
            EventKind::Modify(ModifyKind::Name(RenameMode::Both)) => return None,
            _ => Self::Other,
        })
    }
}

/// How far an editor is with what it saves. Some write into the file, some write another and move it there, and some move
/// the file away first.
#[derive(Default)]
struct Save {
    /// Files made since it began.
    new: BTreeSet<PathBuf>,
    /// Files that are half written, or were there before and are gone.
    open: BTreeSet<PathBuf>,
}

impl Save {
    /// Whether every file is as it is meant to be, as far as anyone can tell.
    fn take(&mut self, step: Step) -> bool {
        match step {
            Step::New(paths) => {
                self.open.extend(paths.iter().cloned());
                self.new.extend(paths);
                false
            }
            Step::Open(paths) => {
                self.open.extend(paths);
                false
            }
            Step::Whole(paths) => {
                self.open.retain(|path| !paths.contains(path));
                self.open.is_empty()
            }
            Step::Gone(paths) => {
                for path in paths {
                    if self.new.remove(&path) {
                        self.open.remove(&path);
                    } else {
                        self.open.insert(path);
                    }
                }
                false
            }
            Step::Other => false,
            Step::Made => self.open.is_empty(),
        }
    }
}

impl Watch {
    /// How long to wait for more once every file is whole: for one that is moved to its place now.
    const WHOLE: Duration = Duration::from_millis(5);
    /// How many times as long as `settle` a change waits at most, or a file that is written to without end would hold up
    /// all others.
    const LONGEST: u32 = 8;

    /// Watches `folder`. A change counts once every file is whole again, or else once the folder was quiet for `settle`.
    /// Links inside are not followed and hidden files do not count, as in a build.
    pub fn new(folder: &Path, settle: Duration) -> io::Result<Self> {
        let root = folder.canonicalize()?;
        let (send, changes) = channel();
        let kinds = EventKindMask::CREATE
            | EventKindMask::REMOVE
            | EventKindMask::MODIFY_DATA
            | EventKindMask::MODIFY_NAME
            | EventKindMask::ACCESS_CLOSE;
        let config = notify::Config::default().with_event_kinds(kinds).with_follow_symlinks(false);
        let within = root.clone();
        let tells = send.clone();
        let shown = move |path: &PathBuf| {
            let hidden = |part: Component<'_>| part.as_os_str().to_string_lossy().starts_with('.');
            path.strip_prefix(&within).is_ok_and(|inside| !inside.components().any(hidden))
        };
        let tell = move |found: notify::Result<Event>| {
            let change = match found {
                // Changes that were lost may have been to any file.
                Ok(event) if event.need_rescan() => Ok(Step::Other),
                Ok(Event { kind, mut paths, .. }) => {
                    paths.retain(&shown);
                    let Some(step) =
                        Some(paths).filter(|paths| !paths.is_empty()).and_then(|paths| Step::of(kind, paths))
                    else {
                        return;
                    };
                    Ok(step)
                }
                Err(error) => Err(Self::plain(error)),
            };
            // Nobody listens any more once the preview stops.
            let _ = tells.send(change);
        };
        let mut watcher = RecommendedWatcher::new(tell, config).map_err(Self::plain)?;
        // The folder above says when this one is moved away or made again.
        if let Some(above) = root.parent() {
            watcher.watch(above, RecursiveMode::NonRecursive).map_err(Self::plain)?;
        }
        watcher.watch(&root, RecursiveMode::Recursive).map_err(Self::plain)?;
        let seen = Self::identity(&root);
        Ok(Self { changes, send, watcher, root, seen, settle })
    }

    /// Says that what a build left for later was made, which is a round of its own.
    pub fn made(&self) -> impl Fn() + Send + 'static {
        let send = self.send.clone();
        move || {
            // Nobody listens any more once the preview stops.
            let _ = send.send(Ok(Step::Made));
        }
    }

    /// Waits for a change and takes every one that goes with it.
    pub fn next(&mut self) -> Option<Round> {
        let mut step = Some(self.changes.recv().ok()?);
        let last = Instant::now() + self.settle * Self::LONGEST;
        let (mut save, mut saved, mut missed) = (Save::default(), false, Vec::new());
        while let Some(told) = step {
            saved |= !matches!(told, Ok(Step::Made));
            let whole = match told {
                Ok(step) => save.take(step),
                Err(error) => {
                    missed.push(error);
                    false
                }
            };
            let wait = if whole { Self::WHOLE } else { self.settle };
            step = self.changes.recv_timeout(wait.min(last.saturating_duration_since(Instant::now()))).ok();
        }
        let now = Self::identity(&self.root);
        if now.is_some() && now != self.seen {
            // The old watch may have gone with its folder, which is what was wanted.
            let _ = self.watcher.unwatch(&self.root);
            missed.extend(self.watcher.watch(&self.root, RecursiveMode::Recursive).map_err(Self::plain).err());
        }
        self.seen = now;
        Some(Round { saved, missed })
    }

    /// What the system said, when that is what went wrong, so that it is told as every other error of the system.
    fn plain(error: notify::Error) -> io::Error {
        match error.kind {
            notify::ErrorKind::Io(error) => error,
            _ => io::Error::other(error),
        }
    }

    fn identity(root: &Path) -> Option<(u64, u64)> {
        root.metadata().ok().map(|found| (found.dev(), found.ino()))
    }
}
