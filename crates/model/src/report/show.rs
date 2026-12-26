use std::fmt::{self, Write as _};

use crate::Visible;

use super::{Change, Diagnostic, Fate, FileReport, Off, Report};

/// The report as plain lines: what rsync and scp show on stderr and git shows after `remote:`.
impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Notes quote what the writer wrote, and this goes to a terminal.
        let mut f = Visible(f);
        let width = self.files.iter().map(|file| file.name.as_str().chars().count()).max().unwrap_or(0);
        for file in &self.files {
            writeln!(f, "{file:width$}")?;
            for diagnostic in &file.diagnostics {
                writeln!(f, "{:width$}    {diagnostic}", "")?;
            }
            if file.more.count() > 0 {
                writeln!(f, "{:width$}    and {} more", "", file.more.count())?;
            }
        }
        Ok(())
    }
}

/// The name, as wide as asked, and what became of the file.
impl fmt::Display for FileReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.name.fmt(f)?;
        write!(f, "  {}", self.fate)?;
        if self.change == Change::Changed {
            write!(f, " ({})", self.change)?;
        }
        Ok(())
    }
}

impl fmt::Display for Fate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Published(kind, route) => write!(f, "{kind} at {route}"),
            Self::Used(kind) => write!(f, "{kind}"),
            Self::Draft(None) => f.write_str("hidden, draft: true"),
            Self::Draft(Some(route)) => write!(f, "draft at {route}"),
            Self::Ahead(day) => write!(f, "waits for {day}"),
            Self::Private => Off::Private.fmt(f),
            Self::Unlinked => f.write_str("not linked"),
            Self::Shut(kind, Some(route)) => write!(f, "{kind} of a draft at {route}"),
            Self::Shut(_, None) => f.write_str("a draft shows it"),
            Self::Skipped(_) => Off::Skipped.fmt(f),
            Self::Hidden => f.write_str("hidden"),
            Self::Removed => f.write_str("removed"),
        }
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(line) = self.line {
            write!(f, "line {line}: ")?;
        }
        self.problem.fmt(f)?;
        if let Some(detail) = self.problem.detail() {
            write!(f, "; {detail}")?;
        }
        write!(f, " [{}]", self.code())
    }
}
