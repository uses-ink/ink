use camino::Utf8PathBuf;
use clap::{Args, ValueHint};
use disk::{Dir, Folder, Squeeze};
use exn::ResultExt;
use model::Address;

use show::{Screen, Tone};
use store::{Disk, Shelf};

use super::Source;
use super::source::Asked;
use crate::error::Error;
use crate::line::Line;
use crate::{Failure, reply};

#[derive(Debug, Args)]
pub struct Build {
    /// Where the site goes; replaced whole, and only if an earlier build made it.
    #[arg(short, long, value_name = "FOLDER", default_value = "public", value_parser = super::folder(), value_hint = ValueHint::DirPath)]
    out: Utf8PathBuf,
    #[arg(short, long, value_name = "URL", help = "Where the site will live, like https://example.com")]
    address: Address,
    /// Write no site if any file has a warning, for CI.
    #[arg(long)]
    strict: bool,
    /// Let the folder and its site be of any size: a hosted site is held to limits.
    #[arg(long)]
    no_limits: bool,
    #[command(flatten)]
    source: Source,
}

impl Build {
    pub fn run(mut self) -> exn::Result<(), Error> {
        if self.no_limits {
            self.source.unbound();
        }
        self.source.there()?;
        Folder::new(&self.source.folder).check().or_raise(|| Error::Build)?;
        let kept = self.source.keep.open()?;
        let done = self.make(&kept);
        if let Err(error) = &done {
            self.source.stopped(error)?;
        }
        // Whatever came of it: a build that fails has filled the cache as well.
        self.source.keep.tidy(&kept);
        done
    }

    /// Builds the site and puts it in place.
    fn make(&self, kept: &Shelf<Disk>) -> exn::Result<(), Error> {
        let mut cache = site::Cache::on(kept.clone());
        let asked = Asked { cards: true, ..self.source.asked(&self.address) };
        let made = self.source.build(&mut Folder::new(&self.source.folder), asked, &mut cache)?;
        if self.strict {
            made.strict()?;
        }
        let built = made.built;
        let dir = Dir::new(&self.out, &self.source.folder, Squeeze::default());
        let left = dir.take(&built.artifacts).or_raise(|| Error::Write)?;
        let files = built.artifacts.len();
        if self.source.json {
            Line::Built { files, out: self.out.as_str() }.print()?;
        } else if !self.source.lines() {
            let screen = Screen::stdout();
            let (mark, out) = (screen.tint(Tone::Good, "\u{2713}"), screen.tint(Tone::Strong, self.out.as_str()));
            reply::say(format_args!("  {mark} {out}  {files} files"))?;
            if let Some(account) = &built.account {
                // A folder of files cannot answer a question, so the host has to.
                let (name, host) = (account.name(), self.address.name());
                reply::say(format_args!(
                    "  a search for @{name}@{host} needs an answer from your host. if it can redirect, send \
                     /.well-known/webfinger to {}",
                    account.finger()
                ))?;
            }
        }
        if let Some(left) = left {
            // The new site is live, so this is no failure.
            Failure::of(&left.raise(Error::Left)).warn();
        }
        Ok(())
    }
}
