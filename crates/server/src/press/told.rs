use std::time::Duration;

use model::{Filing, Letters, Sole};
use show::glyph;
use show::{Line, Page, Screen, Tone};
use tokio::sync::mpsc;

use crate::error::Error;
use crate::took::Took;

/// How a build is to be told of.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tell {
    /// In colour.
    pub colour: bool,
    /// With the letters its reader's terminal has.
    pub letters: Letters,
    /// With all there is to say, not only of what is new.
    pub whole: bool,
}

/// What a writer is told about a build.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Told {
    /// What the program that built it said, whole lines.
    pub report: String,
    /// What it came to, a line each.
    pub end: Vec<Line>,
    /// How long it took, where the first of those is the address of what was built.
    pub took: Option<Duration>,
    /// Whether the site is the folder as sent.
    pub live: bool,
    /// Whether something of theirs was deleted since the build before.
    pub lost: bool,
    /// Whether there will be more to tell, of the pictures.
    pub more: bool,
    /// The one file it was about, if it was one.
    pub sole: Option<Sole>,
    /// What became of each file, when the whole site is told of.
    pub files: Filing,
}

impl Told {
    /// Whether the one file it was about is not on the site.
    #[must_use]
    pub fn off(&self) -> bool {
        matches!(self.sole, Some(Sole::Off(_) | Sole::Key(_)))
    }

    /// The text, whole lines.
    #[must_use]
    pub fn draw(&self, screen: &Screen) -> String {
        let ends = self.ends().flat_map(|end| [end.draw(screen), "\n".to_owned()]);
        std::iter::once(self.report.clone()).chain(ends).collect()
    }

    /// The same as a page of its own.
    #[must_use]
    pub fn page(&self) -> Page {
        let page = Page::default().drawn(self.report.trim_end_matches('\n'));
        self.ends().fold(page, Page::line)
    }

    /// [`end`](Self::end) as a command says it, with how long it took.
    fn ends(&self) -> impl Iterator<Item = Line> {
        let mut took = self.took;
        self.end.iter().cloned().map(move |end| match took.take() {
            Some(took) => end.and(Tone::Quiet.say(format!(" in {}", Took(took)))),
            None => end,
        })
    }

    /// That there is no new site, and why.
    pub(super) fn no(why: impl Into<String>) -> Self {
        let end = Line::from(Tone::Bad.sign(glyph::WRONG)).and(" ").and(why.into());
        Self {
            report: String::new(),
            end: vec![end],
            took: None,
            live: false,
            lost: false,
            more: false,
            sole: None,
            files: Filing::default(),
        }
    }

    /// What a writer is told of a failure: enough to act on when it is about their folder.
    pub(super) fn of(error: &Error) -> Self {
        match error {
            Error::Slow { .. } | Error::Crash => {
                Self::no(format!("{error}; your files are kept, so send less at once, or smaller pictures"))
            }
            _ => Self::sorry(),
        }
    }

    /// What they are told when the failure is the server's.
    pub(super) fn sorry() -> Self {
        Self::no("something broke on this side; what you changed is kept")
    }

    /// What they are told when nothing could be built on a disk with no room.
    pub(super) fn full() -> Self {
        Self::no("the server is out of disk space; what you changed is kept, and is on your site once it is built")
    }
}

/// What a writer is told while their site is made: first that it is live or why not, then of their pictures.
#[derive(Debug)]
pub struct Telling {
    from: mpsc::UnboundedReceiver<Told>,
    more: bool,
}

/// Where that is said. Nobody may be there to hear it.
#[derive(Debug)]
pub(super) struct Teller(mpsc::UnboundedSender<Told>);

impl Telling {
    pub(super) fn new() -> (Teller, Self) {
        let (to, from) = mpsc::unbounded_channel();
        (Teller(to), Self { from, more: true })
    }

    /// Whether the site is live, once that is known.
    pub async fn first(&mut self) -> Told {
        self.next().await.unwrap_or_else(|| {
            tracing::error!("a build ended early");
            Told::sorry()
        })
    }

    /// What else there is to tell, until all of it was. It does not wait for what is still done after that.
    pub async fn next(&mut self) -> Option<Told> {
        let told = if self.more { self.from.recv().await } else { None };
        self.more = told.as_ref().is_some_and(|told| told.more);
        told
    }
}

impl Teller {
    pub fn say(&self, told: Told) {
        // Whoever hears nothing of it has stopped waiting.
        let _ = self.0.send(told);
    }
}
