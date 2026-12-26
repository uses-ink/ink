use russh::Error;
use show::{Columns, Page, Tone, Words, glyph};

use super::Talk;
use super::say::{End, Say};
use crate::ssh::ask::Verb;

impl Talk {
    /// Says what can be asked, each as it is typed, in the groups of the docs.
    pub(super) async fn help(&self) -> Result<End, Error> {
        self.say.page(&self.words()).await
    }

    /// All that can be typed, wherever one is.
    pub(super) fn words(&self) -> Page {
        let gate = &self.say.gate;
        let row = |typed: String, does: &'static str| [typed.into(), Tone::Quiet.say(does).into()];
        let ask = |verb, words: &[&'static str], does: &'static str| Say::ask(verb, words, Tone::Quiet.say(does));
        let mut site = vec![
            ask(Verb::Status, &[], "how it stands"),
            ask(Verb::List, &[], "what is in your folder"),
            ask(Verb::Read, &["post.md"], "what is in a file"),
            ask(Verb::Move, &["a.md", "b.md"], "another name for a file or folder"),
            ask(Verb::Remove, &["post.md"], "delete a file or folder"),
            ask(Verb::Settings, &[], "how to change how it looks"),
        ];
        site.extend(self.press.proof().map(|_| ask(Verb::Domain, &[], "a domain of your own")));
        let care = vec![
            ask(Verb::Undo, &[], "back to before the last change"),
            ask(Verb::History, &[], "the changes you can undo"),
            ask(Verb::Keys, &[], "the computers that may come in"),
            ask(Verb::Invites, &[], "to give to friends"),
            ask(Verb::Leave, &[], "how to delete everything"),
        ];
        let readers = vec![ask(Verb::Stats, &[], "how often you are read")];
        let docs = self.press.docs();
        let docs = Words::from(docs.to_string()).to(docs);
        let help = Columns(vec![
            [docs.into(), Tone::Quiet.say("how it all works").into()],
            row(gate.ssh(&[]), "all of it, to move around in"),
            row(format!("TERM=dumb {}", gate.ssh(&[])), "how it stands, in plain lines"),
            row("SetEnv NO_COLOR=1".into(), "in ~/.ssh/config: no colours"),
        ]);
        let how = Say::head("your site", format!("{} ", gate.ssh(&[]))).and(Tone::Quiet.sign(glyph::MORE));
        let page = Page::default().line(how).under(Columns(site));
        let page = page.line(Tone::Ink.say("look after it")).under(Columns(care));
        let page = page.line(Tone::Ink.say("your readers")).under(Columns(readers));
        let page = page.line(Tone::Ink.say("help")).under(help);
        // At the end, which is what stays on a small screen.
        Page::default().beside(page, self.sending())
    }

    /// The one way to send that is told where the others are not looked for.
    pub(super) fn send(&self) -> Page {
        let how = Columns(vec![[
            self.say.gate.mirror("./blog/").into(),
            Tone::Quiet.say("your whole site: all else goes").into(),
        ]]);
        Page::default().line(Tone::Ink.say("send")).under(how)
    }

    /// Every way to send something.
    pub(super) fn sending(&self) -> Page {
        let gate = &self.say.gate;
        let row = |typed: String, does: &'static str| [typed.into(), Tone::Quiet.say(does).into()];
        let send = Columns(vec![
            row(gate.mirror("./blog/"), "your whole site: all else goes"),
            row(gate.scp("post.md"), "one more file"),
            row(gate.pipe("# hi", "hi.md"), "a file out of a pipe"),
            row(gate.push(), "a commit"),
            row(gate.sftp(), "by hand"),
            row(gate.fetch("./copy"), "all of it, back to you"),
        ]);
        Page::default().line(Tone::Ink.say("send")).under(send)
    }
}
