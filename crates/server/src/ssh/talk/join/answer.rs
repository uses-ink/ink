use model::Why;
use russh::{ChannelMsg, Error};
use show::glyph;
use show::{Line, Tone};
use tokio::task::block_in_place;
use tokio::time::timeout;

use super::Asked;
use crate::door::Shut;
use crate::ssh::typing::Typed;

/// Why no answer came.
pub(in crate::ssh::talk) enum Gone {
    /// They left, or did not answer.
    Left,
    /// What they said will not do, and they were told why.
    Shut,
    /// None of many answers would do.
    Tried,
    Lost(Error),
}

impl From<Error> for Gone {
    fn from(error: Error) -> Self {
        Self::Lost(error)
    }
}

impl Asked<'_> {
    /// Asks until an answer will do, and gives what `read` makes of it; none when they press enter alone. A line that
    /// is `unfit` to be one is told why and costs no try.
    pub(super) async fn ask<T>(
        &mut self,
        what: &str,
        tries: &mut usize,
        unfit: fn(&str) -> Option<&'static str>,
        read: impl Fn(&str) -> Result<(T, Line), Shut>,
    ) -> Result<Option<T>, Gone> {
        let screen = self.talk.say.screen();
        let mark = Line::from(Tone::Ink.sign(glyph::PICK)).draw(&screen);
        while let Some(left) = tries.checked_sub(1) {
            self.say(&format!("  {what:<8} {mark} ")).await?;
            let line = self.line().await?;
            let line = line.trim();
            if line.is_empty() {
                self.say("\n").await?;
                // One with more behind it came with that in a paste, and is passed over.
                if self.waiting() {
                    continue;
                }
                return Ok(None);
            }
            if let Some(why) = unfit(line) {
                let why = Line::from("  ").and(Tone::Quiet.say(why));
                self.say(&format!("\n{}\n", why.draw(&screen))).await?;
                continue;
            }
            *tries = left;
            match block_in_place(|| self.door.hear(self.from).and_then(|()| read(line))) {
                Ok((answer, how)) => {
                    let how = Line::from("  ").then(how);
                    self.say(&(how.draw(&screen) + "\n")).await?;
                    return Ok(Some(answer));
                }
                Err(shut) => {
                    if let Shut::Broken(error) = &shut {
                        tracing::error!(error = %Why::of(error), "a sign-up failed");
                    }
                    let why = Line::from("  ").and(Tone::Bad.sign(glyph::WRONG)).and(" ").and(shut.to_string());
                    self.say(&format!("\n{}\n", why.draw(&screen))).await?;
                    if !shut.again() {
                        return Err(Gone::Shut);
                    }
                }
            }
        }
        Err(Gone::Tried)
    }

    /// Whether more has come in than was read, the end of the last line aside.
    fn waiting(&self) -> bool {
        !matches!(&self.came.get_ref()[..], [] | [b'\n'])
    }

    /// The next line they type.
    pub(in crate::ssh::talk) async fn line(&mut self) -> Result<String, Gone> {
        loop {
            let shown = match self.key().await? {
                Typed::Nothing => continue,
                Typed::More(more) => more.to_string(),
                // Back, a blank over it, and back again.
                Typed::Less(count) => "\u{8} \u{8}".repeat(count),
                Typed::Line(line) => return Ok(line),
                Typed::Leave => return Err(Gone::Left),
            };
            self.talk.say.reply(&shown).await?;
        }
    }

    /// What the next byte they type comes to, which is not shown to them.
    pub(super) async fn key(&mut self) -> Result<Typed, Gone> {
        loop {
            if let Some(byte) = self.came.next() {
                return Ok(self.typing.press(byte));
            }
            match timeout(self.talk.pace.idle, self.talk.read.wait()).await.unwrap_or_default() {
                Some(ChannelMsg::Data { data: typed }) => self.came = typed.into_iter(),
                Some(ChannelMsg::Eof | ChannelMsg::Close) | None => return Err(Gone::Left),
                Some(_) => {}
            }
        }
    }

    pub(in crate::ssh::talk) async fn say(&self, text: &str) -> Result<(), Gone> {
        Ok(self.talk.say.part(text).await?)
    }
}
