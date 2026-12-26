use model::{Either, Guess, HandleError, PathError, Visible};
use strum::VariantArray as _;

use super::ask::{Act, Change, Part, Verb};
use super::scp::Fetch;
use crate::reads::Span;
use crate::writers::WordsError;

/// Why what someone asks for on a channel is not done, and what to do instead.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Denied {
    /// The command is no text.
    #[error("that is not UTF-8")]
    Text,
    /// A quote opens and never ends.
    #[error("a quote in that name does not end")]
    Quote,
    /// It would fetch with git.
    #[error("ink takes what you push and sends none back: scp -r fetches all that is here")]
    Fetch,
    /// It would send a large file beside a push.
    #[error(
        "ink keeps no files for Git LFS. Put them into git itself with git lfs migrate export --include=\"*\" --everything, \
         which rewrites history; or git lfs untrack them, git add --renormalize ., commit and git push --no-verify"
    )]
    Lfs,
    /// It pushes to a part of the site.
    #[error("a repository is the whole site: push to / and no folder in it")]
    Repo,
    /// It is no command, and no name on its own looks like it.
    #[error("there is no {} here{}", Visible::line(&.0.written), Self::meant(.0))]
    Unknown(Guess),
    /// It may be a file whose name has spaces.
    #[error("there is no {} here{}; a file with spaces in its name starts with a slash: \"/{}\"", Visible::line(&.0.written), Self::meant(.0), Visible::line(.1))]
    Spaced(Guess, String),
    /// It is a word alone, and close to nothing: it may be a file without an ending.
    #[error("there is no {word} here; a file has an ending, like {word}.md", word = Visible::line(.0))]
    Bare(String),
    /// Something comes after a word that stands alone.
    #[error("{0} takes nothing after it")]
    More(Verb),
    /// The name is left out.
    #[error("which file? like {0} notes/hi.md")]
    Nameless(Verb),
    /// It does not say what to look for.
    #[error("{find} what? like {find} bracket oil", find = Verb::Find)]
    Nothing,
    /// There are not two names.
    #[error(
        "say what and where to, like {} old.md new.md; a name with spaces needs quotes twice, like '\"new name.md\"'",
        Verb::Move
    )]
    Pair,
    /// It is about everything at once.
    #[error("that is your whole folder")]
    Whole,
    /// It says no number of changes.
    #[error("{undo} takes how many changes to undo, like {undo} 2", undo = Verb::Undo)]
    Steps,
    /// It is about reads, and none of what is known of them.
    #[error(
        "{} has no {}: say a page, or {}, and a time: {}",
        Verb::Stats,
        Visible::line(.0),
        Either(Part::VARIANTS),
        Span::round().map(|(.., typed)| typed).join(" ")
    )]
    Stats(String),
    /// It asks for more days than are told apart.
    #[error("days are kept for half a year: ask in months, like {} {}", Verb::Stats, Span::year())]
    Days,
    /// It names someone, or something, that cannot be leaving.
    #[error("{} takes your own name after it, and nothing else", Verb::Leave)]
    Leave,
    /// It has flags, as the command of that name has at home.
    #[error("ink does not know that flag; a file whose own name starts with - is named /-like this.md")]
    Flag,
    /// It names a folder where a file belongs.
    #[error("name a file, like notes/hi.md")]
    Folder,
    /// It names what can be no file.
    #[error("no file can have that name: {0}")]
    Name(#[from] PathError),
    /// It is about keys, and none of the things done with them.
    #[error("{} takes {}, {} or {} after it, or nothing", Verb::Keys, Act::Add, Act::Name, Act::Remove)]
    Key,
    /// It does not say which computer to remove.
    #[error("which computer? like {keys} {remove} computer-2", keys = Verb::Keys, remove = Act::Remove)]
    Unremoved,
    /// It does not say what a computer is to be called.
    #[error("what is it to be called? like {keys} {name} laptop", keys = Verb::Keys, name = Act::Name)]
    Unnamed,
    /// It is about a domain, and none of the things done with it.
    #[error("{} takes {} <name>, {}, or nothing", Verb::Domain, Change::Add, Change::Remove)]
    Domain,
    /// What it gives for a code is none.
    #[error("the code the other computer shows is {0}")]
    Code(WordsError),
    /// It calls a computer what none can be called.
    #[error("{0}")]
    Label(#[from] HandleError),
    /// It would run a program here.
    #[error("ink runs no programs, it takes files; one that is called like that comes with scp or sftp")]
    Program,
    /// It has more names to look up than one command may.
    #[error(
        "more than {} names have a star in them: ask for fewer at once, or for the folder with scp -r",
        Fetch::STARS
    )]
    Stars,
    /// It has words no scp says.
    #[error("ink does not know this scp: use sftp")]
    Strange,
}

impl Denied {
    fn meant(guess: &Guess) -> String {
        guess.near.question().map(|question| format!(", {question}")).unwrap_or_default()
    }

    /// Whether it is about what someone typed, and not what a program of theirs asks for.
    pub fn typed(&self) -> bool {
        !matches!(self, Self::Fetch | Self::Lfs | Self::Repo | Self::Strange | Self::Stars | Self::Program)
    }
}
