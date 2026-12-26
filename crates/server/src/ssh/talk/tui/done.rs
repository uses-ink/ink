use std::collections::BTreeMap;

use disk::{Found, Refusal};
use model::{Path, Place, Tells, Visible, Why};
use show::Line;
use tokio::task::block_in_place;

use super::super::Talk;
use super::super::say::Say;
use super::act::Pending;
use super::view::Items;
use super::{Tab, Visit};
use crate::door::Shut;
use crate::keys::{Name, Which};

/// What is done once a question is answered.
impl Visit<'_> {
    /// Does what they gave an answer for. None is no answer. One that will not do can be mended where it was typed.
    pub async fn gave(&mut self, text: &str) {
        let pending = self.pending.take().filter(|_| !text.is_empty());
        let said = match pending {
            // The name it has already: nothing is asked for.
            Some(Pending::Move(from, _)) if text == from.as_str() => return self.again().await,
            Some(Pending::Move(from, found)) if !self.same(&from, found) => Self::meanwhile(),
            Some(Pending::Move(from, found)) => {
                let moved = Place::typed(text)
                    .map_err(Say::cross)
                    .and_then(|to| Talk::moved(self.desk, &from, &to, text.ends_with('/')).map_err(Say::cross));
                match moved {
                    Ok(to) => {
                        let done = Self::about(
                            &format!("{} is ", Visible::line(from.as_str())),
                            &Visible::line(to.as_str()),
                            " now",
                        );
                        let said = self.changed(done).await;
                        self.finish(said).await;
                        return self.mark(&to);
                    }
                    Err(why) => return self.mend(why, text, Pending::Move(from, found)),
                }
            }
            Some(Pending::Add) => match self.add(text) {
                Err(why) if why.again() => return self.mend(Say::cross(why), text, Pending::Add),
                Ok(name) => {
                    self.open(Tab::Keys).await;
                    if let Items::Computers(all) = &self.items
                        && let Some(row) = all.iter().position(|one| one.label.name == name)
                    {
                        self.pick(row);
                    }
                    return self.tui.say(Say::done(Self::about("", name.as_str(), " is in")));
                }
                Err(why) => self.told(Err(why)),
            },
            Some(Pending::Call(which)) => match self.call(&which, text) {
                Err(why) if why.again() => return self.mend(Say::cross(why), text, Pending::Call(which)),
                done => self.told(done),
            },
            _ => return self.again().await,
        };
        self.finish(said).await;
    }

    /// Asks once more, with what is wrong in place of the question and what they typed still there.
    fn mend(&mut self, why: Line, text: &str, pending: Pending) {
        self.tui.ask(why, text);
        self.pending = Some(pending);
    }

    /// Does what they are sure of.
    pub async fn sure(&mut self) {
        let said = match self.pending.take() {
            Some(Pending::Delete(path, found, under)) if found.folder => return self.empty(path, under).await,
            Some(Pending::Delete(path, found, _)) if !self.same(&path, found) => Self::meanwhile(),
            Some(Pending::Delete(path, ..)) => {
                match block_in_place(|| self.desk.inbox.prune(&path).and_then(|()| self.desk.inbox.settle())) {
                    Ok(()) => self.gone(&path).await,
                    Err(error) => Say::cross(Refusal::of(&error)),
                }
            }
            Some(Pending::Undo(steps)) => match block_in_place(|| self.desk.inbox.revert(&steps)) {
                Ok(true) => {
                    let what = if steps.len() == 1 {
                        "the last change is".to_owned()
                    } else {
                        format!("the last {} changes are", steps.len())
                    };
                    self.changed(format!("{what} taken back").into()).await
                }
                Ok(false) => Self::meanwhile(),
                Err(error) => Say::cross(Refusal::of(&error)),
            },
            Some(Pending::Shut(which)) => {
                let parted = block_in_place(|| self.talk.door.part(self.account, &which));
                self.told(parted.map(|name| Self::about("", name.as_str(), " is out")))
            }
            _ => return,
        };
        self.finish(said).await;
    }

    /// Whether what is there is what was shown.
    fn same(&self, path: &Path, shown: Found) -> bool {
        block_in_place(|| self.desk.inbox.find(&Place::At(path.clone()))).is_ok_and(|found| found == shown)
    }

    /// Deletes a folder that holds what it did when one was asked; else one is asked anew.
    async fn empty(&mut self, path: Path, under: Option<BTreeMap<Path, Found>>) {
        let inbox = &self.desk.inbox;
        let done = under.map(|under| {
            block_in_place(|| inbox.prune_as(&path, &under).and_then(|gone| inbox.settle().map(|()| gone)))
        });
        let said = match done {
            Some(Ok(true)) => self.gone(&path).await,
            Some(Err(error)) => Say::cross(Refusal::of(&error)),
            Some(Ok(false)) | None => {
                self.again().await;
                match self.found(&path) {
                    Some(found) => return self.doubt("it changed meanwhile. delete ", path, found),
                    None => Self::meanwhile(),
                }
            }
        };
        self.finish(said).await;
    }

    async fn gone(&mut self, path: &Path) -> Line {
        let done = Self::about("", &Visible::line(path.as_str()), " is deleted: undo it on history");
        self.changed(done).await
    }

    fn meanwhile() -> Line {
        Say::cross("it changed in the meantime, so nothing was done: this is how it is now")
    }

    async fn finish(&mut self, said: Line) {
        self.again().await;
        self.tui.say(said);
    }

    /// Lets in the computer that shows this code. They may have copied all of the command it is in.
    fn add(&self, text: &str) -> Result<Name, Shut> {
        let code = text.split_whitespace().last().unwrap_or_default().parse().map_err(Shut::Code)?;
        block_in_place(|| self.talk.door.pair(self.account, &code, None))
    }

    fn call(&self, which: &Which, text: &str) -> Result<Line, Shut> {
        let new: Name = text.parse()?;
        let name = block_in_place(|| self.talk.door.call(self.account, Some(which), new.clone()))?;
        Ok(Self::about(&format!("{name} is "), new.as_str(), " now"))
    }

    /// What came of a change to the keys.
    fn told(&self, done: Result<Line, Shut>) -> Line {
        match done {
            Ok(line) => Say::done(line),
            Err(why) => {
                if let Shut::Broken(error) = &why {
                    let handle = &self.account.handle;
                    tracing::error!(%handle, error = %Why::of(error), "a writer's keys could not be changed");
                }
                Say::cross(why)
            }
        }
    }

    /// Builds the site once the folder has changed as `done` says, and says that and what came of it.
    async fn changed(&mut self, done: Line) -> Line {
        let tell = self.talk.say.telling(Tells::News);
        let told = self.talk.press.publish(self.desk, tell).first().await;
        self.changed = true;
        self.stood.age();
        let done = Say::done(done);
        if told.off() {
            return done.and(", and is not on your site");
        }
        let end = told.end.into_iter().find(|line| line.width() > 0);
        end.map_or(done.clone(), |end| done.and("  ").then(end))
    }
}
