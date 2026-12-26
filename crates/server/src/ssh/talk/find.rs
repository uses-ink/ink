use std::borrow::Cow;
use std::cell::RefCell;
use std::cmp::Reverse;
use std::collections::BTreeSet;
use std::io::{BufRead as _, BufReader, Read as _};

use disk::Found as There;
use exn::ResultExt as _;
use model::{Path, Plain, Titled, Visible};
use russh::Error;
use show::{Columns, Line, Page, Tone};
use site::{Found, Hit, Library, Limits, Passage, Query, Stint};
use tokio::task::block_in_place;

use super::Talk;
use super::say::{End, Say};
use crate::press::Desk;

/// All that is in a writer's folder, to be searched: what they sent last goes first.
struct Folder<'a> {
    desk: &'a Desk,
    files: Vec<(Path, Titled)>,
    /// Texts that are too long to be looked at.
    long: RefCell<BTreeSet<Path>>,
}

impl<'a> Folder<'a> {
    fn of(desk: &'a Desk) -> exn::Result<Self, disk::Error> {
        let mut files: Vec<(Path, There)> = desk.inbox.all()?.into_iter().filter(|(_, there)| !there.folder).collect();
        files.sort_by_key(|(_, there)| Reverse(there.changed));
        let titled = |path: &Path| Titled { title: path.to_string(), date: None, lang: None };
        let files = files.into_iter().map(|(path, _)| (titled(&path), path)).map(|(titled, path)| (path, titled));
        Ok(Self { desk, files: files.collect(), long: RefCell::default() })
    }

    /// The text of a file under its name; the name alone when it is no text, too long, or gone since.
    fn text(&self, path: &Path) -> exn::Result<String, disk::Error> {
        let named = |text: &str| format!("{path}\n\n{text}");
        let file = match self.desk.inbox.read(path) {
            Ok(file) => file,
            Err(error) if matches!(*error, disk::Error::Missing { .. }) => return Ok(named("")),
            Err(error) => return Err(error),
        };
        let failed = || disk::Error::Read { path: path.as_str().into() };
        let most = u64::try_from(Limits::HOSTED.text).unwrap_or(u64::MAX);
        let mut file = BufReader::new(file.take(most.saturating_add(1)));
        // A picture shows at its start that it is no text, and need not be read whole.
        let start = std::str::from_utf8(file.fill_buf().or_raise(failed)?);
        if start.is_err_and(|error| error.error_len().is_some()) {
            return Ok(named(""));
        }
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).or_raise(failed)?;
        if bytes.len() > Limits::HOSTED.text {
            self.long.borrow_mut().insert(path.clone());
            return Ok(named(""));
        }
        Ok(named(std::str::from_utf8(&bytes).unwrap_or_default()))
    }
}

impl Library for Folder<'_> {
    type Key = Path;
    type Error = exn::Exn<disk::Error>;

    fn pages(&self) -> impl Iterator<Item = (&Path, &Titled)> {
        self.files.iter().map(|(path, titled)| (path, titled))
    }

    fn plain(&self, path: &Path, stint: &Stint<'_>) -> Result<Option<Cow<'_, str>>, Self::Error> {
        Ok(stint.made(&self.text(path)?, Plain::of).map(Into::into))
    }

    fn typed(&self, path: &Path, _: &Stint<'_>) -> Result<Option<Cow<'_, str>>, Self::Error> {
        self.text(path).map(|text| Some(text.into()))
    }
}

impl Talk {
    /// The most files that are named: with what is said around them, a small terminal shows them all.
    const FOUND: usize = 15;

    /// Says which files of the folder have all of these words, and where.
    pub(super) async fn search(&self, desk: &Desk, words: &str) -> Result<End, Error> {
        if !self.press.web().searches() {
            return self.say.no("nothing is searched on this server").await;
        }
        let query = Query::of(words);
        let Some(go) = self.press.web().turn(&desk.handle).await else {
            return self.say.no("too many searches at once: try again in a few seconds").await;
        };
        let folder = match block_in_place(|| Folder::of(desk)) {
            Ok(folder) => folder,
            Err(error) => {
                drop(go);
                return self.refused(&error).await;
            }
        };
        let found = block_in_place(|| query.find(&folder, |step| go.more(step)));
        drop(go);
        let found = match found {
            Ok(found) => found,
            Err(error) => return self.refused(&error).await,
        };
        let mut left = Vec::new();
        if let Some((looked, all)) = found.part {
            left.push(format!("only the newest {looked} of {all} files were looked at"));
        }
        let long: Vec<String> = folder.long.borrow().iter().map(|path| Visible::line(path.as_str())).collect();
        if !long.is_empty() {
            let limit = model::Size(u64::try_from(Limits::HOSTED.text).unwrap_or(u64::MAX));
            left.push(format!("only by name, as they are over {limit}: {}", long.join(", ")));
        }
        let sought = Visible::line(query.typed());
        if found.count == 0 {
            let end = self.say.no(format!("{sought}: none of your files has it")).await?;
            for left in left {
                self.say.note(Tone::Quiet.say(left)).await?;
            }
            return Ok(end);
        }
        let page = Page::default().line(Say::head("find", Self::counted(&sought, &found))).gap();
        let rows = found.hits.iter().take(Self::FOUND).map(Self::place);
        let page = page.rows(Columns(rows.collect()));
        let more = found.count.saturating_sub(Self::FOUND);
        let more = (more > 0).then(|| format!("and {more} more: add a word"));
        self.say.page(&more.into_iter().chain(left).fold(page, |page, line| page.line(Tone::Quiet.say(line)))).await
    }

    fn counted(sought: &str, found: &Found<'_, Path>) -> String {
        let files = if found.count == 1 { "file" } else { "files" };
        let inside = if found.inside { ", only inside longer words" } else { "" };
        format!("{sought}: {} {files}{inside}", found.count)
    }

    /// A file, the line that has the words, and what it says there.
    fn place(hit: &Hit<'_, Path>) -> [Line; 3] {
        let name = Line::from(Visible::line(hit.page.as_str()));
        let Some(Passage { parts, cut: (before, after), line, .. }) = &hit.passage else {
            return [name, Line::default(), Line::default()];
        };
        let shown = |text: &str| Visible::line(&text.replace(char::is_whitespace, " "));
        let said = if *before { Line::from("\u{2026} ") } else { Line::default() };
        let said = parts.iter().fold(said, |said, (found, text)| {
            if *found { said.and(Tone::Strong.say(shown(text))) } else { said.and(shown(text)) }
        });
        let said = if *after { said.and(" \u{2026}") } else { said };
        [name, Tone::Quiet.say(format!("line {line}")).into(), said]
    }
}
