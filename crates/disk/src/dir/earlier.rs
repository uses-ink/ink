use std::collections::BTreeMap;
use std::fs::Metadata;
use std::time::SystemTime;

use camino::{Utf8Path, Utf8PathBuf};
use model::{Artifact, Artifacts, Codec, Hash, Path, Route};

use super::held::Held;
use super::mark::{Entry, Mark};

/// The site that is there while the next one is written: a file that is the same in both is one file with two
/// names, so a build writes only what changed.
pub(super) struct Earlier {
    root: Utf8PathBuf,
    files: BTreeMap<Route, Entry>,
    /// Each file as it is now.
    there: BTreeMap<String, Metadata>,
    /// When its build was done: a file changed since is not what that build wrote.
    done: SystemTime,
}

impl Earlier {
    /// The site at `root`, which holds this, if a build that compressed as `squeeze` says got to its end there.
    pub(super) fn of(root: &Utf8Path, held: Held, squeeze: Hash) -> Option<Self> {
        let Held { mark, files: there } = held;
        let done = there.get(Mark::NAME)?.modified().ok()?;
        (mark.squeeze == Some(squeeze)).then(|| Self { root: root.to_owned(), files: mark.files, there, done })
    }

    /// Whether it is this site, each file as its build left it, and nothing else.
    pub(super) fn is(&self, files: &BTreeMap<Route, Entry>, artifacts: &Artifacts) -> bool {
        let same = |(route, entry): (&Route, &Entry)| {
            let known = self.files.get(route).filter(|known| Entry { copies: known.copies, ..*entry } == **known)?;
            let (kept, _) = self.kept(route, artifacts.get(route)?, known)?;
            Some(kept.len())
        };
        // And the mark.
        let kept = files.iter().map(same).sum::<Option<usize>>();
        files.len() == self.files.len() && kept.is_some_and(|kept| kept + 1 == self.there.len())
    }

    /// Gives a file and its copies their names in `next` too, and says how many bytes the copies have. `None` when
    /// they are not all there as the build left them, or cannot have two names: then none has.
    pub(super) fn link(&self, next: &Utf8Path, route: &Route, artifact: &Artifact, hash: Hash) -> Option<u64> {
        let entry = self.files.get(route).filter(|entry| (entry.hash, entry.media) == (hash, artifact.media))?;
        let (files, bytes) = self.kept(route, artifact, entry)?;
        for (at, file) in files.iter().enumerate() {
            if std::fs::hard_link(self.root.join(file.as_str()), next.join(file.as_str())).is_err() {
                for linked in files.iter().take(at) {
                    // One that stays is in the way of the file written next, which says so.
                    let _ = std::fs::remove_file(next.join(linked.as_str()));
                }
                return None;
            }
        }
        Some(bytes)
    }

    /// A file and its copies, and how many bytes the copies have, if nobody touched them since the build.
    fn kept(&self, route: &Route, artifact: &Artifact, entry: &Entry) -> Option<(Vec<Path>, u64)> {
        let file = route.output();
        let size = |file: &Path| {
            let meta = self.there.get(file.as_str())?;
            (meta.is_file() && meta.modified().ok()? <= self.done).then_some(meta.len())
        };
        let mut files = vec![file.clone()];
        files.extend(Codec::of(artifact.media).iter().map(|codec| codec.copy(&file)));
        let bytes = files.iter().skip(1).map(size).sum::<Option<u64>>()?;
        let whole = size(&file)? == u64::try_from(artifact.bytes.len()).ok()? && bytes == entry.copies;
        whole.then_some((files, bytes))
    }
}
