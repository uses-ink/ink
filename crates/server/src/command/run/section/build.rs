use std::num::NonZeroUsize;

use camino::Utf8PathBuf;
use clap::builder::{PossibleValuesParser, TypedValueParser as _};
use clap::{ArgAction, Args};
use model::{Confine, Size};
use strum::VariantNames as _;

use crate::command::Root;
use crate::command::time::Time;

/// One build.
#[derive(Debug, Args)]
#[command(next_help_heading = "build")]
#[group(skip)]
pub struct Build {
    /// Another program to build sites with, which takes the commands `ink` does [default: this one].
    #[arg(id = "build.program", value_name = "FILE", value_parser = Root::path())]
    pub program: Option<Utf8PathBuf>,
    /// How builds are kept to their own folders: `full` or none is made, `most` is what this system can, and with `none`
    /// each reaches every file and address the server can.
    #[arg(
        id = "build.confine", value_name = "HOW", default_value = "full",
        value_parser = PossibleValuesParser::new(Confine::VARIANTS).try_map(|how| how.parse::<Confine>())
    )]
    pub confine: Confine,
    /// Whether to draw pictures of titles for links to pages that have no picture.
    #[arg(id = "build.cards", value_name = "BOOL", default_value_t = true, action = ArgAction::Set)]
    pub cards: bool,
    /// The most memory one build or push may take [default: 1GiB, or two thirds of `machine.memory` when that is less].
    #[arg(id = "build.memory", value_name = "SIZE", value_parser = Self::some)]
    pub memory: Option<Size>,
    /// How many threads one build may use.
    #[arg(id = "build.threads", value_name = "COUNT", default_value = "2")]
    pub threads: NonZeroUsize,
    /// The longest one build may take.
    #[arg(id = "build.time", value_name = "TIME", default_value = "2m", value_parser = Time::some)]
    pub time: Time,
    #[command(flatten)]
    pub pictures: Pictures,
    #[command(flatten)]
    pub ready: Ready,
}

/// The smaller copies of pictures, which are made once a site is live.
#[derive(Debug, Args)]
#[command(next_help_heading = "build.pictures")]
#[group(skip)]
pub struct Pictures {
    /// The longest it may take to make the pictures of one upload smaller; what is left goes on with the next upload.
    #[arg(id = "build.pictures.time", value_name = "TIME", default_value = "30m", value_parser = Time::some)]
    pub time: Time,
}

/// One that is done, and stays for the next.
#[derive(Debug, Args)]
#[command(next_help_heading = "build.ready")]
#[group(skip)]
pub struct Ready {
    /// How long a build stays in memory for the next one of the same writer; `0s` starts each anew.
    #[arg(id = "build.ready.time", value_name = "TIME", default_value = "5m")]
    pub time: Time,
}

impl Build {
    /// A size above zero: there is no building in none.
    pub fn some(text: &str) -> Result<Size, String> {
        match text.parse::<Size>() {
            Ok(Size(0)) => Err("a build needs some".to_owned()),
            size => size.map_err(|error| error.to_string()),
        }
    }
}
