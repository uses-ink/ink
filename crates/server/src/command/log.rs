mod levels;

use anstream::{AutoStream, ColorChoice};
use clap::{Args, ValueEnum};
use rustix::fs::fstat;
use std::fmt;
use tracing::level_filters::LevelFilter;
use tracing::{Event, Level, Subscriber};
use tracing_subscriber::filter::Targets;
use tracing_subscriber::fmt::format::{Format, Full, Writer};
use tracing_subscriber::fmt::{FmtContext, FormatEvent, FormatFields};
use tracing_subscriber::layer::SubscriberExt as _;
use tracing_subscriber::registry::LookupSpan;
use tracing_subscriber::util::SubscriberInitExt as _;

use levels::Levels;

/// What is in the log, and how it is written.
#[derive(Debug, Args)]
#[command(next_help_heading = "log")]
#[group(skip)]
pub struct Log {
    /// How much is logged: error, warn, info or debug, of everything or of one part, like `warn,ink_server=debug`;
    /// its variable is `INK_LOG`.
    #[arg(id = "log.level", global = true, value_name = "LEVEL", env = "INK_LOG", default_value = "info")]
    level: Levels,
    /// How the log is written [default: journal under systemd, else plain].
    #[arg(id = "log.form", global = true, value_name = "FORM")]
    form: Option<Form>,
    /// The device and inode of the journal, which systemd sets for a program whose stderr it may be.
    #[arg(long, global = true, env = "JOURNAL_STREAM", hide = true)]
    journal: Option<String>,
}

// Docs on its variants would turn the help of the whole command into its long form.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Form {
    // Lines with the time, in colour on a terminal.
    Plain,
    // Lines for journald, which has the time and is told how bad each is.
    Journal,
    // An object of JSON on each line.
    Json,
}

/// Lines that begin with how bad they are, as `sd-daemon(3)` has it: `<3>` is an error.
struct Journal(Format<Full, ()>);

impl Log {
    /// Writes the log to stderr from now on.
    pub fn start(&self) {
        let most = self.level.most();
        // Other crates speak only below the usual level, and then it matters who does.
        let whose = most > LevelFilter::INFO;
        let log = tracing_subscriber::fmt().with_max_level(most).with_writer(std::io::stderr).with_target(whose);
        match self.form() {
            Form::Plain => {
                let colour = AutoStream::choice(&std::io::stderr()) != ColorChoice::Never;
                self.begin(log.with_ansi(colour).finish());
            }
            Form::Journal => {
                let line = tracing_subscriber::fmt::format().without_time().with_target(whose).with_ansi(false);
                self.begin(log.with_ansi(false).event_format(Journal(line)).finish());
            }
            Form::Json => self.begin(log.json().flatten_event(true).with_current_span(false).finish()),
        }
    }

    fn begin(&self, log: impl Subscriber + for<'a> LookupSpan<'a> + Send + Sync) {
        log.with(Targets::from(&self.level)).init();
    }

    fn form(&self) -> Form {
        let journal = || Journal::reads(self.journal.as_deref()?).then_some(Form::Journal);
        self.form.or_else(journal).unwrap_or(Form::Plain)
    }
}

impl Journal {
    /// Whether stderr is the journal's, going by what `JOURNAL_STREAM` says.
    fn reads(stream: &str) -> bool {
        let Some((device, file)) = stream.split_once(':') else { return false };
        // Programs started by one that has the variable inherit it, wherever their stderr goes.
        fstat(std::io::stderr()).is_ok_and(|own| device.parse() == Ok(own.st_dev) && file.parse() == Ok(own.st_ino))
    }

    const fn grade(level: Level) -> u8 {
        match level {
            Level::ERROR => 3,
            Level::WARN => 4,
            Level::INFO => 6,
            _ => 7,
        }
    }
}

/// What stopped a command, with each line marked as an error when the journal reads it: `journalctl -p warning` is where
/// a host looks for why the server does not start.
pub fn graded(stream: Option<&str>, drawn: &str) -> String {
    if !stream.is_some_and(Journal::reads) {
        return drawn.to_owned();
    }
    let mark = format!("<{}>", Journal::grade(Level::ERROR));
    format!("{mark}{}\n", drawn.trim_end().replace('\n', &format!("\n{mark}")))
}

impl<S, N> FormatEvent<S, N> for Journal
where
    S: Subscriber + for<'a> LookupSpan<'a>,
    N: for<'a> FormatFields<'a> + 'static,
{
    fn format_event(&self, context: &FmtContext<'_, S, N>, mut to: Writer<'_>, event: &Event<'_>) -> fmt::Result {
        write!(to, "<{}>", Self::grade(*event.metadata().level()))?;
        self.0.format_event(context, to, event)
    }
}
