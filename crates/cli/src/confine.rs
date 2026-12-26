#[cfg(target_os = "linux")]
mod calls;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
#[cfg(test)]
mod tests;

use camino::Utf8PathBuf;
use clap::Args;
use clap::builder::{PossibleValuesParser, TypedValueParser as _};
use exn::{IteratorExt as _, ResultExt};
use model::{Confine, Size};
use rustix::process::{Resource, Rlimit, setrlimit};
use strum::VariantNames as _;

use crate::Failure;
use crate::error::Error;

/// How a build is kept to its folders.
#[derive(Debug, Clone, Copy, Args)]
pub struct Walls {
    /// Keep this from all but its folders: `full` does or ends, `most` does what this system can.
    #[arg(
        long, value_name = "HOW", num_args = 0..=1, require_equals = true, default_value = "none",
        default_missing_value = "full",
        value_parser = PossibleValuesParser::new(Confine::VARIANTS).try_map(|how| how.parse::<Confine>())
    )]
    confine: Confine,
}

/// All of the disk a build needs. Kept to it, one that a hostile file has taken over can read no other file, write
/// no other folder, run no program and open no connection.
#[derive(Debug, Clone)]
pub struct Reach {
    /// The folders it reads.
    pub read: Vec<Utf8PathBuf>,
    /// The folders it reads and changes.
    pub write: Vec<Utf8PathBuf>,
}

impl Walls {
    /// Keeps this thread, and every one it starts from now on, to `reach` for good. So it comes before any other
    /// thread is started.
    ///
    /// # Errors
    /// When a folder is not there, or all must be held and the system cannot.
    pub fn enter(self, reach: &Reach) -> exn::Result<(), Error> {
        if self.confine == Confine::None {
            return Ok(());
        }
        self.lacks(reach.keep(self.confine).or_raise(|| Error::Confine)?)
    }

    /// Starts the threads that build, as many as were asked for, and lets no other start.
    ///
    /// # Errors
    /// When they do not start, or all must be held and the system cannot.
    pub fn crew(self) -> exn::Result<(), Error> {
        rayon::ThreadPoolBuilder::new().build_global().or_raise(|| Error::Threads)?;
        self.alone()
    }

    /// Lets no thread start from now on: the system counts those of the server and of all builds together, so one build
    /// could leave none to the rest.
    ///
    /// # Errors
    /// When all must be held and the system cannot.
    pub fn alone(self) -> exn::Result<(), Error> {
        if self.confine == Confine::None {
            return Ok(());
        }
        self.lacks(Reach::close().err().into_iter().collect())
    }

    /// Goes on without what the system cannot hold, if whoever started this said so.
    fn lacks(self, lacks: Vec<std::io::Error>) -> exn::Result<(), Error> {
        if lacks.is_empty() {
            return Ok(());
        }
        let lacks = lacks.into_iter().raise(Error::Confine);
        if self.confine == Confine::Full {
            return Err(lacks);
        }
        Failure::of(&lacks).warn();
        Ok(())
    }
}

/// Stops this process when it takes more than `now` memory, which others can raise to `most`; once it is confined, it
/// cannot itself.
///
/// # Errors
/// When the system does not take the limit.
pub fn memory(now: Size, most: Size) -> exn::Result<(), Error> {
    let limit = Rlimit { current: Some(now.0), maximum: Some(most.0) };
    setrlimit(Resource::Data, limit).map_err(std::io::Error::from).or_raise(|| Error::Memory { most })
}

#[cfg(not(target_os = "linux"))]
impl Reach {
    /// Holds nothing: ink knows no way to do it on this system.
    ///
    /// # Errors
    /// Never.
    fn keep(&self, _confine: Confine) -> std::io::Result<Vec<std::io::Error>> {
        Ok(vec![std::io::ErrorKind::Unsupported.into()])
    }

    /// Lets no other thread start.
    ///
    /// # Errors
    /// Always, as above.
    fn close() -> std::io::Result<()> {
        Err(std::io::ErrorKind::Unsupported.into())
    }
}
