use std::collections::{BTreeMap, BTreeSet};

use super::work::{Act, Answer};
use crate::writers::Gone;

/// All there is to know of a writer's folder: what each file says, now and before each of the last changes.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct State {
    pub gone: Option<Gone>,
    pub files: BTreeMap<String, String>,
    /// The latest first.
    pub before: Vec<BTreeMap<String, String>>,
    /// Whether something changed since a build began to read it.
    pub raised: bool,
    /// Whether the site does not have all of it.
    pub due: bool,
}

impl State {
    /// What the folder may be after this, when it was answered so; nothing when it is not answered so here. What nobody
    /// answered may be done all the same. `leaving` says that they were about to go while it was done.
    pub fn after(&self, act: &Act, answer: Option<Answer>, leaving: bool) -> Vec<Self> {
        match answer {
            Some(Answer::Failed) => {
                // A build of a folder that was deleted meanwhile fails, though they may be here again: it is due still.
                return if leaving || self.gone.is_some() || *act == Act::Built {
                    vec![self.clone()]
                } else {
                    Vec::new()
                };
            }
            Some(Answer::Busy | Answer::Keyless) => return vec![self.clone()],
            Some(Answer::Here) => return if self.gone.is_none() { vec![self.clone()] } else { Vec::new() },
            _ => {}
        }
        let (says, next) = self.does(act);
        // One whose folder went meanwhile finds nothing in it.
        let missed = answer == Some(Answer::Missing) && (leaving || self.gone.is_some());
        if missed || (answer.is_some_and(|answer| answer != says)) {
            return if missed { vec![self.clone()] } else { Vec::new() };
        }
        next
    }

    fn does(&self, act: &Act) -> (Answer, Vec<Self>) {
        let mut next = self.clone();
        match act {
            Act::Send { path, text } => {
                next.change();
                next.files.insert(path.clone(), text.clone());
            }
            Act::Remove { path } => {
                if !self.files.contains_key(path) {
                    return (Answer::Missing, vec![next]);
                }
                next.change();
                next.files.remove(path);
            }
            Act::Move { from, to } => {
                let Some(text) = self.files.get(from) else { return (Answer::Missing, vec![next]) };
                next.change();
                next.files.remove(from);
                next.files.insert(to.clone(), text.clone());
            }
            Act::Undo { steps } => {
                let Some(back) = self.before.get(steps - 1) else { return (Answer::Nothing, vec![next]) };
                if *back == self.files {
                    return (Answer::Same, vec![next]);
                }
                if *steps == 1 {
                    next.before.remove(0);
                } else {
                    next.tidy();
                }
                next.before.insert(0, self.files.clone());
                next.files.clone_from(back);
                next.tidy();
                (next.raised, next.due) = (true, true);
            }
            Act::Begin => next.raised = false,
            Act::Built => next.due &= next.raised,
            Act::Leave => next.leave(),
            Act::Close => {
                next.gone.get_or_insert(Gone::Closed);
                next.due = false;
            }
            Act::Delete => {
                if self.gone.is_none() {
                    return (Answer::Here, vec![next]);
                }
                next.leave();
            }
            // Of one who is here nothing is asked.
            Act::Reopen if self.gone.is_none() => {}
            Act::Reopen => {
                next.due = !next.files.is_empty();
                next.gone = None;
                // Whoever asked for their desk meanwhile had it taken away, and the next is a new one.
                let mut anew = next.clone();
                anew.again();
                return (Answer::Done, vec![next, anew]);
            }
        }
        (Answer::Done, vec![next])
    }

    /// What a new desk makes of the folder.
    pub fn again(&mut self) {
        self.raised = false;
        self.tidy();
    }

    fn change(&mut self) {
        if !self.raised {
            self.before.insert(0, self.files.clone());
        }
        (self.raised, self.due) = (true, true);
    }

    fn tidy(&mut self) {
        let Self { files, before, .. } = self;
        before.retain(|state| state != files);
    }

    fn leave(&mut self) {
        *self = Self { gone: Some(Gone::Left), files: BTreeMap::new(), before: Vec::new(), raised: false, due: false };
    }

    /// All that any file says or said.
    pub fn texts(&self) -> BTreeSet<&str> {
        [&self.files].into_iter().chain(&self.before).flat_map(BTreeMap::values).map(String::as_str).collect()
    }

    /// Whether this is what is `found`, but that a build may be due once more than it needs to be.
    pub fn is(&self, found: &Self) -> bool {
        let mut own = self.clone();
        own.again();
        (own.gone, &own.files) == (found.gone, &found.files)
            && own.before == found.before
            && (found.due || !own.due || own.gone.is_some())
    }
}
