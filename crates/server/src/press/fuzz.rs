//! The way into what a build says, for the targets in `fuzz/`: nothing else can reach it.

use std::time::Duration;

use jiff::Timestamp;
use model::Handle;

use super::hand::Done;
use super::{Press, Told};
use crate::error::Error;

/// What a writer is told when their build answers `line`, which one that was taken over makes up; `None` when that
/// is no answer of a build.
///
/// # Errors
/// When the writer's desk cannot be set up.
pub fn answer(press: &Press, handle: &Handle, line: &[u8], again: bool) -> exn::Result<Option<Told>, Error> {
    let Ok(answer) = serde_json::from_slice(line) else { return Ok(None) };
    let desk = press.desk(handle)?;
    let Ok(mut done) = Done::of(answer, Timestamp::UNIX_EPOCH) else { return Ok(None) };
    desk.photos.found(std::mem::take(&mut done.wants), desk.inbox.held().files);
    Ok(press.told(&desk, done, again, false, (Duration::ZERO, Duration::ZERO)))
}
