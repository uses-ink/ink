use std::borrow::Cow;

use jiff::Timestamp;
use model::{Address, Path, Secret, Severity};
use show::Shown;
use site::{Blob, Built, Host, Limits, Shrink, Tree};

use crate::error::Error;

/// A folder that was built, and what was in it.
pub struct Made {
    /// The site.
    pub built: Built,
    pub(super) tree: Tree,
}

/// What a build is of, beside the folder.
pub struct Asked<'a> {
    /// What titles it when its settings do not; the folder's name if none is given.
    pub name: Option<&'a str>,
    /// Where the site lives.
    pub address: &'a Address,
    /// The address it keeps for good, when it lives at another.
    pub given: Option<&'a Address>,
    /// The ink that publishes it, if one does.
    pub ink: Option<&'a Address>,
    /// What the addresses of drafts are made from, if they have some.
    pub secret: Option<Secret>,
    /// The time it is built at.
    pub now: Timestamp,
    /// Whether pages that have no picture get a card.
    pub cards: bool,
    /// Whether what no build made yet is left for later, and pictures are served as they were sent.
    pub later: bool,
    /// Whether it can be opened at its address, once it is built, and searched there unless a search may read nothing.
    pub served: bool,
}

impl<'a> Asked<'a> {
    /// A folder built by hand: nobody serves it, and nothing waits for later.
    pub const fn of(address: &'a Address, now: Timestamp) -> Self {
        Self {
            name: None,
            address,
            given: None,
            ink: None,
            secret: None,
            now,
            cards: false,
            later: false,
            served: false,
        }
    }
}

impl Asked<'_> {
    /// The host of that build, for a folder of this name.
    pub(super) fn host(self, folder: String, limits: Limits, shrink: Shrink) -> Host {
        let Self { name, address, given, ink, secret, now, cards, later, served } = self;
        Host {
            address: address.clone(),
            given: given.cloned(),
            name: name.map_or(folder, str::to_owned),
            ink: ink.cloned(),
            secret,
            now,
            limits,
            search: served && limits.search > 0,
            cards,
            shrink: Shrink { later, ..shrink },
        }
    }
}

impl Made {
    /// That no file has anything to put right, for who asked for a build that takes no warnings.
    pub fn strict(&self) -> exn::Result<(), Error> {
        let report = &self.built.report;
        let listed = report.diagnostics().filter(|note| note.code().severity() == Severity::Warning).count();
        let warnings = listed + report.files().iter().map(|file| file.more.warnings).sum::<usize>();
        if warnings > 0 {
            exn::bail!(Error::Strict { warnings });
        }
        Ok(())
    }

    /// The pictures whose copies it left for later, each with whether the feed waits for one too.
    pub fn left(&self) -> impl Iterator<Item = (&Blob, bool)> {
        let wants = self.built.wants.iter();
        wants.filter_map(|(file, want)| Some((self.tree.get(file)?, want.mailed)))
    }

    /// Its report, with a row for each of these files, which lead to the `site` if it is there to be opened.
    pub fn listing<'a>(
        &'a self,
        rows: Shown,
        site: Option<&'a Address>,
    ) -> show::Listing<'a, impl Fn(&Path) -> Option<Cow<'a, str>>> {
        let text = |path: &Path| self.tree.get(path).and_then(|blob| blob.text().ok());
        show::Listing { report: &self.built.report, site, rows, text }
    }
}
