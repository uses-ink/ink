mod made;

use camino::Utf8PathBuf;
use clap::{Args, ValueHint};
use disk::Folder;
use exn::{OptionExt, ResultExt};
use jiff::Timestamp;
use model::{Address, Quoted};
use show::Shown;
use site::{Blob, Build, Cache, Limits, Scan, Shrink};
use store::{Disk, Shelf};

use super::keep::Keep;
use crate::error::Error;
use crate::finding::Finding;
use crate::line::Line;
use crate::{Failure, reply};

pub use made::{Asked, Made};

/// What every command that reads a folder takes.
#[derive(Debug, Clone, Args)]
pub struct Source {
    /// The folder to read.
    #[arg(default_value = ".", value_parser = super::folder(), value_hint = ValueHint::DirPath)]
    pub folder: Utf8PathBuf,
    /// Print the report to stdout as JSON, one object per line.
    #[arg(long)]
    pub json: bool,
    /// Print each thing to put right on a line of its own, as editors and CI read them.
    #[arg(long, conflicts_with = "json")]
    short: bool,
    /// List every file, however many there are.
    #[arg(long, conflicts_with_all = ["json", "short"])]
    all: bool,
    /// Build as if it were this time, like 2027-01-01T00:00Z: posts of a later day wait.
    #[arg(long, value_name = "TIME", value_parser = Self::time)]
    now: Option<Timestamp>,
    #[command(flatten)]
    pub keep: Keep,
    /// How much the folder may hold: what a hosted writer may, unless a command says otherwise.
    #[arg(skip = Limits::HOSTED)]
    pub limits: Limits,
    /// How its pictures are shrunk.
    #[arg(skip = Shrink::hosted())]
    pub shrink: Shrink,
}

impl Source {
    /// The ink a folder is for when nothing says another: its limits and its address.
    pub const HOSTED: &'static str = "uses.ink";

    /// The time of `--now`, or how one is written: the parser's own words are about digits.
    fn time(written: &str) -> Result<Timestamp, &'static str> {
        written.parse().map_err(|_| "it is no time, which is written like 2027-01-01T00:00Z")
    }

    /// Lifts what a hosted site is held to, for who builds their own. How deep text nests and how long a page of a
    /// list is stay: they are how pages are made.
    pub fn unbound(&mut self) {
        let Limits { depth, list, .. } = self.limits;
        self.limits = Limits { depth, list, ..Limits::NONE };
        (self.shrink.pixels, self.shrink.memory) = (u64::MAX, u64::MAX);
    }

    /// The folder's name, which titles the site when `_ink.toml` does not.
    fn name(&self) -> String {
        let absolute = std::path::absolute(&self.folder).ok();
        absolute
            .as_deref()
            .and_then(std::path::Path::file_name)
            .map_or_else(|| self.folder.to_string(), |name| name.to_string_lossy().into_owned())
    }

    /// That the folder is there, for a command that reads it.
    pub fn there(&self) -> exn::Result<(), Error> {
        let path = self.folder.clone();
        match std::fs::exists(&self.folder) {
            Ok(false) => exn::bail!(Error::Nowhere { path }),
            // Whatever else is wrong with it is told by reading it.
            _ => Ok(()),
        }
    }

    /// What to do with a folder that has nothing in it: the one file to write, or `ink new`.
    pub fn first(&self) -> Vec<(String, &'static str)> {
        let folder = self.folder.as_str().trim_end_matches('/');
        let file = if folder == "." { "hello.md".to_owned() } else { format!("{folder}/hello.md") };
        let echo = Quoted::line(&["echo", "# hello"]);
        let file = Quoted::line(&[&Quoted::path(&file)]);
        let new = Quoted::line(&["ink", "new", &Quoted::path(self.folder.as_str())]);
        vec![(format!("{echo} > {file}"), "one file is a site"), (new, "or start from a first post")]
    }

    #[expect(clippy::disallowed_methods, reason = "this is the host that passes it in")]
    pub(super) fn now() -> Timestamp {
        Timestamp::now()
    }

    /// The address of a site that stays on this machine.
    pub fn local(port: u16) -> exn::Result<Address, Error> {
        Address::local(port).ok_or_raise(|| Error::Serve { port })
    }

    /// Puts the copies of these pictures into the cache: of each the smaller ones, and of those marked the one for the
    /// feed too.
    pub fn copy(&self, pictures: &[(Blob, bool)], kept: &Shelf<Disk>) {
        let all: Vec<_> = pictures.iter().map(|(picture, _)| picture.clone()).collect();
        self.shrink.make(&all, kept);
        let fed: Vec<_> = pictures.iter().filter(|(_, mailed)| *mailed).map(|(picture, _)| picture.clone()).collect();
        self.shrink.mail(&fed, kept);
    }

    /// What is to be built when it is built by hand: the folder as it is now, for this address.
    pub fn asked<'a>(&self, address: &'a Address) -> Asked<'a> {
        let now = self.now.unwrap_or_else(Self::now);
        Asked::of(address, now)
    }

    /// Reads and builds the folder, reusing and refilling `cache`, printing the report.
    pub fn build(&self, folder: &mut Folder, asked: Asked<'_>, cache: &mut Cache<Disk>) -> exn::Result<Made, Error> {
        let site = asked.served.then_some(asked.address);
        let made = self.make(folder, cache, asked)?;
        self.tell(&made, site)?;
        Ok(made)
    }

    /// Prints the report of a build, whose rows lead to the `site` if it is there to be opened.
    pub fn tell(&self, made: &Made, site: Option<&Address>) -> exn::Result<(), Error> {
        if self.json {
            Line::of(&made.built.report).try_for_each(|line| line.print())?;
        } else if self.short {
            for finding in Finding::of(&self.folder, &made.built.report) {
                reply::say(format_args!("{finding}"))?;
            }
        } else {
            made.listing(if self.all { Shown::All } else { Shown::Glance }, site).print();
        }
        Ok(())
    }

    /// Says what stopped a build to whoever reads the lines, too: else they end with nothing said of the file.
    pub fn stopped(&self, error: &exn::Exn<Error>) -> exn::Result<(), Error> {
        let failure = Failure::of(error);
        if self.json {
            Line::failed(&failure).print()?;
        } else if let Some(finding) = self.short.then(|| Finding::stopped(&self.folder, &failure)).flatten() {
            reply::say(format_args!("{finding}"))?;
        }
        Ok(())
    }

    /// Whether what was printed is for a program to read, which is all it gets on stdout.
    pub const fn lines(&self) -> bool {
        self.json || self.short
    }

    /// The same as it is at `now`, printing nothing.
    pub fn make(&self, folder: &mut Folder, cache: &mut Cache<Disk>, asked: Asked<'_>) -> exn::Result<Made, Error> {
        let limits = self.limits;
        let tree = folder.read(Scan::new(limits)).or_raise(|| Error::Build)?;
        let host = asked.host(self.name(), limits, self.shrink.clone());
        let built = Build::new(host).run(&tree, cache).or_raise(|| Error::Build)?;
        Ok(Made { built, tree })
    }
}
