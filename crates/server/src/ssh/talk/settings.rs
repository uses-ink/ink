use model::{Either, Every, Key, Look, Place, Special};
use russh::Error;
use show::{Columns, Line, Page, Tone, Words};
use strum::VariantArray as _;
use tokio::task::block_in_place;

use super::Talk;
use super::say::{End, Say};
use crate::press::Desk;
use crate::ssh::ask::Verb;

impl Talk {
    /// Says where the settings of a site are written, for there is no command that sets one.
    pub(super) async fn settings(&self, desk: &Desk) -> Result<End, Error> {
        let gate = &self.say.gate;
        let file = Special::Settings.to_string();
        let written = block_in_place(|| desk.inbox.find(&Place::At(Special::Settings.path()))).is_ok();
        let row = |typed: Line, does: &'static str| [typed, Tone::Quiet.say(does).into()];
        let how = if written {
            // What is there is kept: it is changed, and sent back.
            vec![
                row(self.say.typed(Verb::Read, &[&file]), "what yours says"),
                row(gate.scp(&file).into(), "send it back, changed"),
            ]
        } else {
            let setting = format!("{} = \"{}\"", Key::Look, Look::Crayon);
            vec![row(gate.pipe(&setting, &file).into(), "write one")]
        };
        let docs = self.press.docs();
        // Where the host turned domains on, theirs is asked for over ssh and not written in the file.
        let domain = self
            .press
            .proof()
            .map(|_| self.say.typed(Verb::Domain, &[]).and(Tone::Quiet.say("  a domain of your own")));
        let page = Page::default()
            .line(Say::head("settings", format!("set in {file}, a file you send like any other")))
            .under(Columns(how))
            .line(format!("{}: {}", Key::Look, Either(Look::VARIANTS)))
            .line(Tone::Quiet.say(format!("{file} takes {}", Every(Key::SITE))))
            .gap();
        let page = domain.into_iter().fold(page, Page::line).line(Words::from(docs.to_string()).to(docs));
        self.say.page(&page).await
    }
}
