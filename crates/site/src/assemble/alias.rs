use model::{Address, FileId, Holder, Key, Media, Misfit, Path, Problem, Report, Route};

use super::outputs::Outputs;
use super::text::Text;
use crate::Feed;
use crate::settings::File;
use crate::table::Typed;

/// Old addresses and where each leads now.
#[derive(Debug, Default)]
pub struct Aliases(pub Vec<(Route, Route)>);

impl Aliases {
    /// Takes the address of every alias these pages ask for; one that is malformed or held is noted on the
    /// file asking.
    pub fn take<'a>(
        address: &Address,
        pages: impl Iterator<Item = (&'a Route, &'a Text<FileId>)>,
        outputs: &mut Outputs,
        report: &mut Report,
    ) -> Self {
        let mut aliases = Vec::new();
        for (to, text) in pages {
            for Typed { value: written, spot } in &text.aliases {
                let from = address.route(written).ok_or_else(|| Self::misfit(written)).and_then(|from| {
                    let by = Holder::File(text.path.clone());
                    outputs.take(&from, Media::Html, by).map(|()| from).map_err(|refused| refused.alias(written))
                });
                match from {
                    Ok(from) => aliases.push((from, to.clone())),
                    Err(problem) => report.note(text.line(), [spot.note(problem)]),
                }
            }
        }
        Self(aliases)
    }

    /// Takes the addresses the feed had before, which `_ink.toml` names: a feed reader follows no page that sends it on, so the
    /// feed is given there too.
    pub fn feeds(
        address: &Address,
        root: Option<(&(Path, File), FileId)>,
        outputs: &mut Outputs,
        report: &mut Report,
    ) -> Vec<Route> {
        let Some(((path, file), line)) = root else {
            return Vec::new();
        };
        let mut take = |written: &str| {
            let wanted = || Misfit {
                key: Key::Aliases,
                text: written.to_owned(),
                wanted: "an old address of your feed, like /index.xml".to_owned(),
            };
            let from = address.route(written).filter(Feed::fits).ok_or_else(|| Problem::SettingsValue(wanted()))?;
            let taken = outputs.take(&from, Media::Atom, Holder::File(path.clone()));
            taken.map(|()| from).map_err(|refused| refused.alias(written))
        };
        let mut feeds = Vec::new();
        for Typed { value, spot } in file.aliases() {
            match take(value) {
                Ok(from) => feeds.push(from),
                Err(problem) => report.note(line, [spot.note(problem)]),
            }
        }
        feeds
    }

    fn misfit(written: &str) -> Problem {
        let wanted = "an address on this site, like /old/".to_owned();
        Problem::FrontValue(Misfit { key: Key::Aliases, text: written.to_owned(), wanted })
    }
}
