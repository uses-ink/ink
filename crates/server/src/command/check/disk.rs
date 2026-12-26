use ink_server::{Error, Layout, Seen, Writers};
use model::{Handle, Size};

use super::found::Found;
use crate::command::run::section::{Disk, Writer};
use crate::command::space::Space;

#[cfg(test)]
mod tests;

impl Found {
    /// The room on the disk the folder is on, against what writers may fill, and on what builds write to; `known` when its
    /// writers can be read.
    pub fn disk(
        layout: &Layout,
        known: Option<&Layout>,
        writer: &Writer,
        disk: &Disk,
    ) -> exn::Result<[Self; 2], Error> {
        let (space, own) = Space::of(layout, writer, disk)?;
        let seen = known.map(|layout| Writers::new(layout.clone()).seen()).transpose()?;
        let here = seen.map(|all| all.there).unwrap_or_default();
        let builds = match own {
            Some(own) if own.writers == 0 => Self::Filled(own),
            Some(own) => Self::Volume(own),
            None => Self::Beside { path: layout.builds() },
        };
        Ok([Self::of(space, Self::need(&here, space, writer.folder)), builds])
    }

    /// What those who are here may still come to fill: all they may yet send, and no less than one of them may fill all
    /// of their share with, so the word comes while there is that much left.
    fn need(here: &[(Handle, Seen)], space: Space, folder: Size) -> u64 {
        let (mut sends, mut share) = (0_u64, 0);
        for (_, seen) in here.iter().filter(|(_, seen)| seen.writer.gone.is_none()) {
            let held = seen.held.map_or(0, |held| held.bytes);
            let room = seen.writer.room.map_or(folder.0, |room| room.0);
            sends = sends.saturating_add(room.saturating_sub(held));
            share = share.max(space.each.saturating_sub(held));
        }
        sends.max(share)
    }

    fn of(space: Space, need: u64) -> Self {
        match space {
            Space { free, spare, .. } if free < spare => Self::Short(space),
            Space { free, spare, .. } if free - spare < need => Self::Promised { space, need },
            Space { writers: 0, .. } => Self::Tight(space),
            _ => Self::Room(space),
        }
    }
}
