use std::fs::Metadata;
use std::os::unix::fs::MetadataExt as _;

use camino::Utf8Path;
use exn::ResultExt;
use ink_server::Error;
use rustix::process::{Gid, Uid, geteuid};
use rustix::thread::{set_thread_gid, set_thread_groups, set_thread_uid};

/// Whose the folder of the server is: what a command writes there has to be theirs.
#[derive(Debug, Clone, Copy)]
pub struct Owner {
    user: u32,
    group: u32,
}

impl Owner {
    pub fn of(folder: &Metadata) -> Self {
        Self { user: folder.uid(), group: folder.gid() }
    }

    /// Makes this process theirs when it runs as root and the folder is not root's, so a host types no `runuser`. It gives
    /// rights up and never takes any; the threads started before it would keep theirs, so it comes before the first.
    pub fn become_from_root(self, folder: &Utf8Path) -> exn::Result<(), Error> {
        let Some((user, group)) = self.other(geteuid().is_root(), folder)? else { return Ok(()) };
        let failed = || Error::Foreign { path: folder.to_owned() };
        set_thread_groups(&[]).or_raise(failed)?;
        set_thread_gid(group).or_raise(failed)?;
        // As root this sets the real, effective and saved user at once: there is no way back.
        set_thread_uid(user).or_raise(failed)?;
        Ok(())
    }

    /// Whom to become, run as root or not. A folder in root's group is refused: the command would stay in that group.
    fn other(self, root: bool, folder: &Utf8Path) -> exn::Result<Option<(Uid, Gid)>, Error> {
        if !root || self.user == 0 {
            return Ok(None);
        }
        if self.group == 0 {
            exn::bail!(Error::Group { path: folder.to_owned(), user: self.user });
        }
        Ok(Some((Uid::from_raw(self.user), Gid::from_raw(self.group))))
    }
}

#[cfg(test)]
mod tests {
    use camino::Utf8Path;
    use ink_server::Error;

    use super::Owner;

    #[test]
    fn root_becomes_the_owner_and_never_stays_in_its_own_group() {
        let folder = Utf8Path::new("/var/lib/ink");
        let becomes = |user, group, root| Owner { user, group }.other(root, folder).map(|other| other.is_some());
        assert!(becomes(990, 990, true).unwrap());
        assert!(!becomes(0, 0, true).unwrap() && !becomes(990, 0, false).unwrap());
        assert_eq!(*becomes(990, 0, true).unwrap_err(), Error::Group { path: folder.to_owned(), user: 990 });
    }
}
