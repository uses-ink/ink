use model::{Change, Code, Fate, FileReport};

use super::Context;

/// One file's line of the report, to check what became of it.
#[derive(Debug, Clone, Copy)]
pub struct FileCheck<'a> {
    cx: Context<'a>,
    file: &'a FileReport,
}

impl<'a> FileCheck<'a> {
    pub(super) fn new(cx: Context<'a>, file: &'a FileReport) -> Self {
        Self { cx, file }
    }

    /// Its fate in the short words a case writes: `post /hello/`, `picture /pics/a.png`, `home`,
    /// `section`, `footer`, `style`, `settings`, `draft`, `draft /drafts/…/`, `ahead 2026-12-25`, `hidden`,
    /// `unlinked`, `shut`,
    /// `shut /drafts/…/pics/a.png`, `skipped`, `removed`.
    #[must_use]
    pub fn fate(&self) -> String {
        match &self.file.fate {
            Fate::Published(kind, route) => format!("{kind} {route}"),
            Fate::Draft(None) => "draft".to_owned(),
            Fate::Draft(Some(route)) => format!("draft {route}"),
            Fate::Ahead(day) => format!("ahead {day}"),
            Fate::Private => "private".to_owned(),
            Fate::Unlinked => "unlinked".to_owned(),
            Fate::Shut(_, None) => "shut".to_owned(),
            Fate::Shut(_, Some(route)) => format!("shut {route}"),
            other => other.to_string(),
        }
    }

    /// Asserts its fate, in the words of [`Self::fate`].
    ///
    /// # Panics
    /// When it differs.
    #[track_caller]
    pub fn is(self, fate: &str) -> Self {
        let found = self.fate();
        if found != fate {
            self.fail(&format!("expected {fate}, found {found}"));
        }
        self
    }

    /// Asserts it was published at a route, as whatever kind.
    ///
    /// # Panics
    /// When it was not.
    #[track_caller]
    pub fn published(self, route: &str) -> Self {
        if !matches!(&self.file.fate, Fate::Published(_, r) if r.as_str() == route) {
            self.fail(&format!("expected it published at {route}"));
        }
        self
    }

    /// Asserts how it changed since the last build.
    ///
    /// # Panics
    /// When it changed otherwise.
    #[track_caller]
    pub fn change(self, change: Change) -> Self {
        if self.file.change != change {
            self.fail(&format!("expected it {change}, it is {}", self.file.change));
        }
        self
    }

    /// Asserts it carries a diagnostic with this code, on this line when one is given.
    ///
    /// # Panics
    /// When it does not.
    #[track_caller]
    pub fn has(self, code: Code, line: Option<usize>) -> Self {
        let found = self.file.diagnostics.iter().any(|d| d.code() == code && (line.is_none() || d.line == line));
        if !found {
            let at = line.map(|l| format!(" on line {l}")).unwrap_or_default();
            self.fail(&format!("expected {code}{at}"));
        }
        self
    }

    /// Asserts it carries no diagnostic with this code.
    ///
    /// # Panics
    /// When it does.
    #[track_caller]
    pub fn lacks(self, code: Code) -> Self {
        if self.file.diagnostics.iter().any(|d| d.code() == code) {
            self.fail(&format!("expected no {code}"));
        }
        self
    }

    /// Asserts it carries no diagnostic at all.
    ///
    /// # Panics
    /// When it carries one.
    #[track_caller]
    pub fn clean(self) -> Self {
        if !self.file.diagnostics.is_empty() {
            self.fail("expected no diagnostics");
        }
        self
    }

    #[track_caller]
    fn fail(&self, what: &str) -> ! {
        let notes: Vec<String> = self.file.diagnostics.iter().map(ToString::to_string).collect();
        panic!(
            "case {}: {}: {what}\n  it is: {}\n  notes: {}\n\nreport:\n{}",
            self.cx.name,
            self.file.name,
            self.fate(),
            if notes.is_empty() { "none".to_owned() } else { notes.join("; ") },
            self.cx.report
        );
    }
}
