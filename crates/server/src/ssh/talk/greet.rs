//! What one is told whose key ink does not know.

use russh::Error;
use show::{Columns, Guy, Line, Page, Tone};

use super::Talk;
use super::say::End;
use crate::door::Shut;
use crate::ssh::session::Shown;

impl Talk {
    /// Tells a stranger how to come in.
    pub(super) async fn greet(&self, Shown { keys: shown, old, spent }: &Shown) -> Result<End, Error> {
        tracing::debug!(keys = shown.len(), "a stranger is told how to come in");
        if *old {
            return self.outdated().await;
        }
        if *spent {
            return self.say.no(Shut::Busy).await;
        }
        let join = self.say.gate.join();
        let says = ["hi! we have not met yet".into(), "ink knows no key of this computer".into(), Line::default()];
        let page = Page::default().guy(Guy::Waving, says);
        let keys = shown.iter().map(|key| [Tone::Quiet.say("its key").into(), key.clone().into()]);
        let none = shown
            .is_empty()
            .then(|| [Tone::Quiet.say("it showed no key").into(), "ssh-keygen -t ed25519 makes one".into()]);
        let ways = [
            [Tone::Quiet.say("with an invite").into(), Tone::Strong.say(join.clone()).into()],
            [
                Tone::Quiet.say("with a site already").into(),
                Line::from(join).and(Tone::Quiet.say("  and give its name")),
            ],
        ];
        let rows = Columns(keys.chain(none).chain(ways).collect());
        self.say.aside(&self.say.set(&page.rows(rows))).await.map(|()| End::Failed)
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
