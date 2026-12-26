//! What a command says it did, and writes in the host's log.

use std::fmt::Arguments;

use exn::ResultExt;
use ink_server::{Deed, Error, Layout};
use model::Why;

use super::Command;

impl Command {
    /// Says what was done, and writes it in the host's log, that too when nobody heard it.
    pub(super) fn done(layout: &Layout, deeds: &[Deed<'_>], said: Arguments<'_>) -> exn::Result<(), Error> {
        let heard = Self::say(said);
        Self::after(layout, deeds)?;
        heard
    }

    /// Writes what is done in the host's log. When it cannot, the error says that the deed stands.
    pub(super) fn after(layout: &Layout, deeds: &[Deed<'_>]) -> exn::Result<(), Error> {
        Self::add(layout, deeds).or_raise(|| Error::Unnoted(layout.host_log()))
    }

    /// Writes a line for each deed in the host's log, with the time.
    pub(super) fn note(layout: &Layout, deeds: &[Deed<'_>]) -> exn::Result<(), Error> {
        Self::add(layout, deeds).or_raise(|| Error::Keep { path: layout.host_log() })
    }

    fn add(layout: &Layout, deeds: &[Deed<'_>]) -> std::io::Result<()> {
        #[expect(clippy::disallowed_methods, reason = "this is the host that passes it in")]
        let now = jiff::Timestamp::now();
        layout.note(deeds, now)
    }

    /// Notes that something stopped halfway. What stopped it is the error to hear of, so a log that fails too is only
    /// warned of.
    pub(super) fn stopped(layout: &Layout, deed: Deed<'_>) {
        if let Err(error) = Self::note(layout, &[deed]) {
            tracing::warn!(error = %Why::of(&error), "that it stopped halfway is not in the host's log");
        }
    }
}
