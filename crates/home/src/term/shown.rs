use std::borrow::Cow;

use model::Gate;
use show::Guy;

use super::Word::{Drawn, Given, Gone, Good, Link, Mark, Odd, Plain, Prompt, Quiet, Typed};
use super::{Lines, PROMPT, Word};
use crate::Here;
use crate::sample::Sample;

/// What the terminals of the front page show, as the server that is `here` has it.
#[derive(Debug, Clone, Copy)]
pub struct Shown<'a> {
    pub here: &'a Here,
}

/// One way to send a folder: what it is called, and what its terminal shows.
#[derive(Debug, Clone)]
pub struct Way {
    pub name: &'static str,
    pub shown: Lines,
}

impl Shown<'_> {
    /// Every way the front page shows. What `ink` says in them is what it says: `tests` builds the same folders.
    pub fn ways(self) -> [Way; 4] {
        [
            Way { name: "scp", shown: self.scp() },
            Way { name: "rsync", shown: self.rsync() },
            Way { name: "git", shown: self.git() },
            Way { name: "a pipe", shown: self.pipe() },
        ]
    }

    /// All the server says to one who signs up. A test of the server holds it to this.
    pub fn hello(self) -> Lines {
        let gate = &self.here.gate;
        let next = [
            (gate.pipe("# hi", "hi.md"), "say hello"),
            (gate.every("md"), "send the posts you have"),
            (gate.rsync("./blog/"), "send a folder"),
            (gate.ssh(&["help"]), "all you can do"),
        ];
        let wide = next.iter().map(|(typed, _)| typed.len()).max().unwrap_or_default();
        let row = |(typed, does): (String, &'static str)| {
            let gap = " ".repeat(wide.saturating_sub(typed.len()) + 2);
            vec![Self::fixed(Plain, "    "), (Typed, typed.into()), (Plain, gap.into()), Self::fixed(Quiet, does)]
        };
        let head = [vec![], vec![Self::fixed(Link, "  next")]];
        let start = [&[vec![]], self.greeting().as_slice(), &[vec![]], &self.answers(), &self.done(), &head].concat();
        let stay = Self::line(&[
            (Plain, "  press "),
            (Typed, "enter"),
            (Plain, " to look around, or "),
            (Typed, "q"),
            (Plain, " to leave"),
        ]);
        start.into_iter().chain(next.map(row)).chain([vec![], stay]).collect()
    }

    pub(super) fn greeting(self) -> Lines {
        let address = format!("<name>.{}", self.here.domain.name());
        Self::guy(
            Guy::Waving,
            [
                Self::line(&[(Plain, "hi! i'm "), (Link, "ink")]),
                Self::line(&[(Plain, "let's make you a little website")]),
                vec![Self::fixed(Quiet, "it will live at "), (Plain, address.into())],
            ],
        )
    }

    /// The little guy as a terminal draws him, and what he says.
    pub(super) fn guy(guy: Guy, says: [Vec<(Word, Cow<'static, str>)>; Guy::SAYS]) -> Lines {
        let [hair, rest @ ..] = guy.drawn();
        let hair = vec![Self::fixed(Plain, "  "), Self::fixed(Drawn, hair.trim_end())];
        let beside = |(part, line): (&'static str, Vec<_>)| {
            [vec![Self::fixed(Plain, "  "), Self::fixed(Drawn, part), Self::fixed(Plain, "  ")], line].concat()
        };
        [hair].into_iter().chain(rest.into_iter().zip(says).map(beside)).collect()
    }

    pub(super) fn answers(self) -> [Vec<(Word, Cow<'static, str>)>; 4] {
        let how = if self.here.github { "\u{2713} yours on github" } else { "\u{2713} free" };
        [
            Self::line(&[
                (Plain, "  name     "),
                (Mark, "\u{203a}"),
                (Plain, " "),
                (Given, Sample::WHO),
                (Plain, "  "),
                (Good, how),
            ]),
            Self::line(&[(Plain, "  "), (Quiet, "a name is for good. for another one, press enter with no invite")]),
            Self::line(&[
                (Plain, "  invite   "),
                (Mark, "\u{203a}"),
                (Plain, " "),
                (Given, "oddly-calmly-tidy-otter"),
                (Plain, "  "),
                (Good, "\u{2713} from mira"),
            ]),
            vec![],
        ]
    }

    pub(super) fn done(self) -> Lines {
        Self::guy(
            Guy::Cheering,
            [
                vec![self.site()],
                Self::line(&[(Plain, "it's all yours!")]),
                Self::line(&[(Quiet, "your key is your account")]),
            ],
        )
    }

    fn rsync(self) -> Lines {
        vec![
            Self::typed(self.here.gate.mirror("./blog/")),
            Self::line(&[(Good, "+"), (Plain, " 2025-12-28-fixed.md  "), (Quiet, "post"), (Plain, "     /fixed/")]),
            Self::line(&[(Gone, "-"), (Plain, " old.md               "), (Gone, "removed")]),
            vec![],
            Self::line(&[(Plain, "1 new, 1 removed, 13 as before")]),
            self.live(" in 18.6 ms"),
        ]
    }

    fn git(self) -> Lines {
        let told = |line: Vec<_>| [vec![Self::fixed(Quiet, "remote: ")], line].concat();
        vec![
            Self::typed(format!("git remote add ink {}", self.here.gate.remote())),
            Self::typed(format!("git push ink {}", Gate::BRANCH)),
            told(Self::line(&[(Good, "+"), (Plain, " 2026-08-21-rye.md  "), (Quiet, "post"), (Plain, "  /rye/")])),
            told(vec![]),
            told(Self::line(&[(Plain, "1 new, 13 as before")])),
            told(self.live(" in 18.6 ms")),
        ]
    }

    fn scp(self) -> Lines {
        vec![
            Self::typed(self.here.gate.scp("about.md")),
            Self::line(&[(Odd, "~"), (Plain, " about.md  "), (Quiet, "page"), (Plain, "  /about/")]),
            vec![],
            Self::line(&[(Plain, "1 changed, 13 as before")]),
            self.live(" in 3.4 ms"),
        ]
    }

    pub fn pipe(self) -> Lines {
        vec![
            Self::typed(self.here.gate.pipe(&Sample::text(), &Sample::file())),
            Self::line(&[(Good, "+"), (Plain, " 2026-12-19-hello.md  "), (Quiet, "post"), (Plain, "  /hello/")]),
            vec![],
            Self::line(&[(Plain, "1 new, 14 as before")]),
            self.live(" in 3.4 ms"),
        ]
    }

    /// What someone types at a prompt.
    pub(super) fn typed(command: impl Into<Cow<'static, str>>) -> Vec<(Word, Cow<'static, str>)> {
        vec![Self::fixed(Prompt, PROMPT), (Typed, command.into())]
    }

    /// The last line of a report.
    fn live(self, time: &'static str) -> Vec<(Word, Cow<'static, str>)> {
        vec![self.site(), Self::fixed(Plain, time)]
    }

    fn site(self) -> (Word, Cow<'static, str>) {
        (Link, self.here.home(Sample::WHO).into())
    }

    pub(super) fn line(words: &[(Word, &'static str)]) -> Vec<(Word, Cow<'static, str>)> {
        words.iter().map(|&(word, text)| Self::fixed(word, text)).collect()
    }

    fn fixed(word: Word, text: &'static str) -> (Word, Cow<'static, str>) {
        (word, text.into())
    }
}
