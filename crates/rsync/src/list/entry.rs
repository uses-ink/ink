use std::time::SystemTime;

/// One thing a client has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Its path from where the files are sent, `.` for that itself.
    pub name: Vec<u8>,
    pub kind: Kind,
    pub bytes: u64,
    pub changed: SystemTime,
    /// The sum of a whole file, when files are told apart by that.
    pub sum: Vec<u8>,
    /// Whether all there is in a folder is in the list, so that what is not can be deleted.
    pub whole: bool,
    /// Whether it is in the list a second time, and that one counts.
    pub twice: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    File,
    Folder,
    Link,
    /// A device, a pipe or a socket.
    Other,
}

impl Default for Entry {
    fn default() -> Self {
        let (changed, kind) = (SystemTime::UNIX_EPOCH, Kind::File);
        Self { name: Vec::new(), kind, bytes: 0, changed, sum: Vec::new(), whole: false, twice: false }
    }
}

impl Entry {
    /// Whether it is the folder all the others are in.
    pub fn is_top(&self) -> bool {
        self.name == b"."
    }
}
