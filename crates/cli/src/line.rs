use std::borrow::Cow;
use std::io::Write as _;

use exn::ResultExt;
use jiff::civil::Date;
use model::{Change, Code, Diagnostic, Fate, FileReport, Kind, Name, Report, Route, Severity};
use serde_with::{DisplayFromStr, serde_as};

use crate::Failure;
use crate::error::Error;

/// One line of `--json`: what a program reads in place of the drawn report. Fields are only ever added; a
/// change to one that is there raises [`Line::VERSION`].
#[serde_as]
#[derive(Debug, serde::Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Line<'a> {
    /// Starts the lines of one build.
    Report {
        /// The version of these lines.
        schema_version: u32,
    },
    /// One file.
    File {
        /// Its name in the folder.
        name: &'a str,
        /// What became of it.
        fate: &'static str,
        /// What it is on the site.
        #[serde_as(as = "Option<DisplayFromStr>")]
        #[serde(skip_serializing_if = "Option::is_none")]
        kind: Option<Kind>,
        /// Its address on the site.
        #[serde(skip_serializing_if = "Option::is_none")]
        route: Option<&'a str>,
        /// The day it waits for.
        #[serde_as(as = "Option<DisplayFromStr>")]
        #[serde(skip_serializing_if = "Option::is_none")]
        day: Option<Date>,
        /// Left out for a name that is no path: ink does not follow those from build to build.
        #[serde_as(as = "Option<DisplayFromStr>")]
        #[serde(skip_serializing_if = "Option::is_none")]
        change: Option<Change>,
        /// What was noticed in it.
        notes: Vec<Note>,
        /// How many notes more than are listed.
        more: usize,
        /// How many of those are warnings.
        more_warnings: usize,
    },
    /// What stopped the build; its exit code says whose move it is.
    Failed {
        /// Its code.
        code: &'static str,
        /// What went wrong.
        message: String,
        /// What is wrong at the place it is about.
        #[serde(skip_serializing_if = "Option::is_none")]
        detail: Option<String>,
        /// What to do.
        help: String,
        /// The file it is about, if it is about one.
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        /// The bytes of that file it is about, from its start.
        #[serde(skip_serializing_if = "Option::is_none")]
        bytes: Option<[usize; 2]>,
    },
    /// The preview is listening.
    Serving {
        /// An address to open.
        url: &'a str,
    },
    /// The site is written.
    Built {
        /// How many files it has.
        files: usize,
        /// Where it is.
        out: &'a str,
    },
}

/// Something noticed in a file.
#[serde_as]
#[derive(Debug, serde::Serialize)]
pub struct Note {
    #[serde_as(as = "DisplayFromStr")]
    code: Code,
    #[serde_as(as = "DisplayFromStr")]
    severity: Severity,
    message: String,
    /// What was wanted there, or what was probably meant.
    #[serde(skip_serializing_if = "Option::is_none")]
    detail: Option<String>,
    help: Cow<'static, str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    line: Option<usize>,
    /// The first byte of that line it is about, and the one after the last.
    #[serde(skip_serializing_if = "Option::is_none")]
    columns: Option<[usize; 2]>,
}

impl<'a> Line<'a> {
    /// The version of these lines.
    const VERSION: u32 = 1;

    /// The lines of a report.
    pub fn of(report: &'a Report) -> impl Iterator<Item = Self> {
        std::iter::once(Self::Report { schema_version: Self::VERSION }).chain(report.files().iter().map(Self::file))
    }

    /// The line of what stopped a build.
    #[must_use]
    pub fn failed(failure: &Failure<'_>) -> Self {
        let excerpt = failure.excerpt();
        Self::Failed {
            code: failure.code(),
            message: failure.headline(),
            detail: excerpt.map(|excerpt| excerpt.label.clone()),
            help: failure.help(),
            name: excerpt.map(|excerpt| excerpt.origin.clone()),
            bytes: excerpt.map(|excerpt| [excerpt.span.start, excerpt.span.end]),
        }
    }

    fn file(file: &'a FileReport) -> Self {
        let (kind, route) = match &file.fate {
            Fate::Published(kind, route) => (Some(*kind), Some(route.as_str())),
            Fate::Shut(kind, route) => (Some(*kind), route.as_ref().map(Route::as_str)),
            Fate::Draft(route) => (None, route.as_ref().map(Route::as_str)),
            Fate::Used(kind) => (Some(*kind), None),
            Fate::Ahead(_) | Fate::Private | Fate::Unlinked | Fate::Skipped(_) | Fate::Hidden | Fate::Removed => {
                (None, None)
            }
        };
        Self::File {
            name: file.name.as_str(),
            fate: (&file.fate).into(),
            kind,
            route,
            day: if let Fate::Ahead(day) = file.fate { Some(day) } else { None },
            change: matches!(file.name, Name::Path(_)).then_some(file.change),
            notes: file.diagnostics.iter().map(Note::of).collect(),
            more: file.more.count(),
            more_warnings: file.more.warnings,
        }
    }

    /// Writes it to stdout.
    ///
    /// # Errors
    /// When stdout does not take it whole, so that a program is not left with half a report and a success.
    pub fn print(&self) -> exn::Result<(), Error> {
        let mut out = std::io::stdout().lock();
        serde_json::to_writer(&mut out, self).or_raise(|| Error::Reply)?;
        out.write_all(b"\n").and_then(|()| out.flush()).or_raise(|| Error::Reply)
    }
}

impl Note {
    fn of(note: &Diagnostic) -> Self {
        let code = note.code();
        Self {
            code,
            severity: code.severity(),
            message: note.problem.to_string(),
            detail: note.problem.detail(),
            help: code.help(),
            line: note.line,
            columns: note.columns.as_ref().map(|columns| [columns.start, columns.end]),
        }
    }
}
