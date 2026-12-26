//! uses.ink itself: its front page, its docs, and what it says where no site lives.

mod docs;
mod drawing;
mod error;
mod front;
mod generated;
mod here;
mod icon;
mod lost;
mod preview;
mod sample;
mod sheet;
mod shell;
mod term;
#[cfg(test)]
mod tests;

use exn::ResultExt;
use include_dir::{Dir, File, include_dir};
use jiff::Timestamp;
use model::{Absolute, Address, Route};
use site::{Build, Built, Host, Limits, Pictures, Robots, Scan, Shrink, Sitemap, Speculation, Styles};

use docs::Docs;
pub use error::Error;
use front::Front;
pub use here::{Domains, Here, Room};
use lost::Lost;
use sample::Sample;
use term::shown::Shown;

/// The site at the domain itself, which every other site lives under.
pub struct Home;

/// What the pages of the docs are written in.
static WORDS: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/words");

impl Home {
    /// What the pages say of signing up, in full: for the server, which must say it.
    #[must_use]
    pub fn hello(here: &Here) -> String {
        let lines = Shown { here }.hello().into_iter();
        lines.map(|line| line.iter().map(|(_, text)| text.as_ref()).chain(["\n"]).collect::<String>()).collect()
    }

    /// Builds it, for the server that is `here`.
    ///
    /// # Errors
    /// Never for want of anything outside this program, whose own pages these are.
    pub fn build(here: &Here) -> exn::Result<Built, Error> {
        let failed = || Error::Site;
        let front = Front::new(here.clone(), Sample::wren(&here.domain).or_raise(failed)?);
        let lost = Lost { contact: here.contact.clone() };
        let emitters = (front, Docs, lost, Pictures, Styles, Sitemap, Robots, Speculation);
        let mut scan = Self::scan(&WORDS, |file, text| {
            here.told(text).or_raise(|| Error::Told { file: file.path().to_string_lossy().into_owned() })
        })?;
        // The docs show how to put one of them in a post.
        for (name, text) in Sample::pictures() {
            scan.file(&format!("docs/write/{name}"), text.into_bytes()).or_raise(failed)?;
        }
        let tree = scan.finish();
        let host = Self::host(here.domain.clone(), "ink");
        Build::new(host).emit(emitters).run(&tree, &mut site::Cache::default()).or_raise(failed)
    }

    /// Where the docs begin.
    #[must_use]
    pub fn docs() -> Route {
        Route::file("docs").paged().unwrap_or_else(Route::home)
    }

    /// Where the front page says how one gets in, on the server at `domain`.
    #[must_use]
    pub fn joining(domain: &Address) -> Absolute {
        domain.at(&Route::home()).part(front::join::PLACE.as_str())
    }

    /// The docs on using ink from another computer, on the server at `domain`.
    #[must_use]
    pub fn computers(domain: &Address) -> Absolute {
        domain.at(&Route::file("docs/care/computers").paged().unwrap_or_else(Route::home))
    }

    /// The page for a name without a site.
    #[must_use]
    pub fn nobody() -> Route {
        Lost::nobody()
    }

    /// The files of a folder, each text as `told` has it, which leaves out one it has nothing of.
    fn scan(
        folder: &Dir<'_>,
        told: impl Fn(&File<'_>, &str) -> exn::Result<String, Error>,
    ) -> exn::Result<Scan, Error> {
        fn files<'a>(folder: &'a Dir<'a>) -> Vec<&'a File<'a>> {
            folder.files().chain(folder.dirs().flat_map(files)).collect()
        }
        let mut scan = Scan::new(Limits::NONE);
        for file in files(folder) {
            let text = file.contents_utf8().map(|text| told(file, text)).transpose()?;
            if text.as_ref().is_some_and(|text| text.trim().is_empty()) {
                continue;
            }
            let bytes = text.map_or_else(|| file.contents().to_vec(), String::into_bytes);
            scan.file(&file.path().to_string_lossy(), bytes).or_raise(|| Error::Site)?;
        }
        Ok(scan)
    }

    /// The only pictures in these folders are drawings, so none is shrunk, and no post of theirs waits.
    fn host(address: Address, name: &str) -> Host {
        let shrink = Shrink {
            widths: Vec::new(),
            quality: 100.0,
            speed: 10,
            pixels: u64::MAX,
            memory: u64::MAX,
            together: u64::MAX,
            later: false,
        };
        Host {
            address,
            given: None,
            ink: None,
            secret: None,
            name: name.to_owned(),
            now: Timestamp::MAX,
            limits: Limits::NONE,
            // Its own are drawn with the little guy on them.
            cards: false,
            search: false,
            shrink,
        }
    }
}
