//! The number of the folder's layout, and the upgrades that bring an older folder forward.

#[cfg(test)]
mod tests;

use std::fmt;
use std::num::NonZeroU32;
use std::sync::Arc;

use exn::ResultExt;
use serde::{Deserialize, Serialize};

use super::Layout;
use crate::error::Error;
use crate::kept::Kept;

/// One change of layout, from a number to the next.
struct Upgrade {
    /// What it changes, as a host reads it before and after.
    what: &'static str,
    /// Does it. It may find itself done in part or in all, by one that was stopped, or a folder with nothing in it, and
    /// has all it did safe on the disk when it returns.
    run: fn(&Layout) -> exn::Result<(), Error>,
}

/// Every upgrade there is, in order: the first goes from layout 1 to layout 2.
pub(super) struct Upgrades(&'static [Upgrade]);

/// This ink-server's own. A new one here is a new layout number, due whenever a server from before
/// could not read what is written now.
pub(super) const UPGRADES: Upgrades = Upgrades(&[]);

/// What the file at the root holds: `{"layout":1}`, with `to` beside it while an upgrade runs. Every ink-server there will
/// be must read this one, so a field it does not know is nothing to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Number {
    pub(super) layout: NonZeroU32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) to: Option<NonZeroU32>,
}

/// What a start of this ink-server does to the layout of a folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outlook {
    /// Nothing: it is this one's.
    Same {
        /// Its number.
        layout: u32,
    },
    /// It is brought forward.
    Forward {
        /// The number it has.
        from: u32,
        /// The number it gets.
        to: u32,
        /// What each upgrade changes, in order.
        changes: Vec<&'static str>,
    },
    /// One from before the first release laid it out, under the same number, and this one does not start on it.
    Early,
    /// A newer ink-server laid it out, and this one does not start on it.
    Newer {
        /// Its number, or the one it was on its way to.
        layout: u32,
        /// The highest this one knows.
        known: u32,
    },
}

impl fmt::Display for Outlook {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Same { layout } => write!(f, "layout {layout}, as this ink-server writes it"),
            Self::Forward { from, to, changes } => {
                write!(f, "layout {from}: the next start brings it to {to}")?;
                changes.iter().try_for_each(|change| write!(f, "; {change}"))
            }
            Self::Early => f.write_str("from before the first release: this ink-server does not start on it"),
            Self::Newer { layout, known } => {
                write!(f, "layout {layout}, of a newer ink-server: this one knows up to {known} and does not start")
            }
        }
    }
}

impl Layout {
    /// What a start would do to the folder, found out without changing anything.
    ///
    /// # Errors
    /// When the number cannot be read.
    pub fn outlook(&self) -> exn::Result<Outlook, Error> {
        UPGRADES.outlook(self)
    }

    /// Fails where a server of this ink-server does not start on the folder.
    pub(super) fn startable(&self) -> exn::Result<(), Error> {
        UPGRADES.startable(self).map(drop)
    }

    /// Brings the folder to this ink-server's layout. Only one that has the [claim](Self::claim) may.
    pub(super) fn upgrade(&self) -> exn::Result<(), Error> {
        UPGRADES.bring(self)
    }

    /// It for a command, which does not run on the folder and so must not change its layout: that is this ink-server's,
    /// and stays so for as long as what is given here is kept. A new folder gets its number.
    ///
    /// # Errors
    /// When it has another, or the number cannot be read or written.
    pub fn settled(&self) -> exn::Result<Self, Error> {
        // Looked at before anything is made here: nothing is written in a folder of another layout.
        UPGRADES.settled(self)?;
        let still = Arc::new(self.writing()?);
        // And again, for a server may have brought it forward meanwhile.
        UPGRADES.settled(self)?;
        Ok(Self { _still: Some(still), ..self.clone() })
    }

    fn number(&self) -> Kept<Number> {
        Kept::at(self.root.join("layout"))
    }

    /// Whether no ink-server ran here and nobody was let in: those from before there were numbers left one of these.
    fn fresh(&self) -> exn::Result<bool, Error> {
        // All that a backup holds: `scratch` alone is made again.
        let kept = [self.secret(), self.keys(), self.labels(), self.invites(), self.names(), self.blocked()];
        for path in [self.host_key(), self.writers()].into_iter().chain(kept) {
            if path.try_exists().or_raise(|| Error::Keep { path: self.root.clone() })? {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

impl Layout {
    /// What lay beside `layout` before the first release and never since.
    const EARLY: [&str; 5] = ["folders", "sites", "secrets", "reads", "made"];

    /// Whether the folder is from before the first release: that shape had the same number, and nobody else's upgrade.
    fn early(&self) -> exn::Result<bool, Error> {
        for name in Self::EARLY {
            if self.root.join(name).try_exists().or_raise(|| Error::Keep { path: self.root.clone() })? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

impl Upgrades {
    /// The highest number these lead to.
    pub(super) fn known(&self) -> NonZeroU32 {
        NonZeroU32::MIN.saturating_add(u32::try_from(self.0.len()).unwrap_or(u32::MAX))
    }

    /// The number of the folder: the one written there, else this one's for a new folder and the first for an old one.
    fn number(&self, layout: &Layout) -> exn::Result<Number, Error> {
        if let Some(number) = layout.number().read()? {
            return Ok(number);
        }
        let first = if layout.fresh()? { self.known() } else { NonZeroU32::MIN };
        Ok(Number { layout: first, to: None })
    }

    fn outlook(&self, layout: &Layout) -> exn::Result<Outlook, Error> {
        if layout.early()? {
            return Ok(Outlook::Early);
        }
        let (Number { layout: from, to }, known) = (self.number(layout)?, self.known());
        let highest = to.map_or(from, |to| to.max(from));
        Ok(if highest > known {
            Outlook::Newer { layout: highest.get(), known: known.get() }
        } else if from < known {
            let changes = self.after(from).map(|(_, upgrade)| upgrade.what).collect();
            Outlook::Forward { from: from.get(), to: known.get(), changes }
        } else {
            Outlook::Same { layout: from.get() }
        })
    }

    /// The upgrades a folder of this number has not had, each with the number it starts from.
    fn after(&self, from: NonZeroU32) -> impl Iterator<Item = (NonZeroU32, &Upgrade)> {
        let numbers = std::iter::successors(Some(NonZeroU32::MIN), |number| number.checked_add(1));
        numbers.zip(self.0).filter(move |(number, _)| *number >= from)
    }

    fn startable(&self, layout: &Layout) -> exn::Result<Outlook, Error> {
        let path = || layout.root.clone();
        match self.outlook(layout)? {
            Outlook::Early => exn::bail!(Error::Early { path: path() }),
            Outlook::Newer { layout, known } => exn::bail!(Error::Newer { path: path(), layout, known }),
            outlook => Ok(outlook),
        }
    }

    fn bring(&self, layout: &Layout) -> exn::Result<(), Error> {
        let path = || layout.root.clone();
        // Commands of the older ink-server write in the old layout until they are done.
        let _alone = match self.startable(layout)? {
            Outlook::Forward { .. } => Some(layout.upgrading()?),
            _ => None,
        };
        let from = self.number(layout)?.layout;
        let kept = layout.number();
        for (number, upgrade) in self.after(from) {
            let next = number.saturating_add(1);
            // Before it changes anything: one that knows no `next` must not take a folder that is between the two.
            kept.replace(&Number { layout: number, to: Some(next) })?;
            tracing::info!(from = number, to = next, "the folder is brought forward: {}", upgrade.what);
            (upgrade.run)(layout).or_raise(|| Error::Upgrade { path: path(), layout: next.get() })?;
            kept.replace(&Number { layout: next, to: None })?;
        }
        // Written only where there is none: a start on a full disk writes nothing it can do without.
        if !kept.exists()? {
            kept.create(&Number { layout: self.known(), to: None })?;
        }
        Ok(())
    }

    fn settled(&self, layout: &Layout) -> exn::Result<(), Error> {
        let path = || layout.root.clone();
        match self.outlook(layout)? {
            Outlook::Same { .. } => {}
            Outlook::Early => exn::bail!(Error::Early { path: path() }),
            Outlook::Forward { from, to, .. } => exn::bail!(Error::Older { path: path(), layout: from, known: to }),
            Outlook::Newer { layout, known } => exn::bail!(Error::Newer { path: path(), layout, known }),
        }
        // Writing one that is there is not even tried: the folder may be one that cannot be written.
        if layout.fresh()? && !layout.number().exists()? {
            layout.number().create(&Number { layout: self.known(), to: None })?;
        }
        Ok(())
    }
}
