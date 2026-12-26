use std::collections::BTreeMap;

use jiff::Timestamp;
use model::{Account, Artifacts, Emit, Failed, Gate, Lang, Origins, Path, Picture, Record, Report, Site, Want};
use rayon::prelude::*;
use store::Store;

use crate::assemble::Assembly;
use crate::cache::Cache;
use crate::emit::Standard;
use crate::error::Error;
use crate::host::Host;
use crate::scan::Tree;
use crate::search::Kept;

/// One build: a host's facts and the emitters it wants. `Build::new(host).emit((Pages, Feed::default()))`.
#[derive(Debug, Clone)]
pub struct Build<E = Standard> {
    host: Host,
    emitters: E,
}

/// What a build made: the site's files, every file's fate, and where each setting came from.
#[derive(Debug)]
pub struct Built {
    /// The files, by route.
    pub artifacts: Artifacts,
    /// What happened to each file of the folder.
    pub report: Report,
    /// Where each root setting came from.
    pub origins: Origins,
    /// The language every page says it is in, where they all say the same one.
    pub spoken: Option<Lang>,
    /// The server its writer sends it to, as the settings say.
    pub server: Option<Gate>,
    /// The account a search for its name is to find.
    pub account: Option<Account>,
    /// When the next post that waits is due, and another build would publish it.
    pub next: Option<Timestamp>,
    /// What it left for later, by the file it is for.
    pub wants: BTreeMap<Path, Want>,
}

impl Build {
    /// A build for this host with every standard emitter.
    #[must_use]
    pub fn new(host: Host) -> Self {
        Self { host, emitters: Standard::default() }
    }
}

impl<E: Emit> Build<E> {
    /// The same build with other emitters.
    #[must_use]
    pub fn emit<F: Emit>(self, emitters: F) -> Build<F> {
        Build { host: self.host, emitters }
    }

    /// Draws the site. Where that is larger than the host allows, it is drawn once more without the JPEGs that no
    /// build published yet. Those that one did stay and count like any file, for mails that are out show them: a site
    /// too large with them is refused, and the last one stays.
    fn files(&self, site: &mut Site, report: Report, last: Option<&Record>) -> exn::Result<(Artifacts, Report), Error> {
        let new = |picture: &Picture| {
            let jpeg = picture.mailed.as_ref();
            jpeg.is_some_and(|jpeg| !last.is_some_and(|last| last.promised(&picture.source, &jpeg.route)))
        };
        let mut drawn = self.draw(site, report.clone());
        let full = matches!(&drawn, Err(failed) if matches!(**failed, Failed::Full { .. }));
        if full && site.pictures.values().any(new) {
            for picture in site.pictures.values_mut().filter(|picture| new(picture)) {
                picture.mailed = None;
            }
            drawn = self.draw(site, report);
        }
        drawn.or_else(|failed| {
            // The limit says all there is to say of it.
            if let Failed::Full { limit } = *failed {
                exn::bail!(Error::Output { limit });
            }
            Err(failed.raise(Error::Emit))
        })
    }

    fn draw(&self, site: &Site, mut report: Report) -> exn::Result<(Artifacts, Report), Failed> {
        let mut artifacts = Artifacts::within(self.host.limits.output);
        self.emitters.emit(site, &mut artifacts, &mut report)?;
        Ok((artifacts, report))
    }

    /// Builds a scanned folder, reusing what `cache` kept from the last build and keeping this one's.
    ///
    /// # Errors
    /// When the root settings do not parse or an emitter cannot write a file: the previous site stays.
    pub fn run<S: Store>(&self, tree: &Tree, cache: &mut Cache<S>) -> exn::Result<Built, Error> {
        let mut assembled = Assembly::new(tree, &self.host, &cache.shelf, cache.known.as_mut()).run()?;
        let (mut artifacts, report) = self.files(&mut assembled.site, assembled.report, cache.last())?;
        let mut said = assembled.site.writings.iter().map(|writing| writing.lang.as_ref());
        let spoken = said.next().flatten().filter(|&first| said.all(|other| other == Some(first))).cloned();
        artifacts.findable = assembled.site.search.then(|| Kept::of(&assembled.site, self.host.limits.search));
        // A large site takes as long to give back as to read a tenth of.
        assembled.site.writings.into_par_iter().for_each(drop);
        let pictures = assembled.site.pictures.values();
        let published = pictures.filter_map(|picture| Some((&picture.source, &picture.mailed.as_ref()?.route)));
        let report = cache.compare(tree, report, published);
        Ok(Built {
            artifacts,
            report,
            origins: assembled.origins,
            spoken,
            server: assembled.server,
            account: assembled.account,
            next: assembled.next,
            wants: assembled.wants,
        })
    }
}
