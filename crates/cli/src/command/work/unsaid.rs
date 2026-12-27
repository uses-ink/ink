use model::{Change, Fate, Key, Lang, Origin, Special};
use show::{Columns, Line, Page, Tone};

use crate::command::source::Made;

impl Made {
    /// What is to be written where the pages have no language: after the first upload, and where `whole` has all of the
    /// site told of. It is never guessed.
    #[must_use]
    pub fn unsaid(&self, whole: bool) -> Option<Page> {
        let files = self.built.report.files();
        let first = !files.is_empty() && files.iter().all(|file| file.change == Change::New);
        let live = files.iter().any(|file| matches!(file.fate, Fate::Published(..)));
        let unsaid = self.built.origins.0.get(&Key::Lang) == Some(&Origin::Default);
        (unsaid && live && (first || whole)).then(|| {
            // Where its pages give none to copy, dots stand for it: a value that holds nothing back if typed.
            let spoken = self.built.spoken.as_ref();
            let typed = Tone::Strong.say(format!("lang = \"{}\"", spoken.map_or("...", Lang::as_str)));
            let which = if spoken.is_some() { "what" } else { "the language" };
            let why = Tone::Quiet.say(format!("in {}: {which} you write in", Special::Settings));
            let rows: Vec<[Line; 2]> = vec![[typed.into(), why.into()]];
            Page::default().line(Tone::Ink.say("next")).under(Columns(rows)).gap()
        })
    }
}
