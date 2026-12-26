use std::borrow::Cow;
use std::fmt::Display;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use disk::Tally;
use model::Sole;
use model::{Gate, Letters};
use russh::server::Msg;
use russh::{ChannelWriteHalf, Error};
use show::glyph;
use show::{Columns, Line, Page, Screen, Tone};
use tokio::io::AsyncWrite;
use tokio::time::timeout;
use tokio_io_timeout::TimeoutWriter;

use crate::error::SORRY;
use crate::press::{Desk, Press, Tell, Telling, Told};
use crate::ssh::ask::Verb;
use crate::ssh::session::line::Terminal;

/// The side of a channel that talks.
///
/// Words for people are coloured wherever they go, for ssh does not say whether a terminal shows them; a client that sends
/// `NO_COLOR` gets none. What a program may read, such as a list of names, is plain.
pub(super) struct Say {
    pub(super) write: ChannelWriteHalf<Msg>,
    /// How wide the terminal is that shows it as it is, which wants a carriage return on each line.
    pub(super) terminal: Option<Terminal>,
    pub(super) colour: bool,
    /// How long the other side may take to listen.
    pub(super) idle: Duration,
    /// How the server is reached.
    pub(super) gate: Arc<Gate>,
    /// Whether someone typed what this answers: then all that is said is set as pages are. What a program shows among its own
    /// lines begins where theirs do.
    pub(super) typed: bool,
    /// Whether the last thing said was a page, which ends in a blank line.
    pub(super) paged: AtomicBool,
}

/// Whether what was asked is done.
#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::IntoStaticStr)]
#[strum(serialize_all = "lowercase")]
pub(super) enum End {
    Done,
    Failed,
    /// Done, but the one file it was about is not on the site.
    Off,
    /// Failed, with the code the program at the other end puts in words.
    #[strum(serialize = "failed")]
    Code(u32),
}

impl End {
    /// It for an upload: nothing else was asked for, so whoever writes a script hears that it is not on the site.
    pub(super) fn upload(self) -> Self {
        if let Self::Off = self { Self::Failed } else { self }
    }
}

impl Say {
    fn letters(&self) -> Letters {
        if self.terminal.is_some_and(|terminal| terminal.few) { Letters::Few } else { Letters::All }
    }

    /// How a build is to be told of here: with all there is to say when `whole`.
    pub(super) fn telling(&self, whole: bool) -> Tell {
        Tell { colour: self.colour, letters: self.letters(), whole }
    }

    /// What words for people are drawn on.
    pub(super) fn screen(&self) -> Screen {
        let Some(terminal) = self.terminal else { return Screen::wide(self.colour) };
        let screen = Screen::new(self.colour, terminal.width.into());
        if self.letters() == Letters::Few { screen.with_few() } else { screen }
    }

    /// What is typed here for these words, its beginning in the background: the words are what is new.
    pub(super) fn typed(&self, verb: impl Into<Option<Verb>>, words: &[&str]) -> Line {
        let line = Line::from(Tone::Quiet.say(self.gate.ssh(&[])));
        let line = verb.into().iter().fold(line, |line, verb| line.and(" ").and(Tone::Strong.say(verb.to_string())));
        words.iter().fold(line, |line, word| line.and(" ").and((*word).to_owned()))
    }

    /// Adds what can be asked, a word a row and what it does: how one asks is said once, above them.
    pub(super) fn asks(&self, page: Page, rows: Vec<[Line; 2]>) -> Page {
        let how = Self::head("ask", format!("{} ", self.gate.ssh(&[]))).and(Tone::Quiet.sign(glyph::MORE));
        page.line(how).under(Columns(rows))
    }

    /// The first line of what is about one thing: its name, and a few words beside it.
    pub(super) fn head(name: impl Into<Cow<'static, str>>, about: impl Into<Cow<'static, str>>) -> Line {
        Line::from(Tone::Ink.say(name)).and("  ").and(Tone::Quiet.say(about))
    }

    /// That something is done.
    pub(super) fn done(line: Line) -> Line {
        Line::from(Tone::Good.sign(glyph::DONE)).and(" ").then(line)
    }

    /// That something is not.
    pub(super) fn cross(why: impl Display) -> Line {
        Line::from(Tone::Bad.sign(glyph::WRONG)).and(" ").and(why.to_string())
    }

    /// A row of them.
    pub(super) fn ask(verb: Verb, words: &[&str], does: impl Into<Line>) -> [Line; 2] {
        let line = Line::from(Tone::Strong.say(verb.to_string()));
        [words.iter().fold(line, |line, word| line.and(" ").and((*word).to_owned())), does.into()]
    }

    /// Builds what is at a desk, and says what came of it, then what came of its pictures.
    pub(super) async fn publish(&self, press: &Arc<Press>, desk: &Arc<Desk>) -> Result<End, Error> {
        self.published(press, desk).await.map(|(end, _)| end)
    }

    /// [`publish`](Self::publish), and what became of the one file that was sent.
    pub(super) async fn published(&self, press: &Arc<Press>, desk: &Arc<Desk>) -> Result<(End, Option<Sole>), Error> {
        let mut telling = press.publish(desk, self.telling(false));
        let first = telling.first().await;
        let sole = first.sole.clone();
        let end = self.outcome(first).await?;
        while let Some(told) = telling.next().await {
            self.tell(&told).await?;
        }
        Ok((end, sole))
    }

    /// Says whether the site is live, and does not wait for the pictures.
    pub(super) async fn live(&self, telling: &mut Telling) -> Result<End, Error> {
        let told = telling.first().await;
        self.outcome(told).await
    }

    async fn outcome(&self, told: Told) -> Result<End, Error> {
        self.tell(&told).await?;
        if told.lost {
            self.note(self.typed(Verb::Undo, &[]).and(Tone::Quiet.say("  brings back what is gone"))).await?;
        }
        Ok(match told {
            told if !told.live => End::Failed,
            told if told.off() => End::Off,
            _ => End::Done,
        })
    }

    async fn tell(&self, told: &Told) -> Result<(), Error> {
        let text = if self.typed { self.set(&told.page()) } else { told.draw(&self.screen()) };
        self.aside(&text).await
    }

    /// Says what there is to say about an upload, before its report.
    pub(super) async fn tally(&self, tally: &Tally<impl Display>) -> Result<(), Error> {
        let notes = tally.to_string();
        if notes.is_empty() { Ok(()) } else { self.aside(&notes).await }
    }

    /// Says what someone reads in peace.
    pub(super) async fn page(&self, page: &Page) -> Result<End, Error> {
        self.reply(&self.set(page)).await.map(|()| End::Done)
    }

    /// A page as it is said here: with a blank line above it, unless there is one from the page before.
    pub(super) fn set(&self, page: &Page) -> String {
        let gap = if self.paged.swap(true, Ordering::Relaxed) { "" } else { "\n" };
        gap.to_owned() + &page.draw(&self.screen())
    }

    /// Says something that is part of a line, as one does who asks and hears.
    pub(super) async fn part(&self, text: &str) -> Result<(), Error> {
        self.paged.store(false, Ordering::Relaxed);
        self.reply(text).await
    }

    /// Says one thing beside the reply.
    pub(super) async fn note(&self, line: impl Into<Line>) -> Result<(), Error> {
        let line = line.into();
        let text = if self.typed { self.set(&Page::default().line(line)) } else { line.draw(&self.screen()) + "\n" };
        self.aside(&text).await
    }

    /// Says why something is not done.
    pub(super) async fn no(&self, why: impl Display) -> Result<End, Error> {
        self.note(Self::cross(why)).await.map(|()| End::Failed)
    }

    /// Says that it is not their fault.
    pub(super) async fn sorry(&self) -> Result<End, Error> {
        self.no(SORRY).await
    }

    pub(super) async fn reply(&self, text: &str) -> Result<(), Error> {
        self.heard(self.write.data_bytes(self.lines(text))).await
    }

    pub(super) async fn aside(&self, text: &str) -> Result<(), Error> {
        self.heard(self.write.extended_data_bytes(1, self.lines(text))).await
    }

    /// Everything after this is bytes for a program.
    pub(super) fn stream(&self) -> Pin<Box<dyn AsyncWrite + Send>> {
        let mut to = TimeoutWriter::new(self.write.make_writer());
        to.set_timeout(Some(self.idle));
        Box::pin(to)
    }

    /// Gives up on someone who has stopped listening: the connection counts as alive as long as it answers.
    async fn heard(&self, said: impl Future<Output = Result<(), Error>>) -> Result<(), Error> {
        timeout(self.idle, said).await?
    }

    fn lines(&self, text: &str) -> String {
        if self.terminal.is_some() { text.replace('\n', "\r\n") } else { text.to_owned() }
    }

    /// Says how it went before closing: scp takes a close without it for a failure.
    pub(super) async fn end(&self, end: End) -> Result<(), Error> {
        let code = match end {
            End::Done | End::Off => 0,
            End::Failed => 1,
            End::Code(code) => code,
        };
        let end = async {
            self.write.exit_status(code).await?;
            self.write.eof().await?;
            self.write.close().await
        };
        self.heard(end).await
    }
}
