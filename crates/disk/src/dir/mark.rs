use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{Read, Write as _};

use camino::Utf8Path;
use exn::ResultExt;
use model::{Codec, Hash, Keep, Media, Path, Route, Size};
use serde::{Deserialize, Serialize};
use serde_with::{DisplayFromStr, serde_as};

use crate::error::Error;

/// What ink writes about a file of a site it built.
#[serde_as]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// What kind of file it is.
    #[serde_as(as = "DisplayFromStr")]
    pub media: Media,
    /// How long a browser may keep it.
    #[serde_as(as = "DisplayFromStr")]
    pub keep: Keep,
    /// The hash of its bytes, uncompressed.
    #[serde_as(as = "DisplayFromStr")]
    pub hash: Hash,
    /// How many bytes its compressed copies have together.
    #[serde(default)]
    pub copies: u64,
}

/// The file ink leaves in every folder it writes, as JSON. By it ink knows the folder is its own to replace, and
/// which of its files the next build can take over.
#[serde_as]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mark {
    /// Tells a person who opens the file what the folder is.
    #[serde(default)]
    about: About,
    /// Every file of the site.
    #[serde_as(as = "BTreeMap<DisplayFromStr, _>")]
    pub files: BTreeMap<Route, Entry>,
    /// How the copies were made; none until every file is there.
    #[serde_as(as = "Option<DisplayFromStr>")]
    #[serde(default)]
    pub squeeze: Option<Hash>,
}

/// The one thing the file says about itself, so a file of another shape is not taken for it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
enum About {
    #[default]
    #[serde(rename = "ink writes this folder whole and replaces it on every build")]
    Folder,
}

impl Mark {
    /// Its name.
    pub const NAME: &'static str = site::Reserved::MARK;
    /// Its name until it is whole.
    const NEXT: &'static str = ".ink-site.next";
    /// The endings of copies that earlier versions made and this one does not: a site that has them is ink's all the same.
    const PAST: [&'static str; 1] = ["zst"];
    /// The most bytes it may have, some hundred thousand files: one that is longer was not written by ink.
    pub const MOST: u64 = 16 << 20;

    /// Reads one; `None` when it is no mark, or too long to be one.
    ///
    /// # Errors
    /// When it cannot be read.
    pub fn read(file: impl Read) -> std::io::Result<Option<Self>> {
        let mut text = Vec::new();
        file.take(Self::MOST + 1).read_to_end(&mut text)?;
        let whole = u64::try_from(text.len()).is_ok_and(|bytes| bytes <= Self::MOST);
        Ok(whole.then(|| serde_json::from_slice(&text).ok()).flatten())
    }

    /// Writes it to a new folder, whole or not at all: a power cut may take it away, and leaves no half of it.
    ///
    /// # Errors
    /// When it is longer than ink reads, or cannot be written.
    pub fn put(&self, folder: &Utf8Path) -> exn::Result<(), Error> {
        let place = folder.join(Self::NAME);
        let failed = || Error::Write { path: place.clone() };
        let text = serde_json::to_vec(self).or_raise(failed)?;
        if u64::try_from(text.len()).is_ok_and(|bytes| bytes > Self::MOST) {
            exn::bail!(Error::Crowded { limit: Size(Self::MOST) });
        }
        std::fs::create_dir_all(folder).or_raise(failed)?;
        let mut next = File::create(folder.join(Self::NEXT)).or_raise(failed)?;
        next.write_all(&text).or_raise(failed)?;
        next.sync_all().or_raise(failed)?;
        std::fs::rename(folder.join(Self::NEXT), &place).or_raise(failed)
    }

    /// The mark of a site of these files.
    pub fn new(files: BTreeMap<Route, Entry>) -> Self {
        Self { about: About::Folder, files, squeeze: None }
    }

    /// A path as the system tells paths apart. A mac and windows take `Pics` and `pics` for one folder, which then has
    /// the name of whichever was made first.
    fn folded(path: &str) -> String {
        if cfg!(any(target_os = "macos", windows)) { path.to_lowercase() } else { path.to_owned() }
    }

    /// Whether ink wrote the file at this path there, a compressed copy or the mark itself.
    pub fn wrote(&self) -> impl Fn(&str) -> bool + use<> {
        let copies = |file: &Path, media: Media| {
            let past = Self::PAST.into_iter().filter(|_| media.compresses()).map(|ending| format!("{file}.{ending}"));
            Codec::of(media).iter().map(|codec| codec.copy(file).to_string()).chain(past).collect::<Vec<_>>()
        };
        let files = self.files.iter().map(|(route, entry)| (route.output(), entry.media));
        let known: BTreeSet<String> = files
            .flat_map(|(file, media)| copies(&file, media).into_iter().chain([file.to_string()]))
            .map(|file| Self::folded(&file))
            .collect();
        move |path| path == Self::NAME || path == Self::NEXT || known.contains(&Self::folded(path))
    }
}

#[cfg(test)]
mod tests {
    use std::io::Read as _;

    use model::{Hash, Keep, Media, Route};
    use strum::VariantArray;

    use super::{Entry, Mark};

    #[test]
    fn a_mark_reads_back_from_its_text() {
        let routes = Media::VARIANTS.iter().enumerate();
        let entry = |media: &Media, keep| Entry { media: *media, keep, hash: Hash::of(b"x"), copies: 7 };
        let files = routes.map(|(n, media)| (format!("/my pics/{n}").parse().unwrap(), entry(media, Keep::Forever)));
        let mut mark = Mark::new(files.collect());
        mark.squeeze = Some(Hash::of(b"how"));
        mark.files.insert(Route::home(), entry(&Media::Html, Keep::Ask));
        assert_eq!(serde_json::from_slice::<Mark>(&serde_json::to_vec(&mark).unwrap()).unwrap(), mark);
        let wrote = mark.wrote();
        assert!(["index.html", "index.html.br", "index.html.zst", "my pics/1", Mark::NAME].into_iter().all(&wrote));
        assert!(!["index.html.xz", "my pics", "/", ""].into_iter().any(wrote));
    }

    #[test]
    fn a_name_in_other_case_is_ours_only_where_the_system_takes_it_for_the_same() {
        let entry = Entry { media: Media::Html, keep: Keep::Ask, hash: Hash::of(b"x"), copies: 0 };
        let mark = Mark::new([(Route::home(), entry)].into());
        assert_eq!(mark.wrote()("Index.html"), cfg!(any(target_os = "macos", windows)));
    }

    #[test]
    fn one_too_long_is_no_mark_and_is_not_read_to_its_end() {
        let text = serde_json::to_vec(&Mark::default()).unwrap();
        assert_eq!(Mark::read(text.as_slice()).unwrap(), Some(Mark::default()));
        assert_eq!(Mark::read(text.chain(std::io::repeat(b' '))).unwrap(), None);
    }

    #[test]
    fn a_file_of_another_shape_is_no_mark() {
        for text in ["", "mine", "{}", r#"{"files":{"a":{}}}"#, r#"{"about":"mine","files":{}}"#] {
            assert!(serde_json::from_str::<Mark>(text).is_err(), "{text}");
        }
    }
}
