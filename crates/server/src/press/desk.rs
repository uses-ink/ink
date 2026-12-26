use std::sync::{Arc, Mutex, PoisonError};

use disk::{Inbox, Room};
use exn::{OptionExt, ResultExt};
use model::{Handle, Secret, Why};
use tokio::sync::{Semaphore, watch};

use super::Press;
use super::lane::Lane;
use super::need::Need;
use super::photos::Photos;
use crate::error::Error;
use crate::kept::Kept;
use crate::keys::Account;

/// What there is for one writer, whichever desk they are at.
#[derive(Debug, Default)]
pub(super) struct Setup {
    /// Their desk once it is set up; locked while it is, which holds up that writer and no other.
    pub(super) desk: Mutex<Option<Arc<Desk>>>,
    /// Held by the build there is, also by one for a desk that another took the place of.
    pub(super) turn: Arc<tokio::sync::Mutex<()>>,
}

/// One writer at work: their folder, shared by all their sessions.
#[derive(Debug, Clone)]
pub struct Desk {
    /// Whose it is.
    pub handle: Handle,
    /// Their folder.
    pub inbox: Arc<Inbox>,
    /// What the addresses of their drafts are made from.
    pub(super) secret: Secret,
    /// How many more of its files may be open.
    pub open: Arc<Semaphore>,
    pub(super) turn: Arc<tokio::sync::Mutex<()>>,
    /// Entered by whoever has their repository open.
    pub repo: Arc<Lane>,
    /// Entered by whoever takes in files by a list, which is in memory while it does: one at a time of each writer.
    pub list: Arc<Lane>,
    pub(super) need: Arc<Need>,
    /// Its pictures that wait to be shrunk.
    pub photos: Arc<Photos>,
    /// How many times something that was sent has been built, or refused.
    pub news: Arc<watch::Sender<u64>>,
}

impl Desk {
    /// Takes nothing more, for good.
    pub(super) fn shut(&self) {
        self.inbox.shut();
        self.photos.stop.cancel();
    }

    /// Whether it is the same one, whoever of the writer's computers is at either.
    pub(super) fn same(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.need, &other.need)
    }
}

impl Press {
    /// The writer's desk for one of their computers, which changes nothing any more once its key is not theirs.
    ///
    /// # Errors
    /// When that is so already, and as [`desk`](Self::desk).
    pub fn sit(&self, account: &Account) -> exn::Result<Arc<Desk>, Error> {
        self.writers.stands(account)?;
        let desk = self.desk(&account.handle)?;
        let (writers, account) = (self.writers.clone(), account.clone());
        let may = move || match writers.stands(&account) {
            Ok(()) => true,
            Err(why) => {
                if !matches!(*why, Error::Stranger | Error::Closed { .. }) {
                    tracing::error!(handle = %account.handle, error = %Why::of(&why), "whether a key is good still is not known");
                }
                false
            }
        };
        Ok(Arc::new(Desk { inbox: Arc::new(desk.inbox.only(may)), ..Desk::clone(&desk) }))
    }

    /// The writer's desk, set up on their first visit.
    ///
    /// # Errors
    /// When they are gone, or their folder cannot be made or read.
    pub fn desk(&self, handle: &Handle) -> exn::Result<Arc<Desk>, Error> {
        let setup = self.setup(handle);
        let mut place = setup.desk.lock().unwrap_or_else(PoisonError::into_inner);
        // Asked only now: one who leaves is marked before their desk goes, so a new one cannot bring their folder back.
        if let Err(gone) = self.here(handle) {
            // When it is not known, the desk stays: another beside it would have its own count of the same folder.
            if matches!(*gone, Error::Closed { .. })
                && let Some(desk) = place.take()
            {
                desk.shut();
            }
            return Err(gone);
        }
        self.layout.direct(handle)?;
        let folder = self.layout.folder(handle);
        let room = self.room_of(handle)?;
        // The host may have deleted them from outside this server, and let them have the name again.
        if let Some(desk) = place.as_ref().filter(|desk| desk.inbox.stands(&folder)) {
            desk.inbox.allow(room);
            return Ok(Arc::clone(desk));
        }
        // A session that is still open must not go on in a folder that is no one's.
        if let Some(desk) = place.take() {
            desk.shut();
        }
        let inbox = Inbox::open(self.layout.places(handle), room);
        let inbox = Arc::new(inbox.or_raise(|| Error::Keep { path: folder })?);
        // The host may have deleted them while it was opened, from outside this server, and it made their folder anew.
        if let Err(gone) = self.here(handle) {
            self.writers.finish(handle)?;
            return Err(gone);
        }
        let open = Arc::new(Semaphore::new(self.share.open));
        let desk = Arc::new(Desk {
            handle: handle.clone(),
            inbox,
            secret: self.secret(handle)?,
            open,
            turn: Arc::clone(&setup.turn),
            repo: Arc::default(),
            list: Arc::default(),
            need: Arc::default(),
            photos: Arc::new(Photos::new(self.stop.child_token())),
            news: Arc::new(watch::Sender::new(0)),
        });
        *place = Some(Arc::clone(&desk));
        Ok(desk)
    }

    /// The room of their folder: everyone's, unless the host gave them another.
    fn room_of(&self, handle: &Handle) -> exn::Result<Room, Error> {
        let writer = self.writers.find(handle)?;
        let total_bytes = writer.and_then(|writer| writer.room).map_or(self.room.total_bytes, |size| size.0);
        Ok(Room { total_bytes, ..self.room })
    }

    /// Their secret, from the server's, which is made when there is none.
    fn secret(&self, handle: &Handle) -> exn::Result<Secret, Error> {
        let path = self.layout.secret();
        let kept = Kept::at(path.clone());
        let server = if let Some(server) = kept.read()? {
            server
        } else {
            kept.create(&Secret::new(rand::random()))?;
            // Another desk may have been set up meanwhile, and then its one counts.
            kept.read()?.ok_or_raise(|| Error::Keep { path })?
        };
        Ok(server.of(handle))
    }

    pub(super) fn setup(&self, handle: &Handle) -> Arc<Setup> {
        let mut setups = self.setups.lock().unwrap_or_else(PoisonError::into_inner);
        Arc::clone(setups.entry(handle.clone()).or_default())
    }
}
