use clap::error::{ContextKind, ContextValue};
use clap::{Arg, ArgAction, CommandFactory as _, FromArgMatches as _, Parser};

use crate::error::{Error, Result};

/// The options of a client that mean something to the side that takes files.
#[derive(Debug, Parser)]
#[command(name = "rsync", no_binary_name = true, disable_help_flag = true, disable_version_flag = true)]
#[command(args_override_self = true)]
#[expect(clippy::struct_excessive_bools, reason = "they are the switches rsync has")]
pub struct Words {
    #[arg(long)]
    pub server: bool,
    #[arg(long)]
    pub sender: bool,
    #[arg(short = 's', long)]
    pub secluded: bool,
    #[arg(short = 'n')]
    pub dry: bool,
    #[arg(short)]
    pub recursive: bool,
    #[arg(long = "no-r")]
    pub no_recursive: bool,
    #[arg(short = 'R')]
    pub relative: bool,
    #[arg(short)]
    pub update: bool,
    #[arg(short)]
    pub links: bool,
    #[arg(short)]
    pub owner: bool,
    #[arg(short)]
    pub group: bool,
    #[arg(short = 'D')]
    pub devices: bool,
    #[arg(long)]
    pub specials: bool,
    #[arg(long)]
    pub no_specials: bool,
    #[arg(short = 'U', action = ArgAction::Count)]
    pub visits: u8,
    #[arg(short = 'W')]
    pub whole: bool,
    #[arg(short)]
    pub checksum: bool,
    #[arg(short = 'C')]
    pub cvs: bool,
    #[arg(short = 'I')]
    pub ignore_times: bool,
    #[arg(short = 'm')]
    pub prune: bool,
    #[arg(short = 'z')]
    pub compress: bool,
    #[arg(long, allow_hyphen_values = true)]
    pub compress_level: Option<i32>,
    /// The program that carries the connection, whose name says here what the client can do.
    #[arg(short = 'e')]
    carrier: Option<String>,
    #[arg(long)]
    pub size_only: bool,
    #[arg(long)]
    pub existing: bool,
    #[arg(long)]
    pub ignore_existing: bool,
    #[arg(long)]
    pub ignore_errors: bool,
    #[arg(long)]
    pub numeric_ids: bool,
    #[arg(long)]
    delete: bool,
    #[arg(long)]
    pub delete_before: bool,
    #[arg(long)]
    delete_during: bool,
    #[arg(long)]
    delete_delay: bool,
    #[arg(long)]
    delete_after: bool,
    #[arg(long)]
    pub delete_excluded: bool,
    #[arg(long)]
    pub force: bool,
    /// How many seconds two times may differ and count as the same. Fewer than none asks to compare what is smaller.
    #[arg(short = '@', long = "modify-window", allow_hyphen_values = true, default_value_t = 0)]
    pub window: i64,
    /// Where from and where to.
    pub places: Vec<String>,
}

/// Options that change nothing for the files of a site: rights and owners are not kept, a file always comes whole
/// into its place, and how fast or how loudly it is sent is up to the client.
const MOOT: [&str; 22] = [
    "delay-updates",
    "super",
    "stats",
    "partial",
    "fuzzy-tree",
    "server-fuzzy-tree",
    "server-fuzzy-tree-filtered",
    "delay-symlinks",
    "copy-unsafe-links",
    "safe-links",
    "use-qsort",
    "fsync",
    "inplace",
    "no-W",
    "msgs2stderr",
    "no-msgs2stderr",
    "preallocate",
    "no-implied-dirs",
    "no-relative",
    "open-noatime",
    "mkpath",
    "old-args",
];
/// The same, with a value.
const VALUED: [&str; 11] = [
    "usermap",
    "groupmap",
    "log-format",
    "timeout",
    "bwlimit",
    "partial-dir",
    "temp-dir",
    "info",
    "debug",
    "max-alloc",
    "skip-compress",
];
/// The same, by one letter.
const LETTERS: [&str; 12] = ["v", "q", "p", "E", "t", "O", "J", "K", "S", "x", "y", "d"];

impl Words {
    pub fn read(words: &[String]) -> Result<Self> {
        let switch = |name: &'static str| Arg::new(name).long(name).action(ArgAction::Count);
        let valued = |name: &'static str| Arg::new(name).long(name).num_args(1).allow_hyphen_values(true);
        let letters = LETTERS.map(|letter| Arg::new(letter).short(letter.chars().next()).action(ArgAction::Count));
        let command = Self::command()
            .args(MOOT.map(switch))
            .args(VALUED.map(valued))
            .args(letters)
            .arg(Arg::new("block-size").short('B').num_args(1));
        let read = command.try_get_matches_from(words).and_then(|matches| Self::from_arg_matches(&matches));
        read.map_err(|error| Self::refusal(&error).into())
    }

    fn refusal(error: &clap::Error) -> Error {
        match error.get(ContextKind::InvalidArg) {
            Some(ContextValue::String(option)) => Error::Option { option: option.clone() },
            _ => Error::Options,
        }
    }

    /// Whether anything may be deleted.
    pub fn deletes(&self) -> bool {
        self.delete
            || self.delete_before
            || self.delete_during
            || self.delete_delay
            || self.delete_after
            || self.delete_excluded
    }

    /// The letters after the dot, before which an unreleased rsync has its version.
    pub fn able(&self) -> String {
        let after = self.carrier.as_deref().and_then(|carrier| carrier.split_once('.'));
        after.map_or_else(String::new, |(_, able)| able.to_owned())
    }
}
