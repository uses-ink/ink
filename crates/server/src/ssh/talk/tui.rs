mod act;
mod done;
mod eyes;
mod file;
mod files;
mod site;
mod view;
mod warn;

use crate::ssh::STOPPING;
use std::sync::Arc;

use model::Place;
use russh::{ChannelMsg, Error};
use show::{Guy, Line, Page, Tone};
use strum::VariantArray as _;
use tokio::time::{Instant, sleep, sleep_until};
use tui::{Did, Key, Keys, Tui};

use super::Talk;
use super::say::End;
use crate::keys::Account;
use crate::press::{Desk, Told};
use act::Pending;
use eyes::Eyes;
use site::Stood;
use view::Items;
use warn::Warn;

/// The pages there are, in the order of their tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::IntoStaticStr, strum::VariantArray)]
#[strum(serialize_all = "lowercase")]
enum Tab {
    Site,
    Files,
    Stats,
    History,
    Keys,
    Invites,
}

/// A writer who moves around in what is theirs. All they see is a page that a command prints too, and all they do is what
/// a command does.
struct Visit<'a> {
    talk: &'a mut Talk,
    desk: &'a Arc<Desk>,
    account: &'a Account,
    tui: Tui,
    tab: Tab,
    /// The folder, or the file, that is open.
    place: Place,
    /// What is looked for among all files; nothing when it is empty.
    sought: String,
    items: Items,
    /// What the last build of all of it said.
    stood: Stood,
    /// What they were asked about.
    pending: Option<Pending>,
    /// Whether the last key changed the site: that is no news to them.
    changed: bool,
}

/// Why a visit ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Bye {
    Left,
    /// They pressed nothing for long.
    Idle,
    /// The server stops.
    Stopped,
    /// They are gone.
    Gone,
}

impl Talk {
    /// How large their terminal is, if one can look around on it.
    pub(super) fn room(&self) -> Option<(u16, u16)> {
        let (wide, high) = Tui::LEAST;
        let terminal = self.say.terminal.filter(|it| !it.few && it.width >= wide && it.height >= high)?;
        Some((terminal.width, terminal.height))
    }

    /// Lets a writer move around in what is theirs; or says how their site stands, where no terminal can show more.
    pub(super) async fn visit(&mut self, desk: &Arc<Desk>, account: &Account) -> Result<End, Error> {
        let Some(room) = self.room() else { return self.status(desk).await };
        let tabs = Tab::VARIANTS.iter().map(Into::into).collect();
        let tui = Tui::new(tabs, room, self.say.colour);
        let (tab, place, items) = (Tab::Site, Place::Root, Items::None);
        let mut visit = Visit {
            talk: self,
            desk,
            account,
            tui,
            tab,
            place,
            sought: String::new(),
            items,
            stood: Stood::Unasked,
            pending: None,
            changed: false,
        };
        visit.talk.say.reply(&Tui::open()).await?;
        let bye = visit.stay().await?;
        self.say.reply(&Tui::close()).await?;
        let site = Line::from(self.site(&desk.handle));
        let says = match bye {
            Bye::Gone => return Ok(End::Done),
            Bye::Left => ["bye!".into(), site, Line::default()],
            Bye::Idle => ["you were away for a while, so".into(), "bye!".into(), site],
            Bye::Stopped => {
                [STOPPING.into(), Tone::Quiet.say("your site stays, and all you sent").into(), Line::default()]
            }
        };
        self.say.page(&Page::default().guy(Guy::Waving, says)).await
    }
}

impl Visit<'_> {
    async fn stay(&mut self) -> Result<Bye, Error> {
        let (mut keys, mut last, mut eyes) = (Keys::default(), Instant::now(), Eyes::Open);
        let mut news = self.desk.news.subscribe();
        let idle = self.talk.pace.idle;
        let mut warn = Warn::of(idle);
        self.open(Tab::Site).await;
        loop {
            let drawn = self.tui.draw();
            if !drawn.is_empty() {
                self.talk.say.reply(&drawn).await?;
            }
            let moves = eyes.stay(last.elapsed());
            tokio::select! {
                came = self.talk.read.wait() => match came {
                    Some(ChannelMsg::Data { data }) => {
                        last = Instant::now();
                        self.tui.hush();
                        for key in warn.answered(keys.read(&data)) {
                            let before = *news.borrow();
                            if self.press(key).await? {
                                return Ok(Bye::Left);
                            }
                            // Their own is shown already. What came with it from another computer is not.
                            if std::mem::take(&mut self.changed) && *news.borrow() <= before + 1 {
                                news.mark_unchanged();
                            }
                        }
                    }
                    Some(ChannelMsg::WindowChange { col_width, row_height, .. }) => {
                        let letters = |count| u16::try_from(count).unwrap_or(u16::MAX);
                        self.tui.resize((letters(col_width), letters(row_height)));
                    }
                    Some(ChannelMsg::Eof | ChannelMsg::Close) | None => return Ok(Bye::Gone),
                    Some(_) => {}
                },
                // Not while they read or answer something: it waits until they are through.
                Ok(()) = news.changed(), if self.tui.rests() => {
                    self.stood.age();
                    self.again().await;
                }
                () = self.talk.stop.cancelled() => return Ok(Bye::Stopped),
                () = sleep_until(last + idle.saturating_sub(warn.before)), if !warn.given => {
                    warn.given = true;
                    self.tui.say(Tone::Strong.say(warn.says));
                }
                () = sleep_until(last + idle) => return Ok(Bye::Idle),
                () = sleep(moves.unwrap_or_default()), if moves.is_some() => {
                    eyes = eyes.moved();
                    self.tui.blink(eyes == Eyes::Shut);
                }
            }
        }
    }

    /// How all of it stands, built once for each state of the folder: a writer's builds are paced.
    async fn stood(&mut self) -> Option<&Told> {
        if matches!(self.stood, Stood::Unasked | Stood::Stale(_)) {
            let told = self.talk.built(self.desk).await;
            self.stood.renew(told);
        }
        self.stood.told()
    }

    /// Does what a key is for; `true` when they leave.
    async fn press(&mut self, key: Key) -> Result<bool, Error> {
        match self.tui.press(key) {
            Did::Nothing => {}
            Did::Tab(tab) => {
                if let Some(tab) = Tab::VARIANTS.get(tab) {
                    self.open(*tab).await;
                }
            }
            Did::Picked => {
                let side = self.side(self.tui.pick());
                self.tui.beside(side);
            }
            Did::Find(text) => {
                self.sought = text;
                self.tui.choose(0);
                self.again().await;
            }
            Did::Act(key) => self.act(key).await?,
            Did::Up => self.up().await,
            Did::Gave(text) => self.gave(&text).await,
            Did::Sure => self.sure().await,
            Did::Dropped => {
                // What they went into was only there for the question.
                if matches!(self.pending.take(), Some(Pending::Add)) {
                    self.tui.back();
                }
                self.again().await;
            }
            Did::Leave => return Ok(true),
        }
        Ok(false)
    }
}
