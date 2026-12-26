use camino::Utf8Path;
use clap::Args;
use exn::ResultExt;
use ink_server::{All, Error, Full, Layout, Writers};
use jiff::Timestamp;
use jiff::tz::TimeZone;
use model::Size;
use show::{Columns, Screen};

use super::run::section::{Backup, Disk, Writer};
use super::space::{Last, Space};
use super::{Command, Root};

/// What the server holds.
#[derive(Debug, Args)]
pub struct Status {
    /// Says it as one object of JSON.
    #[arg(long)]
    json: bool,
    #[command(flatten)]
    writer: Writer,
    #[command(flatten)]
    disk: Disk,
    #[command(flatten)]
    backup: Backup,
}

/// All of it, as facts.
#[derive(Debug, serde::Serialize)]
struct Report {
    /// Whether a server runs on the folder.
    running: bool,
    writers: Count,
    /// Bytes of what all writers sent.
    held: u64,
    room: Space,
    builds: Builds,
    backup: Last,
    /// The last time as many readers were answered as there may be.
    full: Option<Full>,
}

#[derive(Debug, Default, serde::Serialize)]
struct Count {
    here: usize,
    gone: usize,
    /// Invites nobody has used.
    invites: usize,
    /// Those of the writers that cannot be read, who are in none of the other numbers.
    unread: usize,
}

#[derive(Debug, serde::Serialize)]
struct Builds {
    /// Folders that changed since their site was built.
    waiting: usize,
    last: Option<Timestamp>,
    /// That of the volume they write to, when they have one of their own.
    room: Option<Space>,
}

impl Status {
    pub fn run(&self, root: &Root) -> exn::Result<(), Error> {
        let report = self.report(&root.there()?)?;
        if self.json {
            let text = serde_json::to_string_pretty(&report).or_raise(|| Error::Reply)?;
            return Command::say(format_args!("{text}\n"));
        }
        Command::say(format_args!("{}", Columns::plain(report.rows()).draw(&Screen::stdout())))
    }

    fn report(&self, layout: &Layout) -> exn::Result<Report, Error> {
        let writers = Writers::new(layout.clone());
        let All { there: seen, bad } = writers.seen()?;
        let gone = seen.iter().filter(|(_, seen)| seen.writer.gone.is_some()).count();
        let count = Count { here: seen.len() - gone, gone, invites: writers.invites()?.there.len(), unread: bad.len() };
        let held = seen.iter().filter_map(|(_, seen)| Some(seen.held?.bytes)).sum();
        let last = seen.iter().filter_map(|(_, seen)| seen.built).max();
        let (room, own) = Space::of(layout, &self.writer, &self.disk)?;
        Ok(Report {
            running: layout.served()?,
            writers: count,
            held,
            room,
            builds: Builds { waiting: Self::entries(&layout.dues())?, last, room: own },
            backup: Last::of(&self.backup),
            full: layout.full()?,
        })
    }

    /// How many files a folder holds; none when it is not there.
    fn entries(folder: &Utf8Path) -> exn::Result<usize, Error> {
        match std::fs::read_dir(folder) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(0),
            entries => Ok(entries.or_raise(|| Error::Keep { path: folder.to_owned() })?.count()),
        }
    }
}

impl Report {
    fn rows(&self) -> [[String; 2]; 7] {
        let Self { running, writers: Count { here, gone, invites, unread }, held, room, builds, backup, full } = self;
        let when = |at: Option<Timestamp>| at.map(|at| TimeZone::UTC.to_datetime(at).strftime("%F %R UTC").to_string());
        let server = if *running { "running" } else { "not running" };
        let last = when(builds.last).map_or_else(|| "none yet".to_owned(), |at| format!("last {at}"));
        let kept = when(backup.at).map_or_else(|| "none yet".to_owned(), |at| format!("last {at}"));
        let own =
            builds.room.map_or_else(String::new, |own| format!(", {} free of {}", Size(own.free), Size(own.total)));
        let unread = if *unread > 0 { format!(", {unread} cannot be read: ink-server check") } else { String::new() };
        let full = full.and_then(|Full { at, all, one }| Some((when(Some(at))?, all, one)));
        let readers = full.map_or_else(
            || "always had room".to_owned(),
            |(at, all, one)| format!("last too many {at}: {all} at once, {one} of them from one address"),
        );
        let old = if backup.old { ", too old: ink-server check" } else { "" };
        [
            ["server".to_owned(), server.to_owned()],
            ["writers".to_owned(), format!("{here} here, {gone} gone, {invites} invites open{unread}")],
            ["held".to_owned(), format!("{} in their folders", Size(*held))],
            [
                "room".to_owned(),
                format!(
                    "{} free of {}, for {} more writers who fill all",
                    Size(room.free),
                    Size(room.total),
                    room.writers
                ),
            ],
            ["readers".to_owned(), readers],
            ["builds".to_owned(), format!("{} waiting, {last}{own}", builds.waiting)],
            ["backup".to_owned(), format!("{kept}{old}")],
        ]
    }
}
