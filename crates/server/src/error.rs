mod coded;
mod mistake;
pub use mistake::{Mistake, SORRY};

use std::net::SocketAddr;

use camino::Utf8PathBuf;
use model::{Handle, Size};

/// Why the server could not do something, by its code in `docs/reference/codes.md`; the cause, under exn, says what failed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, strum::IntoStaticStr, strum::VariantNames)]
#[non_exhaustive]
pub enum Error {
    /// A file or folder the server keeps could not be read or written.
    #[error("could not use {path}")]
    #[strum(serialize = "server.keep")]
    Keep {
        /// Where.
        path: Utf8PathBuf,
    },
    /// A command did what it was asked, and the host's log could not be written.
    #[error("it is done, and only the log lacks it: could not write {0}")]
    #[strum(serialize = "server.unnoted")]
    Unnoted(Utf8PathBuf),
    /// A fact the server keeps is there and cannot be read.
    #[error("could not read {path}")]
    #[strum(serialize = "server.illegible")]
    Illegible {
        /// Where.
        path: Utf8PathBuf,
    },
    /// Something else is where a writer's folder is to be, or one in it: a file, a link, or a folder whose name is no handle.
    #[error("{path} is no folder of a writer")]
    #[strum(serialize = "server.stray")]
    Stray {
        /// Where.
        path: Utf8PathBuf,
    },
    /// The file of a key could not be read.
    #[error("could not read {path}")]
    #[strum(serialize = "server.file")]
    File {
        /// The file.
        path: Utf8PathBuf,
    },
    /// Another server has the folder.
    #[error("another server runs on {path}")]
    #[strum(serialize = "server.busy")]
    Busy {
        /// The folder.
        path: Utf8PathBuf,
    },
    /// What can be made again is on another file system than what writers sent.
    #[error("{path} is on another file system than the folder it is in, or on one that cannot link files")]
    #[strum(serialize = "server.apart")]
    Apart {
        /// The folder of what can be made again.
        path: Utf8PathBuf,
    },
    /// The text is no public key.
    #[error("that is not an ssh public key")]
    #[strum(serialize = "server.key")]
    Key,
    /// More than one key was given where one goes.
    #[error("there is more than one key there")]
    #[strum(serialize = "server.several")]
    Several,
    /// Stdin could not be read.
    #[error("could not read stdin")]
    #[strum(serialize = "server.stdin")]
    Stdin,
    /// The reply could not be written to stdout.
    #[error("could not write the reply")]
    #[strum(serialize = "server.reply")]
    Reply,
    /// The threads the server runs on could not be started.
    #[error("could not start the server's threads")]
    #[strum(serialize = "server.start")]
    Start,
    /// The key is already an account.
    #[error("that key already belongs to {handle}")]
    #[strum(serialize = "server.taken")]
    Taken {
        /// Whose it is.
        handle: Handle,
    },
    /// No account has the key.
    #[error("no account has that key")]
    #[strum(serialize = "server.stranger")]
    Stranger,
    /// Someone has the handle.
    #[error("{handle} is someone's already")]
    #[strum(serialize = "server.named")]
    Named {
        /// The name.
        handle: Handle,
    },
    /// No writer has the handle.
    #[error("nobody here is called {handle}")]
    #[strum(serialize = "server.nobody")]
    Nobody {
        /// The name.
        handle: Handle,
    },
    /// The writer is to be deleted, and not closed yet.
    #[error("{handle} is not closed")]
    #[strum(serialize = "server.open")]
    Open {
        /// The writer.
        handle: Handle,
    },
    /// The folder given as the server's is not there.
    #[error("there is no {path}")]
    #[strum(serialize = "server.nowhere")]
    Nowhere {
        /// The folder.
        path: Utf8PathBuf,
    },
    /// The folder is another user's than the one who runs the command.
    #[error("{path} belongs to another user")]
    #[strum(serialize = "server.foreign")]
    Foreign {
        /// The folder.
        path: Utf8PathBuf,
    },
    /// The folder is in root's group, which a command run as root would stay in.
    #[error("{path} is in root's group")]
    #[strum(serialize = "server.group")]
    Group {
        /// The folder.
        path: Utf8PathBuf,
        /// The number of its owner, who may have no account here.
        user: u32,
    },
    /// The writer was closed.
    #[error("{handle} is closed")]
    #[strum(serialize = "server.closed")]
    Closed {
        /// The writer.
        handle: Handle,
    },
    /// Nobody can use the invite.
    #[error("{invite} is no invite, or was used")]
    #[strum(serialize = "server.uninvited")]
    Uninvited {
        /// The invite.
        invite: crate::writers::Invite,
    },
    /// GitHub did not say whose a name is.
    #[error("github did not say whose name {handle} is")]
    #[strum(serialize = "server.github")]
    Github {
        /// The name.
        handle: Handle,
    },
    /// A service gave an answer that says nothing.
    #[error("it answered with status {status}")]
    #[strum(serialize = "server.answered")]
    Answered {
        /// The HTTP status.
        status: u16,
    },
    /// The handle is kept for ink itself.
    #[error("{handle} is a name ink keeps for itself")]
    #[strum(serialize = "server.reserved")]
    Reserved {
        /// The name.
        handle: Handle,
    },
    /// An address could not be listened on.
    #[error("could not listen on {address}")]
    #[strum(serialize = "server.listen")]
    Listen {
        /// The address.
        address: SocketAddr,
    },
    /// The address Caddy asks at is one that others reach.
    #[error("domains.listen is {address}, which is not of this machine alone")]
    #[strum(serialize = "server.loopback")]
    Loopback {
        /// The address.
        address: SocketAddr,
    },
    /// No writer has or wishes for the domain.
    #[error("nobody here has {name}")]
    #[strum(serialize = "server.domain")]
    Domain {
        /// The name.
        name: String,
    },
    /// The system says no resolver to ask.
    #[error("the system does not say which DNS resolver to ask")]
    #[strum(serialize = "server.resolver")]
    Resolver,
    /// The program that builds sites could not be run.
    #[error("could not run {program}")]
    #[strum(serialize = "server.worker")]
    Worker {
        /// The program.
        program: Utf8PathBuf,
    },
    /// A newer ink-server laid the folder out.
    #[error("{path} is of layout {layout}, and this ink-server knows up to {known}")]
    #[strum(serialize = "server.newer")]
    Newer {
        /// The folder.
        path: Utf8PathBuf,
        /// Its number.
        layout: u32,
        /// The highest this one knows.
        known: u32,
    },
    /// The folder is of an older layout, which only a start brings forward.
    #[error("{path} is still of layout {layout}, and this ink-server writes {known}")]
    #[strum(serialize = "server.older")]
    Older {
        /// The folder.
        path: Utf8PathBuf,
        /// Its number.
        layout: u32,
        /// This one's.
        known: u32,
    },
    /// An upgrade of the folder failed.
    #[error("could not bring {path} to layout {layout}")]
    #[strum(serialize = "server.upgrade")]
    Upgrade {
        /// The folder.
        path: Utf8PathBuf,
        /// The number it was on its way to.
        layout: u32,
    },
    /// The server on this machine gave no answer.
    #[error("no server answers at {address}")]
    #[strum(serialize = "server.unwell")]
    Unwell {
        /// Where it should listen.
        address: SocketAddr,
    },
    /// The system did not say how much memory there is.
    #[error("the system does not say how much memory there is")]
    #[strum(serialize = "server.measure")]
    Measure,
    /// One build is promised more memory than one may have.
    #[error("{each} for one is more than two thirds of the {all} there is for all builds and pushes")]
    #[strum(serialize = "server.memory")]
    Memory {
        /// The most each may take.
        each: Size,
        /// What there is.
        all: Size,
    },
    /// A build took too long and was stopped.
    #[error("a build took more than {} seconds", .limit.as_secs())]
    #[strum(serialize = "server.slow")]
    Slow {
        /// The most time a build may take.
        limit: std::time::Duration,
    },
    /// A build stopped without a word: it crashed, or took too much memory.
    #[error("a build crashed or took too much memory")]
    #[strum(serialize = "server.crash")]
    Crash,
    /// There was no more room where sites are written.
    #[error("there is no more room for builds")]
    #[strum(serialize = "server.full")]
    Full,
    /// A build failed for a reason that is not the writer's.
    #[error("a build failed: {says}")]
    #[strum(serialize = "server.build")]
    Build {
        /// What it said.
        says: String,
    },
}
