//! Asking the disk for the bytes of many drafts at once.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread::{Builder, Scope};

use super::Draft;
use crate::error::Error;

/// How many threads help to sync now, whoever's the drafts are: as many for each writer would grow until the system refuses
/// the server a thread it cannot do without.
static HELPING: AtomicUsize = AtomicUsize::new(0);

/// The right to one thread of those, given back when dropped.
struct Spare;

impl Spare {
    fn take() -> Option<Self> {
        let more = |helping| (helping + 1 < Draft::TOGETHER).then_some(helping + 1);
        // Made only once there is a place: one that is dropped gives one back.
        HELPING.try_update(Ordering::Relaxed, Ordering::Relaxed, more).ok().map(|_| Self)
    }
}

impl Drop for Spare {
    fn drop(&mut self) {
        HELPING.fetch_sub(1, Ordering::Relaxed);
    }
}

impl Draft {
    /// How many are worth keeping at once: the disk is asked for all of them together, and each is open until then.
    pub const TOGETHER: usize = 16;

    /// Syncs each, and says what that came to, in their order. Whoever asks does it with those who help, and alone when there
    /// are none.
    pub(super) fn sync_all(drafts: &[Self]) -> Vec<exn::Result<(), Error>> {
        let next = AtomicUsize::new(0);
        let one = || {
            let at = next.fetch_add(1, Ordering::Relaxed);
            drafts.get(at).map(|draft| (at, draft.sync()))
        };
        let work = || std::iter::from_fn(one).collect::<Vec<_>>();
        let mut done = std::thread::scope(|scope| {
            let (mut done, mut helping) = (Vec::new(), Vec::new());
            // Asked again before each: those who help another now may be free by then.
            loop {
                let left = next.load(Ordering::Relaxed) + 1..drafts.len();
                helping.extend(left.map_while(|_| Self::help(scope, &work)));
                let Some(synced) = one() else { break };
                done.push(synced);
            }
            for each in helping {
                done.extend(each.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)));
            }
            done
        });
        done.sort_unstable_by_key(|(at, _)| *at);
        done.into_iter().map(|(_, synced)| synced).collect()
    }

    /// One more who does this `work`; `None` when there are enough, or the system has no thread to give.
    fn help<'scope, T: Send + 'scope>(
        scope: &'scope Scope<'scope, '_>,
        work: &'scope (impl Fn() -> T + Sync),
    ) -> Option<std::thread::ScopedJoinHandle<'scope, T>> {
        let spare = Spare::take()?;
        let run = move || {
            let _spare = spare;
            work()
        };
        Builder::new().spawn_scoped(scope, run).ok()
    }
}

#[cfg(test)]
mod tests {
    use std::fs::File;
    use std::os::fd::OwnedFd;
    use std::sync::Arc;

    use rustix::process::{Resource, Rlimit, geteuid, getrlimit, setrlimit};

    use camino::Utf8PathBuf;
    use model::Path;

    use tempfile::TempDir;

    use super::{Draft, Spare};
    use crate::{Inbox, Places, Room};

    fn path(at: usize) -> Path {
        format!("{at}.md").parse().unwrap()
    }

    /// An inbox for so many files.
    fn there(count: usize) -> (TempDir, Arc<Inbox>) {
        let temp = tempfile::tempdir().unwrap();
        let at = Utf8PathBuf::from_path_buf(temp.path().to_owned()).unwrap();
        let changes = std::num::NonZeroUsize::MIN;
        let room = Room { files: count, file_bytes: 10, total_bytes: 1000, changes, spare: 0 };
        let inbox = Arc::new(Inbox::open(Places::under(&at), room).unwrap());
        (temp, inbox)
    }

    /// Keeps so many at once, and reads them again.
    fn kept(count: usize) {
        let (_temp, inbox) = there(count);
        let drafts = (0..count).map(|at| {
            let mut draft = inbox.draft(&path(at)).unwrap();
            draft.write(0, at.to_string().as_bytes()).unwrap();
            draft
        });
        let drafts = drafts.collect();
        assert!(Draft::keep_all(drafts).into_iter().all(|kept| kept.is_ok()));
        for at in 0..count {
            let said = std::io::read_to_string(inbox.read(&path(at)).unwrap()).unwrap();
            assert_eq!(said, at.to_string());
        }
    }

    #[test]
    fn all_are_kept_where_the_system_gives_no_thread() {
        if geteuid().is_root() {
            eprintln!("not tried: root is refused no thread");
            return;
        }
        let before = getrlimit(Resource::Nproc);
        setrlimit(Resource::Nproc, Rlimit { current: Some(1), ..before }).unwrap();
        let refused = std::thread::Builder::new().spawn(|| ()).is_err();
        kept(Draft::TOGETHER);
        setrlimit(Resource::Nproc, before).unwrap();
        assert!(refused, "a thread was given, so this shows nothing");
    }

    #[test]
    fn a_draft_the_disk_does_not_take_is_not_kept_and_takes_none_of_the_others_along() {
        let (_temp, inbox) = there(3);
        let mut drafts: Vec<_> = (0..3).map(|at| inbox.draft(&path(at)).unwrap()).collect();
        // A pipe is no file that can be synced.
        drafts[1].file = File::from(OwnedFd::from(std::io::pipe().unwrap().1));
        let kept: Vec<_> = Draft::keep_all(drafts).iter().map(Result::is_ok).collect();
        assert_eq!(kept, [true, false, true]);
        assert!(inbox.read(&path(1)).is_err());
    }

    #[test]
    fn no_more_help_than_one_batch_takes_however_many_ask() {
        let all: Vec<_> = std::iter::from_fn(Spare::take).collect();
        assert_eq!(all.len(), Draft::TOGETHER - 1);
        assert!(Spare::take().is_none() && Spare::take().is_none());
        kept(Draft::TOGETHER);
        drop(all);
        kept(Draft::TOGETHER);
        assert!(Spare::take().is_some());
    }
}
