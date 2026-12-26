use russh::Error;
use show::{Columns, Page, Tone, Words, glyph};

use super::Talk;
use super::say::{End, Say};
use crate::ssh::ask::{Act, Change, Part, Verb};

/// A way a word is typed, as what comes after it, and what that does.
type Form = (Vec<&'static str>, &'static str);

impl Talk {
    /// Says what can be asked, each as it is typed, in the groups of the docs; or all one word takes.
    pub(super) async fn help(&self, word: Option<Verb>) -> Result<End, Error> {
        // A server without domains has nothing to say of the word for one.
        let word = word.filter(|verb| *verb != Verb::Domain || self.press.proof().is_some());
        let page = word.map_or_else(
            || self.words(),
            |verb| {
                let row = |(words, does): Form| Say::ask(verb, &words, Tone::Quiet.say(does));
                self.say.asks(Page::default(), Self::forms(verb).into_iter().map(row).collect())
            },
        );
        self.say.page(&page).await
    }

    /// Every way a word is typed, the one the list of all of them tells first.
    fn forms(verb: Verb) -> Vec<Form> {
        let none = Vec::new;
        match verb {
            // Never asked: what `help help` gets is all of them.
            Verb::Help => Vec::new(),
            Verb::Status => vec![(none(), "how it stands")],
            Verb::Stats => vec![
                (none(), "how often you are read"),
                (vec!["hi.md"], "one page, over all its time"),
                (vec![Part::Pages.into()], "every page that was read"),
                (vec![Part::From.into()], "where readers come from"),
                (vec![Part::Feed.into()], "who follows your feed"),
                (vec![Part::Lost.into()], "addresses that lead nowhere"),
                (vec!["90d"], "over 7d, 30d, 90d, 12m or all"),
                (vec!["--csv"], "a table for a program"),
            ],
            Verb::List => vec![(none(), "what is in your folder"), (vec!["notes"], "what is in a folder of it")],
            Verb::Find => vec![(vec!["bracket", "oil"], "which files have these words")],
            Verb::Read => vec![(vec!["post.md"], "what is in a file")],
            Verb::Move => vec![
                (vec!["a.md", "b.md"], "another name for a file or folder"),
                (vec!["a.md", "notes/"], "put it in a folder"),
            ],
            Verb::Remove => vec![(vec!["post.md"], "delete a file or folder")],
            Verb::Settings => vec![(none(), "how to change how it looks")],
            Verb::Domain => vec![
                (none(), "a domain of your own"),
                (vec![Change::Add.into(), "example.com"], "have your site there"),
                (vec![Change::Remove.into()], "take it away again"),
            ],
            Verb::Undo => {
                vec![(none(), "back to before the last change"), (vec!["3"], "back to before the last three")]
            }
            Verb::History => vec![(none(), "the changes you can undo")],
            Verb::Keys => vec![
                (none(), "the computers that may come in"),
                (vec![Act::Add.into()], "let another one in"),
                (vec![Act::Name.into(), "laptop"], "name the one you are on"),
                (vec![Act::Remove.into(), "laptop"], "take one out"),
            ],
            Verb::Invites => vec![(none(), "to give to friends")],
            Verb::Leave => vec![(none(), "how to delete everything")],
        }
    }

    /// All that can be typed, wherever one is.
    pub(super) fn words(&self) -> Page {
        let gate = &self.say.gate;
        let row = |typed: String, does: &'static str| [typed.into(), Tone::Quiet.say(does).into()];
        let ask = |verb| {
            let (words, does) = Self::forms(verb).remove(0);
            Say::ask(verb, &words, Tone::Quiet.say(does))
        };
        let mut site: Vec<_> =
            [Verb::Status, Verb::List, Verb::Find, Verb::Read, Verb::Move, Verb::Remove, Verb::Settings]
                .map(ask)
                .into();
        site.extend(self.press.proof().map(|_| ask(Verb::Domain)));
        let care = [Verb::Undo, Verb::History, Verb::Keys, Verb::Invites, Verb::Leave].map(ask);
        let readers = [Verb::Stats].map(ask);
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
        let page = page.line(Tone::Ink.say("look after it")).under(Columns(care.into()));
        let page = page.line(Tone::Ink.say("your readers")).under(Columns(readers.into()));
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
