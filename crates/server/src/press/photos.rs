mod batch;
mod round;

use std::sync::{Mutex, MutexGuard, PoisonError};

use model::{Path, Want, Wants};
use show::{Line, Tone};
use tokio_util::sync::CancellationToken;

use super::Worker;

/// What a writer's site is live without until it is made: the smaller copies of their pictures, and the cards of their pages.
#[derive(Debug)]
pub struct Photos {
    /// Held by whoever has them shrunk.
    turn: tokio::sync::Mutex<()>,
    state: Mutex<State>,
    /// Cancelled when none are to be shrunk any more.
    pub(super) stop: CancellationToken,
}

#[derive(Debug, Default)]
struct State {
    /// Those the last build found, without those that were tried.
    wants: Wants,
    /// The last that was tried: they are tried in the order of their names, so that each has its turn once.
    after: Option<Path>,
    /// How often the writer sent something.
    sent: u64,
}

/// Those that are to be tried next.
#[derive(Debug)]
struct Left {
    wants: Vec<Want>,
    /// What the writer had sent when they were found.
    sent: u64,
}

impl Photos {
    pub(super) fn new(stop: CancellationToken) -> Self {
        Self { turn: tokio::sync::Mutex::default(), state: Mutex::default(), stop }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Waits until nobody has them shrunk, and keeps it so.
    pub(super) async fn turn(&self) -> tokio::sync::MutexGuard<'_, ()> {
        self.turn.lock().await
    }

    /// The same, when nobody has them shrunk now.
    pub(super) fn try_turn(&self) -> Option<tokio::sync::MutexGuard<'_, ()>> {
        self.turn.try_lock().ok()
    }

    /// The writer sent something: what came to nothing is worth another try.
    pub(super) fn anew(&self) {
        let mut state = self.state();
        state.after = None;
        state.sent += 1;
    }

    /// A build found that these wait, in a folder of so many `files`. One that a writer took over may say anything, so each
    /// round has to get further, and no more are told of than there are.
    pub(super) fn found(&self, Wants { mut first, pictures }: Wants, files: usize) {
        let mut state = self.state();
        first.retain(|want| state.after.as_ref().is_none_or(|after| want.file > *after));
        first.truncate(Worker::LATER);
        state.wants = Wants { first, pictures: pictures.min(files) };
    }

    /// Those that are to be tried next, if any are left.
    fn left(&self) -> Option<Left> {
        let state = self.state();
        let wants = state.wants.first.clone();
        (!wants.is_empty()).then_some(Left { wants, sent: state.sent })
    }

    /// All up to this one were tried, of what the writer had `sent` then.
    fn tried(&self, last: Option<Path>, sent: u64) {
        let mut state = self.state();
        if state.sent == sent {
            state.after = state.after.take().max(last);
        }
    }

    /// The last that was tried.
    fn after(&self) -> Option<Path> {
        self.state().after.clone()
    }

    /// Whether there is nothing left to try.
    pub(super) fn done(&self) -> bool {
        self.state().wants.first.is_empty()
    }

    /// Whether there is more to tell a writer: they hear nothing of cards.
    pub(super) fn telling(&self) -> bool {
        self.large() > 0 && !self.done()
    }

    /// How many pictures are as large as they were sent.
    pub(super) fn large(&self) -> usize {
        self.state().wants.pictures
    }

    /// What a writer is told while some wait.
    #[must_use]
    pub fn waiting(&self) -> Option<Line> {
        let many = self.large();
        let what = if many == 1 { "1 picture is".to_owned() } else { format!("{many} pictures are") };
        self.telling().then(|| Tone::Quiet.say(format!("{what} still being made smaller, no need to wait")).into())
    }
}

#[cfg(test)]
mod tests {
    use model::{Path, Want, Wants};

    use super::{Photos, Worker};

    fn wants(names: &[&str]) -> Wants {
        let first = names.iter().map(|name| Want {
            file: name.parse().unwrap(),
            cost: 1,
            card: None,
            smaller: true,
            mailed: false,
        });
        Wants { first: first.collect(), pictures: names.len() }
    }

    fn left(photos: &Photos) -> Vec<String> {
        photos.left().into_iter().flat_map(|left| left.wants).map(|want| want.file.to_string()).collect()
    }

    #[test]
    fn each_has_its_turn_once_until_the_writer_sends_something() {
        let photos = Photos::new(tokio_util::sync::CancellationToken::new());
        let file = |name: &str| Some(name.parse::<Path>().unwrap());
        photos.found(wants(&["a.png", "b.png"]), usize::MAX);
        let first = photos.left().unwrap();
        photos.tried(file("b.png"), first.sent);
        // One that a writer took over says the same again.
        photos.found(wants(&["a.png", "b.png"]), usize::MAX);
        assert!(photos.done() && photos.waiting().is_none() && photos.large() == 2);
        photos.found(wants(&["a.png", "c.png"]), usize::MAX);
        assert_eq!(left(&photos), ["c.png"]);
        photos.anew();
        photos.found(wants(&["a.png", "c.png"]), usize::MAX);
        assert_eq!(left(&photos), ["a.png", "c.png"]);
        // What was tried of the folder before says nothing of this one.
        photos.tried(file("c.png"), first.sent);
        assert_eq!(photos.after(), None);
    }

    #[test]
    fn no_more_are_taken_from_a_build_than_it_was_asked_for_or_told_of_than_there_are() {
        let photos = Photos::new(tokio_util::sync::CancellationToken::new());
        let names: Vec<String> = (0..Worker::LATER + 9).map(|n| format!("{n}.png")).collect();
        photos.found(wants(&names.iter().map(String::as_str).collect::<Vec<_>>()), usize::MAX);
        assert_eq!(left(&photos).len(), Worker::LATER);
        photos.found(wants(&["a.png", "b.png"]), 1);
        assert_eq!(photos.large(), 1);
    }
}
