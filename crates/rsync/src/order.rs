mod words;

use crate::error::{Error, Result};
use crate::terms::Able;
use words::Words;

/// What a client asks of the rsync it starts here.
#[derive(Debug, Clone, PartialEq, Eq)]
#[expect(clippy::struct_excessive_bools, reason = "each is an option of rsync")]
pub struct Order {
    /// Where the files go, as typed.
    pub to: String,
    /// What the client can do, of what ink asks for.
    pub able: Able,
    /// Say what would be done, and do nothing.
    pub dry: bool,
    /// Which files here are gone over.
    pub skip: Skip,
    /// What is deleted here that the client does not have.
    pub delete: Option<Delete>,
    /// Whether a folder makes way for a file of its name.
    pub clears: bool,
    /// Leave out empty folders, which the client does; its rules are sent for it.
    prunes: bool,
    /// Send whole files, not what changed in them.
    pub whole: bool,
    /// The bytes sent are compressed.
    pub squeezed: bool,
    /// It asks for a level of 0, which is none at all in the ways of old.
    pub loose: bool,
    /// What the list says of each file besides its name, size and time.
    pub fields: Fields,
}

/// Which files are not asked for, though the client has them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[expect(clippy::struct_excessive_bools, reason = "each is an option of rsync")]
pub struct Skip {
    /// Those of the size here, whatever their time.
    pub sized: bool,
    /// None for their size and time.
    pub never: bool,
    /// Those that are here.
    pub here: bool,
    /// Those that are not.
    pub new: bool,
    /// Those changed here since.
    pub older: bool,
    /// How many seconds two times may differ and count as the same.
    pub window: u64,
}

/// How files here that the client does not have are deleted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Delete {
    /// Before the files come, and not once all are there.
    pub first: bool,
    /// Those too that a rule leaves out.
    pub excluded: bool,
    /// Even when the client could not read all of its own.
    pub anyway: bool,
}

/// What the list holds for each file, which decides how it is read.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[expect(clippy::struct_excessive_bools, reason = "each is an option of rsync that adds a field of its own")]
pub struct Fields {
    pub owner: bool,
    pub group: bool,
    pub devices: bool,
    pub specials: bool,
    pub links: bool,
    /// When it was last read.
    pub visits: bool,
    pub sums: bool,
    /// Owners and groups are numbers only.
    pub numeric: bool,
    /// Folders come with all that is in them.
    pub deep: bool,
    /// Names keep the folders typed before them.
    pub relative: bool,
}

/// What the command line of a client comes to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Asked {
    /// All of it.
    Order(Order),
    /// The rest is sent once the program runs, so that no shell reads it.
    Later,
}

impl Order {
    /// Whether the rules on what is left out come before the list. A client whose protocol cannot tell its own rules
    /// from those for both sides sends none when what they leave out is deleted too.
    pub fn ruled(&self, version: i32) -> bool {
        self.prunes || self.delete.is_some_and(|delete| !delete.excluded || version >= 29)
    }

    /// Reads the words after `rsync`.
    pub fn read(words: &[String]) -> Result<Asked> {
        let read = Words::read(words)?;
        if read.sender {
            exn::bail!(Error::Sends);
        }
        if !read.server {
            exn::bail!(Error::Local);
        }
        let to = match read.places.as_slice() {
            [] if read.secluded => return Ok(Asked::Later),
            // The first is where the sender would read from, which is a dot when there is none.
            [_] => String::new(),
            [_, to] => to.clone(),
            _ => exn::bail!(Error::Places),
        };
        let deep = read.recursive && !read.no_recursive;
        let delete = read.deletes().then_some(Delete {
            first: read.delete_before,
            excluded: read.delete_excluded,
            anyway: read.ignore_errors,
        });
        if delete.is_some() && read.cvs {
            exn::bail!(Error::Option { option: "-C with --delete".to_owned() });
        }
        Ok(Asked::Order(Self {
            to,
            able: Able::read(&read.able()),
            dry: read.dry,
            skip: Skip {
                sized: read.size_only,
                never: read.ignore_times,
                here: read.ignore_existing,
                new: read.existing,
                older: read.update,
                window: read.window.max(0).unsigned_abs(),
            },
            prunes: read.prune,
            delete,
            clears: delete.is_some() || read.force,
            whole: read.whole,
            squeezed: read.compress,
            loose: read.compress_level == Some(0),
            fields: Fields {
                owner: read.owner,
                group: read.group,
                devices: read.devices,
                specials: read.devices && !read.no_specials || read.specials,
                links: read.links,
                visits: read.visits > 0,
                sums: read.checksum,
                numeric: read.numeric_ids,
                deep,
                relative: read.relative,
            },
        }))
    }
}

#[cfg(test)]
mod tests;
