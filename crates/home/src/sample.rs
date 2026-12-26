use std::collections::BTreeMap;

use exn::ResultExt;
use include_dir::{Dir, include_dir};
use model::{Address, Artifact, Artifacts, Emit, Failed, Handle, Keep, Look, Media, Report, Route, Site};
use site::{Build, Pages, Pictures, Scan, Styles, Tree};
use strum::VariantArray as _;

use crate::drawing::Tone;
use crate::generated::drawing;
use crate::{Error, Home};

/// The site shown on the front page, in every look, built as any writer's is.
pub struct Sample {
    looks: Vec<(Look, Artifacts)>,
    /// The same after one more file, in the first look.
    after: Artifacts,
}

/// What a writer called wren sent.
pub static WREN: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/sample");

/// The pages of a site as if its writer had picked this look.
struct Worn(Look);

impl Emit for Worn {
    fn emit(&self, site: &Site, out: &mut Artifacts, report: &mut Report) -> exn::Result<(), Failed> {
        let mut site = site.clone();
        site.settings.look = self.0;
        site.home.look = self.0;
        site.writings.iter_mut().for_each(|writing| writing.look = self.0);
        (site::Home, Pages, Pictures, Styles).emit(&site, out, report)
    }
}

impl Sample {
    /// Whose it is.
    pub const WHO: &str = "wren";

    /// The first words the front page sends.
    pub const WORDS: &str = "baking today";

    /// What the post they are on is called.
    const PAGE: &str = "hello";

    /// The day it is dated: after all the others, so that it tops their list.
    const DAY: &str = "2026-12-19";

    /// The site of wren, who lives under `domain`.
    pub fn wren(domain: &Address) -> exn::Result<Self, Error> {
        let scan = || -> exn::Result<Scan, Error> {
            let mut scan = Home::scan(&WREN, |_, text| Ok(text.to_owned()))?;
            for (name, text) in Self::pictures() {
                scan.file(name, text.into_bytes()).or_raise(|| Error::Site)?;
            }
            Ok(scan)
        };
        let tree = scan()?.finish();
        let mut scan = scan()?;
        scan.file(&Self::file(), Self::text().into_bytes()).or_raise(|| Error::Site)?;
        let after = scan.finish();
        let address = Self::WHO.parse::<Handle>().ok().and_then(|wren| domain.under(&wren));
        let address = address.unwrap_or_else(|| domain.clone());
        let host = Home::host(address, Self::WHO);
        let wear = |tree: &Tree, look: Look| -> exn::Result<Artifacts, Error> {
            let built = Build::new(host.clone()).emit(Worn(look)).run(tree, &mut site::Cache::default());
            let built = built.or_raise(|| Error::Site)?;
            Ok(built.artifacts)
        };
        let looks = Look::VARIANTS.iter().map(|look| Ok((*look, wear(&tree, *look)?)));
        Ok(Self { looks: looks.collect::<exn::Result<_, Error>>()?, after: wear(&after, Look::Quiet)? })
    }

    /// The pictures in its folder, which are drawn like the rest of ink.
    pub fn pictures() -> [(&'static str, String); 2] {
        [("canal.svg", drawing::HERON.file(Tone::light)), ("canal.dark.svg", drawing::HERON.file(Tone::dark))]
    }

    /// Its home page, in the look a site starts with.
    pub fn home(&self) -> &str {
        self.looks.first().map_or("", |(_, files)| Self::page(files, &Route::home()))
    }

    /// The file they are sent as.
    pub fn file() -> String {
        format!("{}-{}.md", Self::DAY, Self::PAGE)
    }

    /// What is in that file: a title, and nothing else yet.
    pub fn text() -> String {
        format!("# {}", Self::WORDS)
    }

    /// The page made of the file that was sent last.
    pub fn now(&self) -> &str {
        Self::page(&self.after, &Self::sent())
    }

    /// Where that page is.
    pub fn sent() -> Route {
        Route::file(Self::PAGE).paged().unwrap_or_else(Route::home)
    }

    /// Every page of it, in that look.
    pub fn pages(&self) -> impl Iterator<Item = (&Route, &str)> {
        let files = self.looks.first().into_iter().flat_map(|(_, files)| files.iter());
        let pages = files.filter(|(_, file)| file.media == Media::Html);
        pages.filter_map(|(route, file)| Some((route, str::from_utf8(&file.bytes).ok()?)))
    }

    /// The sheets its home page is drawn with.
    pub fn sheets(&self) -> impl Iterator<Item = &Route> {
        let files = self.looks.first().into_iter().flat_map(|(_, files)| files.iter());
        let sheets = files.filter(|(route, file)| file.media == Media::Css && **route != Styles::feed());
        sheets.map(|(route, _)| route)
    }

    /// Its newest post in every look.
    pub fn posts(&self) -> impl Iterator<Item = (Look, &str)> {
        self.looks.iter().map(|(look, files)| (*look, Self::page(files, &Self::newest())))
    }

    /// The sheets, fonts and pictures its pages need.
    pub fn dress(&self) -> BTreeMap<&Route, &Artifact> {
        let all = self.looks.iter().flat_map(|(_, files)| files.iter());
        // Most are the same file in every look.
        // Its icon where a browser looks is not: ink's own site has one there.
        let icon = Styles::icon();
        all.filter(|(route, file)| (file.keep == Keep::Forever || file.media == Media::Svg) && **route != icon)
            .collect()
    }

    fn newest() -> Route {
        Route::file("gear-ratios").paged().unwrap_or_else(Route::home)
    }

    fn page<'a>(files: &'a Artifacts, route: &Route) -> &'a str {
        files.get(route).and_then(|file| str::from_utf8(&file.bytes).ok()).unwrap_or_default()
    }
}
