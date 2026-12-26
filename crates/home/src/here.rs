use minijinja::{Environment, UndefinedBehavior, context};
use model::{Address, Contact, Gate, Handle, Route, Size, Special};
use serde::{Deserialize, Serialize};
use serde_with::{DisplayFromStr, serde_as};

use crate::sample::Sample;
use crate::shell::SOURCE;

/// The server these pages are about, which need not be the one at uses.ink.
#[serde_as]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Here {
    /// Where these pages are, and every site under it.
    #[serde_as(as = "DisplayFromStr")]
    pub domain: Address,
    /// How writers reach it.
    pub gate: Gate,
    /// Whether a name someone has on GitHub goes only to them.
    pub github: bool,
    /// What writers may have of a domain of their own there; none where they have none.
    pub domains: Option<Domains>,
    /// Where someone without an invite may write, when whoever runs it says.
    #[serde_as(as = "Option<DisplayFromStr>")]
    pub contact: Option<Contact>,
    /// Its own key, as ssh shows it to someone who comes for the first time.
    pub print: String,
    /// What one writer may send.
    pub room: Room,
}

/// What a host allows of writers' domains.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Domains {
    /// Whether a bare name is taken.
    pub bare: bool,
    /// For how many days a name that is not served is kept.
    pub kept: u64,
}

/// The most one writer may have there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Room {
    /// In one file.
    pub file: Size,
    /// In all of them.
    pub folder: Size,
    /// Files and folders.
    pub files: usize,
    /// Changes that can be undone.
    pub changes: usize,
}

impl Here {
    /// The name of the site of the writer called `who`, as one types it.
    pub(crate) fn site(&self, who: &str) -> String {
        self.of(who).name()
    }

    /// The whole address of that site.
    pub(crate) fn home(&self, who: &str) -> String {
        self.of(who).at(&Route::home()).to_string()
    }

    /// Where the page is that the front page sends, as an address bar shows it.
    pub(crate) fn now(&self) -> String {
        [self.site(Sample::WHO).as_str(), Sample::sent().href()].concat()
    }

    fn of(&self, who: &str) -> Address {
        let site = who.parse().ok().and_then(|who| self.domain.under(&who));
        site.unwrap_or_else(|| self.domain.clone())
    }

    /// A text in which no sign means something to markdown.
    fn literal(text: &str) -> String {
        text.chars().flat_map(|sign| sign.is_ascii_punctuation().then_some('\\').into_iter().chain([sign])).collect()
    }

    /// Markdown as it is typed, and then what ink makes of it: a quote with the two in it, which the sheet sets side by side.
    fn shown(text: &str) -> String {
        let text = text.trim();
        let typed =
            ["````markdown"].into_iter().chain(text.lines()).chain(["````", ""]).map(|line| format!("> {line}\n"));
        typed.chain(text.lines().map(|line| format!("> > {line}\n"))).collect()
    }

    /// A page of the docs, with the commands and addresses of this server in it.
    pub(crate) fn told(&self, page: &str) -> Result<String, minijinja::Error> {
        let gate = &self.gate;
        let mut pages = Environment::empty();
        pages.set_undefined_behavior(UndefinedBehavior::Strict);
        pages.add_filter("shown", |text: &str| Self::shown(text));
        pages.render_str(
            page,
            context! {
                github => self.github,
                domains => self.domains.is_some(),
                source => SOURCE,
                contact => self.contact.as_ref().map(|contact| context! {
                    link => Self::literal(contact.link()),
                    written => Self::literal(contact.written()),
                }),
                print => self.print.as_str(),
                bare => self.domains.is_some_and(|domains| domains.bare),
                kept => self.domains.map_or(0, |domains| domains.kept),
                file => self.room.file.to_string(),
                folder => self.room.folder.to_string(),
                files => self.room.files,
                steps => self.room.changes,
                site => self.site(Sample::WHO),
                host => gate.host(),
                forget => gate.forget(),
                ssh => gate.ssh(&[]),
                join => gate.join(),
                once => gate.once("ink-job", "7k2mp-9xqdr"),
                post => Sample::file(),
                words => Sample::text(),
                place => Sample::sent().href(),
                first => gate.scp(&format!("blog/{}", Sample::file())),
                rsync => gate.mirror("./blog/"),
                scp => gate.scp("post.md"),
                whole => gate.whole("./blog/"),
                fetch => gate.fetch("./copy"),
                sftp => gate.sftp(),
                remote => gate.remote(),
                push => gate.push(),
                branch => Gate::BRANCH,
                longest => Handle::LONGEST,
                settings => Special::Settings.to_string(),
                readme => Special::Readme.to_string(),
                footer => Special::Footer.to_string(),
                lost => Special::Lost.to_string(),
                styles => Special::Style.to_string(),
            },
        )
    }
}
