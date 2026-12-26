use show::{Guy, Line, Page, Tone};

use super::join::{Asked, Gone};
use super::say::Say;
use crate::keys::Account;
use crate::ssh::ask::{Act, Verb};

impl Asked<'_> {
    /// Waits for the writer someone says they are to let this key in, from a computer that is in; `false` when they
    /// would rather have another name.
    pub(super) async fn pair(&mut self, account: &Account) -> Result<bool, Gone> {
        let handle = account.handle.clone();
        let Some(mut wait) = self.door.wait(account.clone()) else {
            tracing::error!("no words could be made");
            self.talk.say.sorry().await?;
            return Err(Gone::Shut);
        };
        let command = self.talk.say.gate.ssh(&[&Verb::Keys.to_string(), &Act::Add.to_string(), &wait.code.to_string()]);
        self.page({
            let taken = Line::from(Tone::Ink.say(handle.to_string())).and(" is someone's already. is that you?");
            let how = "then keep this open, and type this on a computer you use ink from already:".into();
            Page::default()
                .guy(Guy::Glad, [taken, how, Line::default()])
                .line(Line::from("  ").and(Tone::Strong.say(command)))
                .gap()
                .line("not you? press enter to pick another name.")
                .line(Tone::Quiet.say(format!("none of your computers left? write to {}.", self.door.host())))
        })
        .await?;
        tokio::select! {
            told = &mut wait.told => {
                if told.is_err() {
                    self.page(Page::default().line(Tone::Bad.say("that did not work: the other computer says why"))).await?;
                    return Err(Gone::Shut);
                }
                let next = self.talk.say.typed(None, &[]).and(Tone::Quiet.say("  all of it, to move around in"));
                self.page(Page::default().line(Say::done("this computer is in too".into())).gap().line(next)).await?;
                Ok(true)
            }
            line = self.line() => {
                line?;
                self.say("\n").await?;
                Ok(false)
            }
        }
    }

    pub(super) async fn page(&self, page: Page) -> Result<(), Gone> {
        self.talk.say.page(&page).await?;
        Ok(())
    }
}
