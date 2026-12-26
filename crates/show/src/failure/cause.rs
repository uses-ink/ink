use std::error::Error;
use std::io::ErrorKind;

use exn::Frame;
use model::Coded;

use super::Known;

/// A failure, read from the inside out.
pub struct Cause<'a> {
    /// The innermost error of ink's own: what went wrong.
    pub head: &'a dyn Coded,
    /// Its frame, which has several children when several things failed alike.
    pub at: &'a Frame,
    /// What it kept from happening, nearest first.
    pub outer: Vec<String>,
    /// What the system or a library said underneath, nearest first.
    pub why: Vec<String>,
}

impl<'a> Cause<'a> {
    /// Follows `frame`, whose error is `error`, inwards as far as there is one cause.
    pub fn of<K: Known>(frame: &'a Frame, error: &'a dyn Coded) -> Self {
        let mut cause = Self { head: error, at: frame, outer: Vec::new(), why: Vec::new() };
        let mut frame = frame;
        while let [child] = frame.children() {
            if let Some(coded) = K::coded(child.error()) {
                let outer = cause.head.to_string();
                cause.outer.insert(0, outer);
                (cause.head, cause.at) = (coded, child);
                cause.why.clear();
            } else {
                cause.why.push(words(child.error()));
            }
            frame = child;
        }
        // An error passed up as it was found, by a crate that wraps it, says the same thing twice.
        let head = cause.head.to_string();
        cause.outer.retain(|outer| *outer != head);
        cause.why.dedup();
        cause
    }
}

/// Whether the system said, of this or of what it came from, that there is no more room.
pub fn full(frame: &Frame) -> bool {
    let kind = frame.error().downcast_ref::<std::io::Error>().map(std::io::Error::kind);
    matches!(kind, Some(ErrorKind::StorageFull | ErrorKind::QuotaExceeded)) || frame.children().iter().any(full)
}

/// What an error of another crate says, in ink's words when it is one the system gives.
pub fn words(error: &(dyn Error + 'static)) -> String {
    let said = match error.downcast_ref::<std::io::Error>().map(std::io::Error::kind) {
        Some(ErrorKind::NotFound) => "there is no such file or folder",
        Some(ErrorKind::PermissionDenied) => "you may not do that here",
        Some(ErrorKind::StorageFull | ErrorKind::QuotaExceeded) => "the disk is full",
        Some(ErrorKind::ReadOnlyFilesystem) => "the disk is read-only",
        Some(ErrorKind::AddrInUse) => "something else listens there",
        Some(ErrorKind::BrokenPipe) => "what reads it closed early",
        Some(ErrorKind::NotADirectory) => "a folder on the way there is a file",
        Some(ErrorKind::IsADirectory) => "it is a folder",
        Some(ErrorKind::DirectoryNotEmpty) => "the folder is not empty",
        _ => return error.to_string(),
    };
    said.to_owned()
}
