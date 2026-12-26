use model::Why;
use russh::Error;
use russh::keys::HashAlg;
use show::glyph;
use show::{Columns, Guy, Line, Page, Tone};
use tokio::task::block_in_place;

mod how;

use super::Talk;
use super::say::{End, Say};
use crate::door::{Computer, Shut};
use crate::keys::{Account, Name, Which};
use crate::ssh::ask::{Act, Verb, Wish};
use crate::took::Ago;
use crate::writers::Pass;

/// What came of it.
enum Came {
    All(Vec<Computer>),
    How(Pass),
    /// One is in; and whether the writer named it.
    In(Name, bool),
    Called(Name, Name),
    Out(Name),
}

impl Talk {
    /// Does what a writer wants done with their keys.
    pub(super) async fn key(&mut self, account: &Account, wish: Wish) -> Result<End, Error> {
        // Of two words, the first may be half of a name that was meant.
        let two = matches!(wish, Wish::Name(Some(_), _));
        let adding = wish == Wish::How;
        match block_in_place(|| self.wish(account, wish)) {
            Ok(came) => self.say.page(&self.came(account, came)).await,
            Err(shut) => {
                if let Shut::Broken(error) = &shut {
                    tracing::error!(handle = %account.handle, error = %Why::of(error), "a writer's keys could not be changed");
                }
                let lost = matches!(shut, Shut::Foreign(_) | Shut::Many(_));
                let full = adding && matches!(shut, Shut::Many(_));
                let halved = two && matches!(shut, Shut::Foreign(_));
                let end = self.say.no(shut).await?;
                if halved {
                    self.say.note(Tone::Quiet.say("a computer's name is one word, like my-laptop")).await?;
                }
                if full && let Some(away) = block_in_place(|| self.longest_away(account)) {
                    let words = [&Act::Remove.to_string(), away.as_str()];
                    let line = self.say.typed(Verb::Keys, &words).and(Tone::Quiet.say("  was here longest ago"));
                    self.say.note(line).await?;
                }
                if lost {
                    self.say.note(self.say.typed(Verb::Keys, &[]).and(Tone::Quiet.say("  shows yours"))).await?;
                }
                Ok(end)
            }
        }
    }

    /// The computer that was not here for longest, the one they are on aside: the one to remove for room.
    fn longest_away(&self, account: &Account) -> Option<Name> {
        // Without the list there is no hint, and the refusal has been said.
        let all = self.door.computers(account).ok()?;
        all.last().filter(|one| !account.holds(&one.key)).map(|one| one.label.name.clone())
    }

    fn wish(&self, account: &Account, wish: Wish) -> Result<Came, Shut> {
        let handle = &account.handle;
        Ok(match wish {
            Wish::List => Came::All(self.door.computers(account)?),
            Wish::How => Came::How(self.door.pass(account, self.pace.joining)?),
            Wish::Add(code, name) => {
                let given = name.is_some();
                let name = self.door.pair(account, &code, name)?;
                tracing::info!(%handle, %name, "a writer let in a computer");
                Came::In(name, given)
            }
            Wish::Name(which, name) => {
                Came::Called(self.door.call(account, which.map(Which::Name).as_ref(), name.clone())?, name)
            }
            Wish::Remove(which) => {
                let name = self.door.part(account, &which)?;
                tracing::info!(%handle, %name, "a writer removed a computer");
                Came::Out(name)
            }
        })
    }

    fn came(&self, account: &Account, came: Came) -> Page {
        let page = Page::default();
        let strong = |name: &Name| Line::from(Tone::Strong.say(name.to_string()));
        let next = |act: Act, words: &[&str], does: &'static str| {
            let words = [&[act.into()], words].concat();
            self.say.typed(Verb::Keys, &words).and(Tone::Quiet.say(does))
        };
        match came {
            Came::All(all) => self.say.asks(self.computers(account, &all), self.ways(account, &all)),
            Came::How(pass) => {
                let add = self.say.typed(Verb::Keys, &[&Act::Add.to_string(), self.say.screen().sign(glyph::MORE)]);
                self.how(&account.handle, add, Some(&pass))
            }
            Came::In(name, given) => {
                let says = [
                    strong(&name).and(" is in"),
                    Tone::Quiet.say("it can do all this one can").into(),
                    Line::default(),
                ];
                let page = page.guy(Guy::Cheering, says);
                if given {
                    page
                } else {
                    page.line(next(
                        Act::Name,
                        &[name.as_str(), self.say.screen().sign(glyph::MORE)],
                        "  gives it a better name",
                    ))
                    .gap()
                }
            }
            Came::Called(old, name) => {
                page.line(Say::done(Line::from(old.to_string()).and(" is ").then(strong(&name)).and(" now"))).gap()
            }
            Came::Out(name) => page
                .line(Say::done(strong(&name).and(" is out").and(Tone::Quiet.say(", and nothing it sends comes in"))))
                .gap()
                .line(next(Act::Add, &[], "  lets it back in"))
                .gap(),
        }
    }

    /// The computers a writer has, the one they are on first.
    pub(super) fn computers(&self, account: &Account, all: &[Computer]) -> Page {
        let row = |one: &Computer| {
            let here =
                if account.holds(&one.key) { Tone::Good.say("you are here") } else { Tone::Quiet.say(self.used(one)) };
            [Tone::Strong.say(one.label.name.to_string()).into(), here.into()]
        };
        let head = Say::head("keys", "the computers that may come in");
        Page::default().line(head).picks(Columns(all.iter().map(row).collect()))
    }

    /// All that is known of one.
    pub(super) fn computer(&self, account: &Account, one: &Computer) -> Page {
        let here = account.holds(&one.key);
        let print = one.key.fingerprint(HashAlg::Sha256).to_string();
        let rows = Columns(vec![
            [Tone::Quiet.say("last here").into(), if here { "now".into() } else { self.used(one).into() }],
            [Tone::Quiet.say("its key").into(), print.into()],
        ]);
        let does = if here { "this is the one you are on" } else { "remove it when it is lost or given away" };
        let name = Tone::Strong.say(one.label.name.to_string());
        Page::default().line(name).gap().rows(rows).line(Tone::Quiet.say(does))
    }

    fn used(&self, one: &Computer) -> String {
        let ago = |used| Ago(self.press.now().duration_since(used)).to_string();
        one.label.used.map_or_else(|| "not here yet".to_owned(), ago)
    }

    /// What can be done about them.
    fn ways(&self, account: &Account, all: &[Computer]) -> Vec<[Line; 2]> {
        let ask = |act: Act, words: &[&str], does: &'static str| {
            let words = [&[act.into()], words].concat();
            Say::ask(Verb::Keys, &words, Tone::Quiet.say(does))
        };
        let mut asks = vec![ask(Act::Add, &[], "let another one in")];
        // What can be typed as it stands is about a computer they have.
        asks.extend(all.first().map(|one| {
            ask(Act::Name, &[one.label.name.as_str(), self.say.screen().sign(glyph::MORE)], "give it another name")
        }));
        asks.extend(
            all.last()
                .filter(|one| !account.holds(&one.key))
                .map(|one| ask(Act::Remove, &[one.label.name.as_str()], "when it is lost or given away")),
        );
        asks
    }
}
