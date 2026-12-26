//! What was in the folder that was built, read apart from ink, and what the site leads to of it.

use std::collections::BTreeSet;

use camino::Utf8Path;
use model::{Path, Route};

use super::View;

/// The folder a site was built from.
#[derive(Debug, Default)]
pub struct Folder {
    /// Every file in it that is not hidden.
    pub sent: Vec<Path>,
    /// What `unlinked` names in the settings at its top.
    pub unlinked: Vec<String>,
    /// The hosts the site built from it is at: a whole address of another names nothing of it.
    pub hosts: BTreeSet<String>,
}

impl Folder {
    /// Reads the folder at `root`; `None` when it cannot be listed.
    pub fn read(root: &Utf8Path) -> Option<Self> {
        let mut folder = Self::default();
        folder.walk(root, root)?;
        let settings = std::fs::read_to_string(root.join("_ink.toml")).ok();
        let table = settings.and_then(|text| toml::from_str::<toml::Table>(&text).ok());
        let names = table.as_ref().and_then(|table| table.get("unlinked")?.as_array());
        folder.unlinked = names.into_iter().flatten().filter_map(|name| Some(name.as_str()?.to_owned())).collect();
        Some(folder)
    }

    /// The same folder, of a site at these addresses.
    #[must_use]
    pub fn at<'a>(mut self, addresses: impl IntoIterator<Item = &'a str>) -> Self {
        let host = |address| url::Url::parse(address).ok()?.host_str().map(str::to_owned);
        let hosts: Vec<String> = addresses.into_iter().filter_map(host).collect();
        // A server sends from the name beside each to it.
        let beside = |host: &String| host.strip_prefix("www.").map_or_else(|| format!("www.{host}"), str::to_owned);
        self.hosts.extend(hosts.iter().map(beside));
        self.hosts.extend(hosts);
        self
    }

    fn walk(&mut self, at: &Utf8Path, root: &Utf8Path) -> Option<()> {
        for entry in at.read_dir_utf8().ok()? {
            let entry = entry.ok()?;
            let kind = entry.file_type().ok()?;
            if kind.is_dir() {
                self.walk(entry.path(), root)?;
                continue;
            }
            let path = entry.path().strip_prefix(root).ok().and_then(|path| path.as_str().parse::<Path>().ok());
            self.sent.extend(path.filter(|path| kind.is_file() && !path.is_hidden()));
        }
        Some(())
    }
}

impl View<'_> {
    /// The files of the folder whose addresses some page, feed or style sheet of the site holds.
    #[must_use]
    pub fn led(&self) -> BTreeSet<String> {
        let mut urls: Vec<String> = self.pages().flat_map(|(_, html)| Self::urls(html)).map(|(_, url)| url).collect();
        let previews = self.pages().flat_map(|(_, html)| Self::elements(html)).filter_map(|element| {
            (element.value().attr("property") == Some("og:image")).then(|| element.value().attr("content"))?
        });
        let previews: Vec<&str> = previews.collect();
        // The JPEG of a picture stands for it, and its address starts with that of the picture.
        let sent = self.folder.iter().flat_map(|folder| &folder.sent).map(model::Route::kept);
        let sent = sent.map(|route| route.href().to_owned());
        urls.extend(sent.filter(|href| previews.iter().any(|url| url.contains(&format!("{href}-")))));
        urls.extend(previews.into_iter().map(str::to_owned));
        let hosts = self.folder.as_ref().map(|folder| &folder.hosts);
        let asked = |url: &str| {
            let path = url.split(['#', '?']).next().unwrap_or_default();
            let whole = if path.starts_with("//") { format!("https:{path}") } else { path.to_owned() };
            let path = match url::Url::parse(&whole) {
                Ok(url) if url.host_str().is_some_and(|host| !hosts.is_some_and(|ours| ours.contains(host))) => {
                    return None;
                }
                Ok(url) => url.path().to_owned(),
                Err(_) => whole,
            };
            // A page's own address may be written from where it is, which a browser makes whole.
            let whole = if path.starts_with('/') { path } else { format!("/{path}") };
            Route::asked(&whole).map(|route| route.as_str().trim_start_matches('/').to_owned())
        };
        let mut led: BTreeSet<String> = urls.iter().filter_map(|url| asked(url)).collect();
        // A style sheet names a file from the top, where it lies.
        let sheets = self.artifacts.iter().filter(|(_, artifact)| artifact.media == model::Media::Css);
        for (_, sheet) in sheets {
            let text = String::from_utf8_lossy(&sheet.bytes);
            let held = self.artifacts.iter().map(|(route, _)| route.as_str().trim_start_matches('/'));
            led.extend(held.filter(|path| !path.is_empty() && text.contains(path)).map(str::to_owned));
        }
        led
    }
}
