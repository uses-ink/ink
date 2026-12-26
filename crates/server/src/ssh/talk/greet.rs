//! What one is told whose key ink does not know.

use russh::Error;
use show::{Columns, Guy, Line, Page, Tone};

use super::Talk;
use super::say::End;
use crate::door::Shut;
use crate::ssh::session::{Shown, Unsigned};

impl Talk {
    /// Tells one whose key could not be used to try it again, and one whose key ink knows what to do who cannot.
    async fn unsigned(&self, unsigned: Unsigned) -> Result<End, Error> {
        let row = |does: Line| [Line::default(), does];
        let again = row(Tone::Strong.say("type its passphrase, or touch it, and try again").into());
        let (says, rows) = match unsigned {
            Unsigned::New => {
                (["hi! we have not met yet", "this computer has a key, but could not use it"], vec![again])
            }
            // Not by name: nobody has shown that the key is theirs.
            Unsigned::Known => {
                let forgot = Tone::Quiet.say("forgot it? add this computer anew from one you use ink from:");
                let page = home::Home::computers(self.press.domain()).to_string();
                let rows = vec![again, row(forgot.into()), row(Tone::Ink.say(page).into())];
                (["this computer's key is known here,", "but it could not be used"], rows)
            }
        };
        self.turned_away(says, rows).await
    }

    /// Tells a stranger how to come in.
    pub(super) async fn greet(&self, Shown { keys: shown, old, spent, unsigned }: &Shown) -> Result<End, Error> {
        tracing::debug!(keys = shown.len(), "a stranger is told how to come in");
        if *old {
            return self.outdated().await;
        }
        if *spent {
            return self.say.no(Shut::Busy).await;
        }
        if let Some(unsigned) = *unsigned {
            return self.unsigned(unsigned).await;
        }
        let join = self.say.gate.join();
        let row = |about: &'static str, typed: Line| [Tone::Quiet.say(about).into(), typed];
        let keys = shown.iter().map(|key| row("its key", key.clone().into()));
        let returning =
            row("with a site already", Line::from(join.clone()).and(Tone::Quiet.say("  and give its name")));
        let ways: Vec<[Line; 2]> = if shown.is_empty() {
            // The line they typed cannot do better until there is a key.
            vec![
                row("make a key", Tone::Strong.say("ssh-keygen -t ed25519").into()),
                row("", Tone::Quiet.say("press enter at every question").into()),
                row("then this again", Tone::Strong.say(join).into()),
                returning,
            ]
        } else {
            vec![row("with an invite", Tone::Strong.say(join).into()), returning]
        };
        let says = ["hi! we have not met yet", "ink does not know this computer's key"];
        self.turned_away(says, keys.chain(ways).collect()).await
    }

    /// The page for one who is not let in: why, and what to do.
    async fn turned_away(&self, says: [&'static str; 2], rows: Vec<[Line; 2]>) -> Result<End, Error> {
        let [first, second] = says.map(Line::from);
        let says = [first, second, Line::default()];
        let page = Page::default().guy(Guy::Waving, says).rows(Columns(rows));
        self.say.aside(&self.say.set(&page)).await.map(|()| End::Failed)
    }

    /// Tells one whose client signs in a way that is no proof any more what will do instead.
    async fn outdated(&self) -> Result<End, Error> {
        let says = [
            "the ssh on this computer is too old".into(),
            "it signs with SHA-1, which can be forged".into(),
            Line::default(),
        ];
        let row = |about: &'static str, does: &'static str| [Tone::Quiet.say(about).into(), Line::from(does)];
        let rows = Columns(vec![
            row("update it", "OpenSSH 7.2 or later will do, with the key you have"),
            row("or make a new key", "ssh-keygen -t ed25519"),
        ]);
        let page = Page::default().guy(Guy::Sorry, says);
        self.say.aside(&self.say.set(&page.rows(rows))).await.map(|()| End::Failed)
    }
}
