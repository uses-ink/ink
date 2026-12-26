mod answer;

use std::borrow::Cow;

use russh::Error;
use russh::keys::PublicKey;
use show::glyph;
use show::{Columns, Guy, Line, Page, Tone};

pub(super) use answer::Gone;

use super::{End, Talk};
use crate::crowd::Place;
use crate::door::{Door, Standing};
use crate::keys::Account;
use crate::ssh::ask::Verb;
use crate::ssh::typing::{Typed, Typing};
use crate::writers::Invite;

/// Someone being asked: what they type is shown to them and read, a line at a time.
pub(super) struct Asked<'a> {
    pub(super) talk: &'a mut Talk,
    pub(super) door: &'a Door,
    from: Place,
    typing: Typing,
    /// Bytes that came and were not read yet.
    came: bytes::buf::IntoIter<bytes::Bytes>,
}

impl Talk {
    /// Makes a stranger who has proven their key a writer, if they can name one who asked them in.
    pub(super) async fn join(
        &mut self,
        door: &Door,
        key: &PublicKey,
        from: Place,
    ) -> Result<(End, Option<Account>), Error> {
        if self.say.terminal.is_none() {
            let end = self.say.no("signing up needs a terminal: add -t to your ssh command").await?;
            return Ok((end, None));
        }
        let mut asked =
            Asked { talk: self, door, from, typing: Typing::default(), came: bytes::Bytes::new().into_iter() };
        let done = match asked.through(key).await {
            Ok(account) => {
                let stays = asked.stays().await?;
                return Ok((End::Done, stays.then_some(account)));
            }
            Err(Gone::Left) => {
                // They were typing.
                self.say.part("\n").await?;
                let bye = Page::default().guy(Guy::Waving, ["bye!".into(), Line::default(), Line::default()]);
                self.say.page(&bye).await.map(|_| End::Failed)
            }
            Err(Gone::Tried) => {
                tracing::debug!("a sign-up ended: too many wrong answers");
                let text = "that was the last try: type the same command to start over. bye!";
                self.say.page(&Page::default().line(text)).await.map(|_| End::Failed)
            }
            Err(Gone::Shut) => Ok(End::Failed),
            Err(Gone::Lost(error)) => Err(error),
        };
        done.map(|end| (end, None))
    }
}

impl Asked<'_> {
    /// How often one question is asked.
    const TRIES: usize = 6;

    async fn through(&mut self, key: &PublicKey) -> Result<Account, Gone> {
        let door = self.door;
        let domain = self.talk.press.domain().name();
        self.page({
            let hi = Line::from("hi! i'm ").and(Tone::Ink.say("ink"));
            let address = Line::from(Tone::Quiet.say("it will live at ")).and(format!("<name>.{domain}"));
            Page::default().guy(Guy::Waving, [hi, "let's make you a little website".into(), address])
        })
        .await?;
        // One for all names: who goes back to pick another has no more tries at an invite.
        let mut tries = Self::TRIES;
        let (account, writer) = loop {
            let mut left = Self::TRIES;
            let named = self
                .ask(
                    "name",
                    &mut left,
                    |_| None,
                    |text| {
                        let (handle, standing) = door.name(text, key)?;
                        let how = match standing {
                            Standing::Listed => Self::done(" yours on github"),
                            Standing::Unclaimed => Self::done(" free"),
                            Standing::Kept => Tone::Quiet.say("taken").into(),
                        };
                        Ok(((Account { handle, key: key.clone() }, standing), how))
                    },
                )
                .await?;
            let Some((account, standing)) = named else { continue };
            if standing == Standing::Kept {
                if self.pair(&account).await? {
                    return Ok(account);
                }
                continue;
            }
            let last = Line::from("  ")
                .and(Tone::Quiet.say("a name is for good. for another one, press enter with no invite"));
            self.say(&(last.draw(&self.talk.say.screen()) + "\n")).await?;
            let writer = self
                .ask("invite", &mut tries, Self::unfit, |text| {
                    let (invite, from) = door.giver(text)?;
                    let writer = door.enter(&account, &invite)?;
                    let from = from.map_or_else(|| "the host".to_owned(), |from| from.to_string());
                    Ok((writer, Self::done(format!(" from {from}"))))
                })
                .await?;
            if let Some(writer) = writer {
                break (account, writer);
            }
        };
        tracing::info!(handle = %account.handle, from = ?writer.from, "a writer came");
        let gate = &self.talk.say.gate;
        let row = |typed: Line, does: &'static str| [typed, Tone::Quiet.say(does).into()];
        let next = Columns(vec![
            row(gate.whole("./blog/").into(), "send your folder"),
            row(self.talk.say.typed(Verb::Help, &[]), "all you can do"),
        ]);
        let site = Line::from(self.talk.site(&account.handle));
        let says = [site, "it's all yours!".into(), Tone::Quiet.say("your key is your account").into()];
        self.page(Page::default().guy(Guy::Cheering, says).line(Tone::Ink.say("next")).under(next)).await?;
        Ok(account)
    }

    /// That an answer will do, and how.
    fn done(how: impl Into<Cow<'static, str>>) -> Line {
        Line::from(Tone::Good.sign(glyph::DONE)).and(Tone::Good.say(how))
    }

    /// Why a line is no try at an invite, when it holds none.
    fn unfit(line: &str) -> Option<&'static str> {
        let wrong = "a word of that invite is not right: check it, and type it as word-word-word-word";
        let none = "no invite in that line: it is four words";
        Invite::all_in(line).next().is_none().then(|| if Invite::nearly_in(line) { wrong } else { none })
    }

    /// Whether one who is in now wants to look around.
    async fn stays(&mut self) -> Result<bool, Error> {
        if self.talk.room().is_none() {
            return Ok(false);
        }
        let press = Line::from("  press ").and(Tone::Strong.say("enter")).and(" to look around, or ");
        let press = press.and(Tone::Strong.say("q")).and(" to leave");
        self.talk.say.part(&press.draw(&self.talk.say.screen())).await?;
        // What came after the invite was pasted with it, and answers nothing; nor does a line with words on it.
        self.came = bytes::Bytes::new().into_iter();
        let stays = loop {
            match self.key().await {
                Ok(Typed::Line(line)) if line.trim().is_empty() => break true,
                Err(Gone::Lost(error)) => return Err(error),
                Ok(Typed::More('q' | 'Q') | Typed::Leave) | Err(_) => break false,
                Ok(_) => {}
            }
        };
        self.talk.say.part("\n").await?;
        Ok(stays)
    }
}
