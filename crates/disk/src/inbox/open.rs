use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::{Arc, Mutex, RwLock};

use camino::Utf8Path;
use cap_std::ambient_authority;
use cap_std::fs::Dir;
use exn::ResultExt;

use super::due::Due;
use super::may::May;
use super::names::Names;
use super::past::Past;
use super::untold::Untold;
use super::{Held, Inbox, Places, Room, Tree};
use crate::error::Error;
use crate::whole;

impl Inbox {
    /// The one at these places, which are made when missing. What an earlier `Inbox` left unfinished is deleted.
    ///
    /// # Errors
    /// When one cannot be made or read, or the files and the drafts are one inside the other: the drafts are deleted
    /// whole.
    pub fn open(places: Places, room: Room) -> exn::Result<Self, Error> {
        let Places { files, aside, drafts, before, due, .. } = &places;
        let write = |path: &Utf8Path| Error::Write { path: path.to_owned() };
        let made = |path: &Utf8Path| {
            if !path.exists() {
                // Its own name has to outlast a power cut too, or all that was sent goes with it.
                let there = std::fs::create_dir_all(path).and_then(|()| whole::settle(path));
                there.or_raise(|| write(path))?;
            }
            path.canonicalize_utf8().or_raise(|| Error::Read { path: path.to_owned() })
        };
        let past = Past::at(before, aside);
        // First: the files may be there still, on their way back.
        if let Some(above) = files.parent() {
            std::fs::create_dir_all(above).or_raise(|| write(above))?;
        }
        let _hold = places.hold().map_err(|unheld| places.unheld(unheld, files.clone()))?;
        past.mend(files).or_raise(|| write(before))?;
        let real = (made(files)?, made(drafts)?);
        for name in past.tidy(files).or_raise(|| write(before))?.odd() {
            tracing::warn!(folder = %files, %name, "no writer can have given this name, or ask for it: it is left as it is");
        }
        if real.0.starts_with(&real.1) || real.1.starts_with(&real.0) {
            exn::bail!(Error::Nested { path: files.to_owned(), other: drafts.to_owned() });
        }
        std::fs::remove_dir_all(drafts).or_raise(|| write(drafts))?;
        let open = |path: &Utf8Path| {
            std::fs::create_dir_all(path).or_raise(|| write(path))?;
            Dir::open_ambient_dir(path, ambient_authority()).or_raise(|| Error::Read { path: path.to_owned() })
        };
        let (files, drafts) = (open(files)?, open(drafts)?);
        let (held, largest) = Held::sized(&files, &places.files)?;
        let (held, largest, room) = (Mutex::new(held), AtomicU64::new(largest), Mutex::new(room));
        let due = Due::at(due);
        let [shut, lost] = [(); 2].map(|()| AtomicBool::new(false));
        let tree = Tree {
            places,
            past,
            files: RwLock::new(files),
            drafts,
            room,
            held,
            sent: Mutex::default(),
            leaving: AtomicU64::new(0),
            largest,
            due,
            names: Names::default(),
            next: AtomicU64::new(0),
            shut,
            lost,
            claimed: Mutex::default(),
        };
        Ok(Self { tree: Arc::new(tree), may: May::default(), untold: Untold::default() })
    }
}
