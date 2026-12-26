use disk::Found;
use model::{Path, Place};
use show::Tone;
use tokio::task::block_in_place;

use super::Visit;

/// A file as it was when its text was put beside the list: none where it was not there.
pub type Shown = (Path, Option<Found>);

/// What is done meanwhile to a file someone reads, or is asked about. Nothing moves under them: they are told.
impl Visit<'_> {
    pub(super) fn found(&self, path: &Path) -> Option<Found> {
        block_in_place(|| self.desk.inbox.find(&Place::At(path.clone()))).ok()
    }

    /// Says that what they see is not what is there.
    pub(super) fn tell(&mut self) {
        if self.tui.rests() {
            return;
        }
        let Some((path, shown)) = &self.shown else { return };
        let now = self.found(path);
        if now != *shown {
            // Not where it was done: what `e` gives sends it back from the computer they sit at.
            let says = if now.is_some() {
                "changed meanwhile: esc shows it"
            } else {
                "moved or deleted meanwhile: esc goes back"
            };
            self.tui.note(Tone::Quiet.say(says));
        }
    }

    /// Shows a file as it is now to one who reads it and was told that it is another; `false` when it is not so.
    pub(super) async fn reread(&mut self) -> bool {
        let Some((path, shown)) = self.shown.clone() else { return false };
        if !self.tui.reads() || self.found(&path) == shown {
            return false;
        }
        // Read before it is ended, which forgets what was searched for.
        let reading = self.tui.reading();
        self.tui.hush();
        self.tui.settle();
        self.pending = None;
        self.stood.age();
        self.again().await;
        if self.shown.as_ref().is_none_or(|(now, _)| *now != path) {
            self.tui.back();
        } else {
            self.tui.resume(reading);
        }
        true
    }
}
