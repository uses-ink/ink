use model::{Front, Handle, Why};
use russh::Error;
use show::{Guy, Line, Page, Tone};
use tokio::task::block_in_place;

use super::Talk;
use super::say::{End, Say};
use crate::door::Shut;
use crate::keys::Account;
use crate::press::Desk;
use crate::ssh::ask::Verb;

impl Talk {
    /// Deletes a writer who asks for it by their own name, and says what that means to one who gave none.
    pub(super) async fn leave(&mut self, desk: &Desk, account: &Account, who: Option<Handle>) -> Result<End, Error> {
        let handle = &desk.handle;
        if who.as_ref() != Some(handle) {
            let sure = self.say.gate.ssh(&[&Verb::Leave.to_string(), handle.as_str()]);
            let page = Page::default();
            let page = match &who {
                Some(who) => page.line(Say::cross(format!("{who} is not your name"))).gap(),
                None => page,
            };
            let copy = Tone::Strong.say(self.say.gate.fetch("./copy"));
            let page = page
                .guy(
                    Guy::Sorry,
                    [
                        Tone::Bad.say("leaving deletes everything, for good").into(),
                        "your site, all you sent, your invites and your keys".into(),
                        Tone::Quiet.say(format!("nobody else ever gets the name {handle}")).into(),
                    ],
                )
                .line(Line::from("a copy first:     ").and(copy))
                .line(Line::from("if you are sure:  ").and(Tone::Strong.say(sure)));
            let page = self.say.set(&page);
            // Another's name is a mistake; none is a question.
            return if who.is_none() {
                self.say.reply(&page).await.map(|()| End::Done)
            } else {
                self.say.aside(&page).await.map(|()| End::Failed)
            };
        }
        // It goes with them, so what it was is read first.
        let name = block_in_place(|| self.press.proof()?.fronts.known(handle)?.tie).map(|tie| tie.name);
        let done = self.press.leave(desk, account).await;
        self.left(handle, done, name).await
    }

    /// Tells them whether they are gone.
    pub(super) async fn left(
        &self,
        handle: &Handle,
        done: exn::Result<bool, crate::Error>,
        name: Option<Front>,
    ) -> Result<End, Error> {
        match done {
            Ok(true) => {
                tracing::info!(%handle, "a writer left");
                let says = ["all of it is gone".into(), "thank you for writing here".into(), "bye!".into()];
                let page = Page::default().guy(Guy::Waving, says);
                let page = match name {
                    Some(name) => page.line(format!("now delete the records of {}", name.shown())),
                    None => page,
                };
                self.say.page(&page).await
            }
            Ok(false) => self.say.no("a push of yours is still coming in: try again once it is done").await,
            Err(error) if matches!(*error, crate::Error::Stranger | crate::Error::Closed { .. }) => {
                self.say.no(Shut::from(error)).await
            }
            Err(error) if crate::Error::changing(&error) => self.say.no(disk::Error::Changing).await,
            Err(error) => {
                tracing::error!(%handle, error = %Why::of(&error), "a writer could not be deleted");
                self.say.no("something broke on this side, and not all is deleted: try again").await
            }
        }
    }
}
