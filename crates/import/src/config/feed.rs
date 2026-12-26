use model::{Path, Route};
use site::{Feed, Tree};

use super::Config;
use crate::engine::Program;
use crate::front::Written;

impl Config {
    /// Where the feed was, by the settings and by the files that make one, and the files that may make one or something else.
    pub fn feeds(&self, program: &'static dyn Program, tree: &Tree) -> (Vec<Route>, Vec<Path>) {
        let said =
            self.feeds.iter().filter_map(|said| said.trim_matches('/').parse().ok()).map(|path| Route::kept(&path));
        let made = tree.iter().filter_map(|(path, blob)| Some((path, self.made(program, path, &blob.text().ok()?)?)));
        let (sure, maybe): (Vec<_>, Vec<_>) = made.partition(|(_, (_, sure))| *sure);
        let mut feeds: Vec<Route> = Vec::new();
        for route in said.chain(sure.into_iter().map(|(_, (route, _))| route)) {
            if route != Feed::place() && !feeds.contains(&route) {
                feeds.push(route);
            }
        }
        (feeds, maybe.into_iter().map(|(path, _)| path.clone()).collect())
    }

    /// The address of what a file makes that has the name of a feed, and whether it surely is one: it has the first tag of one, and
    /// holes for what is in it.
    fn made(&self, program: &'static dyn Program, path: &Path, text: &str) -> Option<(Route, bool)> {
        let (rest, root) = self.below(path)?;
        let sure = (text.contains("<rss") || text.contains("<feed")) && (text.contains("{{") || text.contains("{%"));
        let sure = sure || program.feeds(text);
        // `rss.xml.js` makes `rss.xml`.
        let made = rest.sibling(rest.stem()).filter(|made| made.extension().is_some());
        // A part in brackets stands for many.
        if root.served || rest.is_private() || rest.as_str().contains('[') || !sure && made.is_none() {
            return None;
        }
        let said = Written::read(text, program).and_then(|written| written.front.address);
        let route = said.map_or_else(|| Some(Route::kept(&made.unwrap_or(rest))), |said| said.parse().ok())?;
        Feed::fits(&route).then_some((route, sure))
    }
}
