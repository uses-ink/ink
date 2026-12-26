//! What each error is called, what helps, and whose doing it is.

use model::{Blame, Coded};

use super::Error;

impl Coded for Error {
    fn code(&self) -> &'static str {
        self.into()
    }

    fn help(&self) -> String {
        let help = match self {
            Self::Read { .. } => "check the path exists and you may read it",
            Self::Garbled { .. } => "delete it and ink starts over, unless it is a file of yours",
            Self::Write { .. } => "check there is space and you may write there",
            Self::Foreign { .. } => "move what is yours away, or pick an empty folder",
            Self::Taken { .. } => "name a folder that is not there yet, or an empty one; nothing is written over",
            Self::Link { .. } => "make the folder it leads to, or delete the link",
            Self::File { .. } => "give the folder the file is in",
            Self::Holds { .. } => "pick an output folder outside the folder being built",
            Self::Nested { .. } => "pick two folders that are apart",
            Self::Old { .. } => "delete it; ink cannot write here again until it is gone",
            Self::Refused { .. } | Self::Crowded { .. } => "send less",
            Self::Missing { .. } => "check the name",
            Self::Exists { .. } => "delete it first, or pick another name",
            Self::Occupied { .. } => "delete what is in it first",
            Self::Folder { .. } => "pick another name, or delete the folder",
            Self::Big { .. } => "send a smaller file",
            Self::Full { .. } | Self::Many { .. } => "delete what you no longer need, then send it again",
            Self::Deep { .. } => "keep it in fewer folders",
            Self::Twice { .. } => "close that one, or wait until it has ended, and send it again",
            Self::Shut { .. } | Self::Barred { .. } | Self::Same { .. } => "nothing to do",
            Self::Changing => "end a command that was stopped halfway",
            Self::Short => "send it again later; whoever runs the server is told",
            Self::Place { .. } => "pick a folder with a UTF-8 name inside another folder",
        };
        help.to_owned()
    }

    fn blame(&self) -> Blame {
        match self {
            Self::Refused { .. }
            | Self::Crowded { .. }
            | Self::Big { .. }
            | Self::Full { .. }
            | Self::Many { .. }
            | Self::Deep { .. } => Blame::Folder,
            Self::Read { .. } | Self::Write { .. } | Self::Old { .. } | Self::Short => Blame::Machine,
            Self::File { .. }
            | Self::Link { .. }
            | Self::Taken { .. }
            | Self::Exists { .. }
            | Self::Occupied { .. }
            | Self::Folder { .. }
            | Self::Shut { .. }
            | Self::Barred { .. }
            // Not the disk's doing, and it is logged where it is found.
            | Self::Changing
            | Self::Same { .. }
            | Self::Missing { .. }
            | Self::Twice { .. }
            | Self::Garbled { .. }
            | Self::Foreign { .. }
            | Self::Holds { .. }
            | Self::Nested { .. }
            | Self::Place { .. } => Blame::Usage,
        }
    }
}
