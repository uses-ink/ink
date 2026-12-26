use std::net::Ipv4Addr;

use camino::Utf8PathBuf;
use model::{Blame, Coded, Either, Near, Quoted, Size};
use strum::VariantArray as _;

/// Why a command could not finish; the cause, under exn, says what underneath failed.
///
/// Each variant names its stable code, documented in `docs/reference/codes.md`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, strum::IntoStaticStr, strum::VariantNames)]
#[non_exhaustive]
pub enum Error {
    /// The site could not be built.
    #[error("the site could not be built")]
    #[strum(serialize = "cli.build")]
    Build,
    /// The site could not be written.
    #[error("the site could not be written")]
    #[strum(serialize = "cli.write")]
    Write,
    /// The cache did not work, or no folder for it is known.
    #[error("could not use the cache")]
    #[strum(serialize = "cli.cache")]
    Cache,
    /// What the last build held could not be read or kept.
    #[error("could not use the record of the last build")]
    #[strum(serialize = "cli.last")]
    Last,
    /// The system did not take the memory limit.
    #[error("could not limit memory to {most}")]
    #[strum(serialize = "cli.memory")]
    Memory {
        /// The limit.
        most: Size,
    },
    /// The system could not keep the build to its own folders.
    #[error("could not keep the build to its own folders")]
    #[strum(serialize = "cli.confine")]
    Confine,
    /// The threads that build could not be started.
    #[error("could not start the threads of a build")]
    #[strum(serialize = "cli.threads")]
    Threads,
    /// A folder ink writes in could not be made.
    #[error("could not make the folder {path}")]
    #[strum(serialize = "cli.folder")]
    Folder {
        /// The folder.
        path: Utf8PathBuf,
    },
    /// The folder could not be watched, or a change in it may have been missed.
    #[error("could not watch {path}")]
    #[strum(serialize = "cli.watch")]
    Watch {
        /// The folder.
        path: Utf8PathBuf,
    },
    /// The preview stopped rebuilding, so it would only show an old site.
    #[error("the preview stopped rebuilding")]
    #[strum(serialize = "cli.stopped")]
    Stopped,
    /// The reply could not be written to stdout.
    #[error("could not write the reply")]
    #[strum(serialize = "cli.reply")]
    Reply,
    /// Nothing in the folder says which program it is for.
    #[error("could not tell what {path} was made for")]
    #[strum(serialize = "cli.engine")]
    Engine {
        /// The folder.
        path: Utf8PathBuf,
    },
    /// The folder could not be made into one for ink.
    #[error("the folder could not be imported")]
    #[strum(serialize = "cli.import")]
    Import,
    /// The folder to make is inside the one to import, which is left as it is.
    #[error("{to} is inside {from}, which import leaves as it is")]
    #[strum(serialize = "cli.inside")]
    Inside {
        /// The folder to import.
        from: Utf8PathBuf,
        /// The folder to make.
        to: Utf8PathBuf,
    },
    /// A file has a warning and none was to have one.
    #[error("{warnings} warnings, and --strict takes none")]
    #[strum(serialize = "cli.strict")]
    Strict {
        /// How many.
        warnings: usize,
    },
    /// A new site could not be started.
    #[error("no site was started in {path}")]
    #[strum(serialize = "cli.new")]
    New {
        /// The folder.
        path: Utf8PathBuf,
    },
    /// No folder is there to read.
    #[error("{path} is not there")]
    #[strum(serialize = "cli.nowhere")]
    Nowhere {
        /// The folder.
        path: Utf8PathBuf,
    },
    /// The new site is written; something was left behind.
    #[error("the site is written, with something left to clean up")]
    #[strum(serialize = "cli.left")]
    Left,
    /// What a server asks of a build could not be read.
    #[error("could not read what to build")]
    #[strum(serialize = "cli.order")]
    Order,
    /// The pictures could not be shrunk, for a reason that is not in them.
    #[error("the pictures could not be shrunk")]
    #[strum(serialize = "cli.shrink")]
    Shrink,
    /// What was pushed could not be read, for a reason that is not in it.
    #[error("could not read what was pushed")]
    #[strum(serialize = "cli.unpack")]
    Unpack,
    /// The preview could not listen.
    #[error("could not serve on port {port}")]
    #[strum(serialize = "cli.serve")]
    Serve {
        /// The port.
        port: u16,
    },
    /// There is no network to share the preview on.
    #[error("this computer has no address of a local network to share the preview on")]
    #[strum(serialize = "cli.lan")]
    Lan,
    /// The address asked for is this computer's own.
    #[error("{address} is this computer itself, which no phone reaches")]
    #[strum(serialize = "cli.loopback")]
    Loopback {
        /// What was given.
        address: Ipv4Addr,
    },
    /// The address asked for is one that others than neighbours may reach.
    #[error("{address} may be reached by strangers, and the preview goes unencrypted")]
    #[strum(serialize = "cli.public")]
    Public {
        /// What was given.
        address: Ipv4Addr,
    },
    /// No network of this computer has the address asked for.
    #[error("this computer is in no network as {address}")]
    #[strum(serialize = "cli.absent")]
    Absent {
        /// What was given.
        address: Ipv4Addr,
    },
    /// Several networks could be meant, and none is picked for the writer.
    #[error("this computer is in several networks: {found}")]
    #[strum(serialize = "cli.several")]
    Several {
        /// Each address with the name of its interface.
        found: String,
        /// The first of them.
        one: Ipv4Addr,
    },
    /// No diagnostic has this code.
    #[error("no diagnostic is called {code}")]
    #[strum(serialize = "cli.code")]
    Code {
        /// What was given.
        code: String,
        /// What was probably meant.
        near: Near,
    },
}

impl Coded for Error {
    fn code(&self) -> &'static str {
        self.into()
    }

    fn help(&self) -> String {
        let help = match self {
            Self::Lan | Self::Public { .. } => {
                "ink shares on private and link-local addresses alone: any other, 100.64.x.x too, may have strangers on it"
            }
            Self::Loopback { .. } => "give --lan the address this computer has in a network, or none",
            Self::Absent { .. } => "ink serve --lan finds the address by itself where there is one",
            Self::Several { one, .. } => return format!("add the one your phone is in to --lan, like --lan={one}"),
            Self::Strict { .. } => "put them right, or leave --strict out",
            Self::Build => "the report says which file or setting",
            Self::Write => "the previous site is untouched",
            Self::Watch { .. } => "save a file again to rebuild",
            Self::Stopped => "this is a bug in ink; what it printed above says where",
            Self::Cache => "say where to keep it with --cache",
            Self::Last => "delete it and the next build says all is new",
            Self::Memory { .. } => {
                "let this user take as much memory as builds may, or let builds take less: build.memory of ink-server"
            }
            Self::Confine => "keeping a build to its folders needs Linux 5.19 or later, with landlock and seccomp on",
            Self::Threads => {
                "let this user have more threads, as TasksMax of a systemd unit, or builds use fewer: build.threads of ink-server"
            }
            Self::Folder { .. } => "check the space and the permissions of the folder above it",
            Self::Reply => "whatever reads it closed early, or its disk is full",
            Self::Order => "only a server of the same version runs this",
            Self::Left => "delete it yourself",
            Self::Shrink | Self::Unpack => "check the space and the permissions of the server's folder",
            Self::Serve { .. } => "leave --port out and ink finds a free one, or pick another",
            Self::Engine { .. } => return format!("say it with --as: {}", Either(import::Engine::VARIANTS)),
            Self::Import | Self::New { .. } => "nothing was written; the cause says why",
            Self::Inside { .. } => "name a folder outside it, like one beside it",
            Self::Nowhere { path } => {
                let new = Quoted::line(&["ink", "new", &Quoted::path(path.as_str())]);
                return format!("make it and put a .md file in it, or {new}");
            }
            Self::Code { near, .. } => {
                return near.question().unwrap_or_else(|| {
                    "ink explain lists the codes of the notes; an error says its own way on".to_owned()
                });
            }
        };
        help.to_owned()
    }

    fn blame(&self) -> Blame {
        match self {
            Self::Build | Self::Import | Self::New { .. } | Self::Strict { .. } => Blame::Folder,
            Self::Public { .. }
            | Self::Absent { .. }
            | Self::Loopback { .. }
            | Self::Several { .. }
            | Self::Code { .. }
            | Self::Engine { .. }
            | Self::Inside { .. }
            | Self::Nowhere { .. } => Blame::Usage,
            Self::Stopped => Blame::Ink,
            _ => Blame::Machine,
        }
    }
}
