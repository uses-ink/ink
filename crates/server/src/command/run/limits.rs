use std::sync::Arc;

use std::time::Duration;

use camino::Utf8PathBuf;
use disk::Room;
use exn::ResultExt as _;
use home::Here;
use ink_server::{Door, Error, Fronts, Github, Layout, Pace, Proof, Rules, Share, System, Terms, Worker, Writers};
use jiff::Timestamp;
use model::{Gate, Size};

use super::Run;
use super::section::Split;

/// What the settings are to each part of the server.
impl Run {
    /// What part of the memory of a build a folder may be, when all of it is held on to beside what is made of it.
    const PART: u64 = 8;
    /// Longer than a client on the other side of the world takes from one file to the next.
    const QUIET: Duration = Duration::from_secs(2);
    /// The most files one writer may have open at once.
    const OPEN: usize = 64;
    /// The most a client may say beside its files in one upload: their names, what to leave out, and the like.
    const SAID: usize = 8 << 20;
    /// The most of the report on one build a writer is sent.
    const REPORT: u64 = 256 << 10;
    /// How many channels one connection may have open.
    const CHANNELS: usize = 8;
    /// How many keys someone may show before they are told that none is known.
    const SHOWN: usize = 20;

    pub(super) fn room(&self) -> Room {
        Room {
            files: self.writer.files.get(),
            file_bytes: self.writer.file.0,
            total_bytes: self.writer.folder.0,
            changes: self.writer.undo,
            spare: self.disk.spare.0,
        }
    }

    pub(super) fn share(&self, split: Split) -> Share {
        Share {
            memory: split.all.0,
            builds: split.builds,
            push: self.upload.push.0,
            silence: self.upload.silence.0,
            pace: self.writer.builds.0,
            open: Self::OPEN,
            repo: self.writer.repo.0,
            said: Self::SAID,
            notes: self.writer.notes,
            ready: self.build.ready.time.0,
            nap: Share::NAP,
        }
    }

    /// What proves writers' domains; none unless `domains.listen` turns them on.
    ///
    /// # Errors
    /// When that address is one others reach, or there is no resolver.
    pub(super) fn proof(&self, layout: &Layout, clock: fn() -> Timestamp) -> exn::Result<Option<Arc<Proof>>, Error> {
        let Some(address) = self.domains.listen else { return Ok(None) };
        if !address.ip().is_loopback() {
            exn::bail!(Error::Loopback { address });
        }
        let rules = Rules {
            account: self.domains.account.as_ref().map(ToString::to_string),
            issuer: self.domains.issuer.clone(),
            most: self.domains.most.get(),
            weekly: self.domains.weekly.get(),
            every: self.domains.every.0,
            patience: self.domains.patience.0,
            grace: self.domains.grace.0,
        };
        let fronts = Fronts::new(layout.clone());
        let proof = Proof::new(fronts, self.domain.clone(), rules, Arc::new(System::new()?), clock);
        let (name, caa) = (format!("*.{}", self.domain.name()), proof.caa());
        tracing::info!(name, caa, "writers may have domains; publish this CAA record in your own DNS");
        Ok(Some(Arc::new(proof)))
    }

    pub(super) fn door(&self, writers: Writers, github: Option<Github>) -> Door {
        let terms = Terms {
            tries: self.join.address.tries.0,
            gifts: self.writer.invites,
            keys: self.writer.keys.get(),
            contact: self.contact.clone(),
        };
        Door::new(writers, github, terms)
    }

    /// The one that builds sites, with this [program](Self::program).
    #[expect(clippy::disallowed_methods, reason = "this is the host that passes it in")]
    pub(in crate::command) fn worker(&self, split: Split, program: Utf8PathBuf) -> Worker {
        Worker {
            program,
            memory: split.each.0,
            time: self.build.time.0,
            threads: self.build.threads,
            shrinks: split.cores,
            output: self.writer.site.0,
            cache: self.writer.cache.0,
            report: Self::REPORT,
            confine: self.build.confine,
            cards: self.build.cards,
            remember: split.each.0 / Self::PART,
            clock: jiff::Timestamp::now,
        }
    }

    pub(super) fn pace(&self) -> Pace {
        Pace {
            connections: self.ssh.connections.get(),
            each: self.ssh.address.connections.get(),
            arrivals: self.ssh.address.arrivals.0,
            guests: self.join.connections,
            guests_each: self.join.address.connections,
            channels: Self::CHANNELS,
            keys: Self::SHOWN,
            greeting: self.ssh.greeting.0,
            joining: self.join.time.0,
            idle: self.ssh.idle.0,
            settle: self.upload.settle.0,
            stop: self.stop.0,
            quiet: Self::QUIET,
        }
    }

    /// Its program.
    pub(in crate::command) fn program(&self) -> exn::Result<Utf8PathBuf, Error> {
        // A bare name would be looked for where the system keeps programs, not here.
        let program = match &self.build.program {
            Some(program) => camino::absolute_utf8(program).or_raise(|| Error::Worker { program: program.clone() })?,
            None => Self::ITSELF.into(),
        };
        if !program.is_file() {
            exn::bail!(Error::Worker { program });
        }
        Ok(program)
    }

    /// What ink's own pages say of it: how it is reached, and the `print` of its key.
    pub(super) fn here(&self, gate: Gate, print: String, domains: bool) -> Here {
        let room = self.room();
        Here {
            domain: self.domain.clone(),
            gate,
            github: self.github.ask,
            contact: self.contact.clone(),
            domains,
            print,
            room: home::Room {
                file: Size(room.file_bytes),
                folder: Size(room.total_bytes),
                files: room.files,
                changes: room.changes.get(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use clap::Parser;
    use site::Limits;

    use super::Run;

    #[derive(Parser)]
    struct Line {
        #[command(flatten)]
        run: Run,
    }

    #[test]
    fn a_server_starts_with_the_limits_ink_check_holds_a_folder_to() {
        let run = Line::parse_from(["ink-server", "https://uses.ink"]).run;
        let (room, held) = (run.room(), Limits::HOSTED);
        assert_eq!((room.files, room.file_bytes, room.total_bytes), (held.files, held.file_bytes, held.total_bytes));
        assert_eq!((run.writer.site.0, run.writer.notes), (held.output, held.notes));
    }
}
