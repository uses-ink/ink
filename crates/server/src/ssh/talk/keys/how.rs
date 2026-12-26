use model::Handle;
use show::{Columns, Line, Page, Tone};

use super::Talk;
use crate::ssh::ask::{Act, Verb};
use crate::took::Within;
use crate::writers::Pass;

impl Talk {
    /// How another computer is let in, and, with a word made for it, a device that cannot type at `join@`.
    pub(in crate::ssh::talk) fn how(&self, handle: &Handle, answer: Line, pass: Option<&Pass>) -> Page {
        let steps = Columns(vec![
            [Tone::Quiet.say("1  there, type").into(), Tone::Strong.say(self.say.gate.join()).into()],
            [Tone::Quiet.say("2  give your name").into(), Tone::Strong.say(handle.to_string()).into()],
            [Tone::Quiet.say("3  here, type what it shows").into(), answer],
        ]);
        let page = Page::default().line(Tone::Ink.say("let another computer in")).under(steps);
        let head = Tone::Ink.say("an app or a job, which cannot type");
        let Some(pass) = pass else {
            let asks = self.say.typed(Verb::Keys, &[&Act::Add.to_string()]);
            let line = Line::from(Tone::Quiet.say("for an app or a job, leave and type ")).then(asks);
            return page.line(line).gap();
        };
        let user = format!("{}@{}", pass.shown(), self.say.gate);
        let life = format!("it works once, for {}. from then on any user name will do.", Within(self.pace.joining));
        let steps = Columns(vec![[Tone::Quiet.say("sign in there as").into(), Tone::Strong.say(user).into()]]);
        page.line(head)
            .under(steps)
            .line(Tone::Quiet.say(life))
            .line(Tone::Quiet.say("whoever has it gets in as you, so show it to nobody."))
            .gap()
    }
}
