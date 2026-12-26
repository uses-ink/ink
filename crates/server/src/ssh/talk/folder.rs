use std::sync::Arc;

use disk::Found;
use model::{Near, Path, Place, Size, Sole, Visible};
use russh::Error;
use show::{Columns, Screen, Tone};
use site::Class;
use tokio::io::AsyncWriteExt as _;
use tokio::task::block_in_place;

use super::Talk;
use super::say::End;
use crate::press::Desk;
use crate::ssh::ask::Verb;

/// Why a file or a folder has not another name.
#[derive(Debug, thiserror::Error)]
pub(super) enum Unmoved {
    #[error("a folder cannot go into itself")]
    Itself,
    #[error("{}", disk::Refusal::of(.0))]
    Disk(exn::Exn<disk::Error>),
}

impl From<exn::Exn<disk::Error>> for Unmoved {
    fn from(error: exn::Exn<disk::Error>) -> Self {
        Self::Disk(error)
    }
}

/// What a writer asks of their folder without a program of their own for it.
impl Talk {
    /// Lists what is at a place, a folder with a slash behind it, and with `long` how much each file holds. A file is
    /// itself all there is.
    pub(super) async fn list(&self, desk: &Desk, place: &Place, long: bool) -> Result<End, Error> {
        let found = block_in_place(|| match (place, desk.inbox.find(place)?) {
            (Place::At(path), found) if !found.folder => Ok(vec![(path.to_string(), found)]),
            _ => desk.inbox.list(place),
        });
        let row = |(name, found): (String, Found)| {
            let size = if long && !found.folder { Size(found.bytes).to_string() } else { String::new() };
            [Visible::line(&name) + if found.folder { "/" } else { "" }, size]
        };
        match found {
            Ok(list) if list.is_empty() => self.say.note("nothing is in it yet").await.map(|()| End::Done),
            Ok(list) => {
                let list = Columns::plain(list.into_iter().map(row));
                self.say.reply(&list.draw(&Screen::plain())).await.map(|()| End::Done)
            }
            Err(error) => match place {
                Place::At(path) => self.missed(desk, path, &error).await,
                Place::Root => self.refused(&error).await,
            },
        }
    }

    /// Sends a file as it is.
    pub(super) async fn read(&self, desk: &Desk, path: &Path) -> Result<End, Error> {
        let Ok(_seat) = desk.open.try_acquire() else { return self.say.no(Self::OPEN).await };
        let file = match block_in_place(|| desk.inbox.read(path)) {
            Ok(file) => file,
            Err(error) => return self.missed(desk, path, &error).await,
        };
        let mut out = self.say.stream();
        let sent = tokio::io::copy(&mut tokio::fs::File::from_std(file), &mut out).await;
        match sent.map(|_| ()).and(out.flush().await) {
            Ok(()) => Ok(End::Done),
            Err(error) => {
                tracing::debug!(handle = %desk.handle, %error, "a file was not sent whole");
                self.say.no("not all of it was sent").await
            }
        }
    }

    /// Deletes a file or a folder, and its pages with it.
    pub(super) async fn remove(&self, desk: &Arc<Desk>, path: &Path) -> Result<End, Error> {
        match block_in_place(|| desk.inbox.prune(path).and_then(|()| desk.inbox.settle())) {
            Ok(()) => self.publish(desk).await,
            Err(error) => self.missed(desk, path, &error).await,
        }
    }

    /// Gives a file or a folder another name, or puts it in a folder: one that is there, or one said to be one.
    pub(super) async fn rename(&self, desk: &Arc<Desk>, from: &Path, to: &Place, inside: bool) -> Result<End, Error> {
        match Self::moved(desk, from, to, inside) {
            Ok(to) => {
                let (end, sole) = self.say.published(&self.press, desk).await?;
                // Only a writing has readers who come by a link.
                if end == End::Done
                    && from.extension().is_some_and(|extension| Class::MARKDOWN.contains(&extension.as_str()))
                {
                    // An alias does nothing for a draft.
                    let old = if matches!(sole, Some(Sole::Draft(_))) {
                        "its secret address is new: send the new one to whoever had the old".to_owned()
                    } else {
                        format!(
                            "links to its old address break, unless `aliases` at the top of {} names it",
                            Visible::line(to.as_str())
                        )
                    };
                    self.say.note(Tone::Quiet.say(old)).await?;
                }
                Ok(end)
            }
            Err(Unmoved::Disk(error)) => self.missed(desk, from, &error).await,
            Err(why @ Unmoved::Itself) => self.say.no(why).await,
        }
    }

    /// Does so, and gives where it is now.
    pub(super) fn moved(desk: &Desk, from: &Path, to: &Place, inside: bool) -> Result<Path, Unmoved> {
        block_in_place(|| {
            let found = desk.inbox.find(to).ok();
            let to = match to {
                Place::At(path) if !inside && found.is_none_or(|found| !found.folder) => path.clone(),
                // A name that is there can be in any folder.
                folder => folder.inside(from.name()).unwrap_or_else(|_| from.clone()),
            };
            // Before any folder is made for it, which would be left in what stays.
            if from.holds(&to) && desk.inbox.find(&Place::At(from.clone())).is_ok_and(|found| found.folder) {
                return Err(Unmoved::Itself);
            }
            to.parent().map(|above| desk.inbox.folders(&above)).transpose()?;
            desk.inbox.rename(from, &to, false)?;
            desk.inbox.settle()?;
            Ok(to)
        })
    }

    pub(super) async fn refused(&self, error: &exn::Exn<disk::Error>) -> Result<End, Error> {
        self.say.no(disk::Refusal::of(error)).await
    }

    /// Says why not, and when `sought` is not there, which file it may be instead.
    async fn missed(&self, desk: &Desk, sought: &Path, error: &exn::Exn<disk::Error>) -> Result<End, Error> {
        if !matches!(**error, disk::Error::Missing { .. }) {
            return self.refused(error).await;
        }
        // They asked for something else: that this fails too is no news to them.
        let all = block_in_place(|| desk.inbox.all()).unwrap_or_default();
        let near = Near::of(sought.as_str(), all.keys().map(Path::as_str));
        let near = near.question().map(|question| format!(", {question}")).unwrap_or_default();
        let end = self.say.no(format!("{}{near}", disk::Refusal::of(error))).await?;
        self.say.note(self.say.typed(Verb::List, &[]).and(Tone::Quiet.say("  what is there"))).await?;
        Ok(end)
    }
}
