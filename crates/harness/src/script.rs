mod claim;
#[cfg(test)]
mod tests;

use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};

use camino::Utf8Path;
use model::Txtar;

use crate::case::Case;
use claim::{Claim, Token};

/// A case written as one txtar file: files, then `@check` lines, in stages split by `@then`.
///
/// ```text
/// A post links to a draft: the link stays text.
/// -- 2026-12-18-hello.md --
/// # Hello
/// See [later](later.md).
/// -- later.md --
/// ---
/// draft: true
/// ---
/// -- @check --
/// file 2026-12-18-hello.md: post /hello/
/// file 2026-12-18-hello.md: ink.link.skipped line 2
/// page /hello/: lacks `a[href="/later/"]`
/// ```
///
/// Sections named with `@` are directives: `@check`, `@then`, `@host` (`key = value` lines),
/// `@picture <path> <w>x<h>`, `@remove <path>`, `@link <path> <target>`.
#[derive(Debug, Clone)]
pub struct Script {
    name: String,
    stages: Vec<Stage>,
}

#[derive(Debug, Clone, Default)]
struct Stage {
    edits: Vec<Edit>,
    claims: Vec<(usize, Claim)>,
}

#[derive(Debug, Clone)]
enum Edit {
    Host(String, String),
    Write(String, String),
    Picture(String, u32, u32),
    Remove(String),
    Link(String, String),
}

impl Stage {
    /// The stage, when it has claims and they can all run: a build that stops leaves nothing else to check.
    fn sound(self, name: &str) -> Self {
        assert!(!self.claims.is_empty(), "{name}: a stage claims nothing, so nothing it does is checked");
        if let Some((line, _)) = self.claims.iter().find(|(_, c)| matches!(c, Claim::Fails(_))) {
            assert!(self.claims.len() == 1, "{name}:{line}: `build: fails` stands alone, no other claim could run");
        }
        self
    }
}

impl Script {
    /// Reads the case file at `path`, named by its path under `root` without the extension; `root` and
    /// `path` are both relative to the crate, as datatest-stable gives them.
    ///
    /// # Panics
    /// When it cannot be read or does not parse.
    #[must_use]
    pub fn load(root: &Utf8Path, path: &Utf8Path) -> Self {
        let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let name = path.strip_prefix(root).unwrap_or(path).with_extension("");
        Self::parse(name.as_str(), &text)
    }

    /// Reads a case from its text.
    ///
    /// # Panics
    /// On a directive or claim it does not know, naming the line.
    #[must_use]
    pub fn parse(name: &str, text: &str) -> Self {
        let mut stages = Vec::new();
        let mut stage = Stage::default();
        let mut named = std::collections::BTreeSet::new();
        for section in Txtar::parse(text).files {
            let mut words = section.name.split_whitespace();
            match (words.next().unwrap_or_default(), words.next(), words.next()) {
                ("@check", None, None) => {
                    for (n, line) in section.text.lines().enumerate() {
                        let line_no = section.line + n;
                        if let Some(claim) = Claim::parse(line).unwrap_or_else(|e| panic!("{name}:{line_no}: {e}")) {
                            stage.claims.push((line_no, claim));
                        }
                    }
                }
                ("@then", None, None) => {
                    named.clear();
                    stages.push(std::mem::take(&mut stage).sound(name));
                }
                ("@host", None, None) => {
                    for line in
                        section.text.lines().filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
                    {
                        let (key, value) =
                            line.split_once('=').unwrap_or_else(|| panic!("{name}: @host line {line:?} has no ="));
                        let value = value.trim().trim_matches('"');
                        stage.edits.push(Edit::Host(key.trim().to_owned(), value.to_owned()));
                    }
                }
                ("@picture", Some(_), Some(size)) => {
                    // A name may have spaces in it, and the size is last.
                    let size = words.last().unwrap_or(size);
                    let path = section.name.trim_start_matches("@picture").trim_end_matches(size).trim();
                    let (w, h) = Token::pair(size, 'x').unwrap_or_else(|e| panic!("{name}: @picture {path}: {e}"));
                    stage.edits.push(Edit::Picture(path.to_owned(), w, h));
                }
                ("@remove", Some(path), None) => stage.edits.push(Edit::Remove(path.to_owned())),
                ("@link", Some(path), Some(target)) => stage.edits.push(Edit::Link(path.to_owned(), target.to_owned())),
                (directive, ..) if directive.starts_with('@') => {
                    panic!("{name}:{}: no directive {}", section.line - 1, section.name)
                }
                (word @ ("check" | "then" | "host" | "picture" | "remove" | "link"), ..) => {
                    panic!("{name}:{}: a file called {word}; @{word} was meant", section.line - 1)
                }
                _ => {
                    let new = named.insert(section.name.clone());
                    assert!(new, "{name}:{}: {} is written twice in one stage", section.line - 1, section.name);
                    stage.edits.push(Edit::Write(section.name.clone(), section.text));
                }
            }
        }
        stages.push(stage.sound(name));
        Self { name: name.to_owned(), stages }
    }

    /// Builds each stage and checks its claims; a failed claim names its line in the case file.
    ///
    /// # Panics
    /// When a claim fails or a law breaks.
    pub fn run(&self) {
        let mut case = Case::new(&self.name);
        for (n, stage) in self.stages.iter().enumerate() {
            for edit in &stage.edits {
                case = match edit {
                    Edit::Host(key, value) => case.host(|plan| plan.set(key, value)),
                    Edit::Write(path, text) => case.file(path, text),
                    Edit::Picture(path, w, h) => case.picture(path, *w, *h),
                    Edit::Remove(path) => case.remove(path),
                    Edit::Link(path, target) => case.link(path, target),
                };
            }
            let stage_name = if n == 0 { self.name.clone() } else { format!("{}@{n}", self.name) };
            if let Some((line, Claim::Fails(code))) = stage.claims.iter().find(|(_, c)| matches!(c, Claim::Fails(_))) {
                let refusal = case.clone().fails();
                self.checked(*line, || refusal.because(code));
                continue;
            }
            let outcome = case.renamed(&stage_name).build();
            for (line, claim) in &stage.claims {
                self.checked(*line, || claim.apply(&outcome));
            }
            case = outcome.then().renamed(&self.name);
        }
    }

    fn checked(&self, line: usize, check: impl FnOnce()) {
        if let Err(failure) = catch_unwind(AssertUnwindSafe(check)) {
            let text = failure
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| failure.downcast_ref::<&str>().map(|s| (*s).to_owned()));
            match text {
                Some(text) => panic!("cases/{}.case:{line}\n{text}", self.name),
                None => resume_unwind(failure),
            }
        }
    }
}
