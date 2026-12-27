use std::sync::Arc;

use model::{Size, Tells, Why};
use russh::Error;
use show::{Columns, Guy, Line, Page, Tone};
use tokio::task::block_in_place;

use super::Talk;
use super::say::{End, Say};
use crate::front::{Book, State, Tie};
use crate::press::{Desk, Told};
use crate::reads::{Over, Span};
use crate::ssh::ask::Verb;
use crate::writers::Invite;

impl Talk {
    /// Says how the site of a writer stands, with all there is to say of its files, and what else there is to see.
    pub(super) async fn status(&self, desk: &Arc<Desk>) -> Result<End, Error> {
        let (page, live) = self.stands(desk).await;
        let mut asks = Vec::new();
        // Not worth a failure here: `stats` says what is wrong.
        if let Some((count, now)) = self.count(desk) {
            let over = Over { count: &count, span: Span::default(), now };
            if over.all().now > 0 {
                asks.push(Say::ask(Verb::Stats, &[], Self::row(&over)));
            }
        }
        // An empty folder too may have been a mistake.
        if block_in_place(|| desk.inbox.history()).is_ok_and(|steps| !steps.is_empty()) {
            asks.push(Say::ask(Verb::History, &[], "what changed, and how to undo it"));
        }
        if let Some(many) = self.unused(desk).map(|invites| invites.len()).filter(|many| *many > 0) {
            asks.push(Say::ask(Verb::Invites, &[], format!("{many} to give")));
        }
        if let Some(proof) = self.press.proof() {
            let tie = block_in_place(|| proof.fronts.known(&desk.handle)?.tie);
            let does = tie.map_or_else(|| "a domain of your own".to_owned(), |tie| tie.name.shown());
            asks.push(Say::ask(Verb::Domain, &[], does));
        }
        asks.push(Say::ask(Verb::Help, &[], "all you can do"));
        let end = self.say.page(&self.say.asks(page, asks)).await?;
        Ok(if live { end } else { End::Failed })
    }

    /// How it stands, as a page, and whether the site is the folder as sent.
    pub(super) async fn stands(&self, desk: &Arc<Desk>) -> (Page, bool) {
        let told = self.built(desk).await;
        let page = self.greeting(desk, told.as_ref());
        let page = match &told {
            // Its end is what the little guy said, unless there is nothing else.
            Some(told) if told.live || !told.report.is_empty() => page.drawn(told.report.trim_end_matches('\n')),
            Some(told) => told.end.iter().cloned().fold(page, Page::line).gap(),
            None => page.then(self.first_steps()),
        };
        let page = self.domain_lines(desk).into_iter().fold(page, |page, line| page.line(line).gap());
        let page = desk.photos.waiting().into_iter().fold(page, |page, waiting| page.line(waiting).gap());
        (page, told.is_none_or(|told| told.live))
    }

    /// What there is to tell of the whole site as the folder is now; none when the folder is empty.
    pub(super) async fn built(&self, desk: &Arc<Desk>) -> Option<Told> {
        let tell = self.say.telling(Tells::All);
        if block_in_place(|| desk.inbox.held()).files == 0 {
            None
        } else {
            Some(self.press.publish(desk, tell).first().await)
        }
    }

    /// The little guy, and how it stands in a few words.
    pub(super) fn greeting(&self, desk: &Desk, told: Option<&Told>) -> Page {
        let (held, room) = block_in_place(|| (desk.inbox.held(), desk.inbox.room()));
        let holds = format!("{} of {}, {}", Size(held.bytes), Size(room.total_bytes), Self::things(held.files));
        let site = Line::from(self.site(&desk.handle));
        let (guy, first, second) = match told {
            None => (Guy::Asleep, site.and(" is yours"), "nothing is in it yet".into()),
            Some(told) if told.live => (Guy::Writing, site.and(" is live"), Tone::Quiet.say(holds).into()),
            // The line under it says how the site stands.
            Some(told) if told.files.files.first().is_some_and(|file| file.held().is_some()) => {
                (Guy::Stuck, site, Tone::Quiet.say(holds).into())
            }
            Some(_) => (Guy::Stuck, site.and(" is as it was"), Tone::Odd.say("your last change is not on it").into()),
        };
        let hi = Line::from("hi, ").and(Tone::Strong.say(desk.handle.to_string()));
        Page::default().guy(guy, [hi, first, second])
    }

    /// The two ways in that a writer with nothing there is shown first.
    pub(super) fn first_steps(&self) -> Page {
        let gate = &self.say.gate;
        let send = [
            [gate.pipe("# hi", "hi.md").into(), Tone::Quiet.say("say hello").into()],
            [gate.rsync("./blog/").into(), Tone::Quiet.say("send a folder").into()],
        ];
        Page::default().line(Tone::Ink.say("send")).under(Columns(send.into()))
    }

    /// What is to be said of the domains that are asked for and not there, or there and wrong.
    pub(super) fn domain_lines(&self, desk: &Desk) -> Vec<Line> {
        let book = block_in_place(|| self.press.proof()?.fronts.known(&desk.handle));
        let line = |tie: &Tie| {
            let name = tie.name.shown();
            let (stands, says) = match tie.trouble() {
                Some(trouble) => (Tone::Odd.say(format!("{name} {trouble}. ")), " says why"),
                None if tie.state == State::Waiting => {
                    (Tone::Quiet.say(format!("{name} waits for its record. ")), " says which")
                }
                None => return None,
            };
            let ask = Tone::Strong.say(self.say.gate.ssh(&["domain"]));
            Some(Line::from(stands).and(ask).and(Tone::Quiet.say(says)))
        };
        book.iter().flat_map(Book::ties).filter_map(line).collect()
    }

    /// Says a page, or that it is not their fault that there is none.
    pub(super) async fn show(&self, page: Option<Page>) -> Result<End, Error> {
        match page {
            Some(page) => self.say.page(&page).await,
            None => self.say.sorry().await,
        }
    }

    /// Lists the invites a writer has to give.
    pub(super) async fn invites(&self, desk: &Desk) -> Result<End, Error> {
        self.show(self.unused(desk).map(|invites| self.gifts(desk, &invites))).await
    }

    /// The same as a page.
    pub(super) fn gifts(&self, desk: &Desk, invites: &[Invite]) -> Page {
        if invites.is_empty() {
            let more = "whoever runs this server can make more";
            return Page::default()
                .line(Say::head("invites", "you have given all of yours"))
                .line(Tone::Quiet.say(more));
        }
        let head = Say::head("invites", "each lets one friend in, at ").and(Tone::Strong.say(self.joining()));
        let row = |invite: &Invite| [Line::from(invite.to_string())];
        let head = Page::default().line(head);
        let head = if self.grown(desk) {
            let why =
                "none lets anyone in now: too many came by the invite that you came by, or by those of your friends";
            let whom = format!("for a friend, ask {} for one", self.door.host());
            head.line(Tone::Odd.say(why)).line(Tone::Quiet.say(whom)).gap()
        } else {
            head
        };
        head.picks(Columns(invites.iter().map(row).collect()))
    }

    /// Whether a writer's invites are of no use. When that cannot be told they may be, and whoever comes with one hears it.
    fn grown(&self, desk: &Desk) -> bool {
        block_in_place(|| self.door.grown(&desk.handle)).unwrap_or_else(|error| {
            tracing::error!(handle = %desk.handle, error = %Why::of(&error), "whether invites let anyone in is not known");
            false
        })
    }

    /// What one sends a friend with it.
    pub(super) fn gift(&self, invite: &Invite) -> [String; 2] {
        [self.joining(), format!("invite: {invite}")]
    }

    /// Where one who was given an invite reads how to use it.
    fn joining(&self) -> String {
        home::Home::joining(self.press.domain()).to_string()
    }

    /// What else there is to see at once: how to send more, and what changed.
    pub(super) fn around(&self, desk: &Desk) -> [Option<Page>; 2] {
        // Its own tab says what is wrong when it cannot be read.
        let steps = block_in_place(|| desk.inbox.history()).unwrap_or_default();
        // One with an empty folder has been told how to send already.
        let send = (block_in_place(|| desk.inbox.held()).files > 0).then(|| self.send());
        // What changed has a tab of its own, so it is what may end under the edge of a small screen.
        [send, self.latest(&steps)]
    }

    pub(super) fn unused(&self, desk: &Desk) -> Option<Vec<Invite>> {
        let unused = block_in_place(|| self.door.writers().unused(&desk.handle));
        unused
            .map_err(
                |error| tracing::error!(handle = %desk.handle, error = %Why::of(&error), "invites could not be read"),
            )
            .ok()
    }

    fn things(count: usize) -> String {
        if count == 1 { "1 file".to_owned() } else { format!("{count} files and folders") }
    }
}
