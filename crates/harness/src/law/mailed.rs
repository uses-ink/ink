use scraper::Html;
use url::Url;

use super::{Breach, Law, View};
use crate::outcome::Item;

/// What a feed holds of a post is read on no page of the site, by readers and mail programs: every address in it is
/// whole and leads to what the site holds, and a picture is one plain `img`.
#[derive(Debug, Clone, Copy, Default)]
pub struct Mailed;

impl Law for Mailed {
    const NAME: &'static str = "mailed";

    fn breaches(&self, view: &View<'_>) -> Vec<Breach> {
        let mut breaches = Vec::new();
        for (route, entries) in view.feeds() {
            for Item { link, content, .. } in entries {
                let html = Html::parse_fragment(content);
                let mut breach = |detail: String| {
                    breaches.push(Breach::of::<Self>(route, format!("{link}: {detail}")));
                };
                for (attribute, url) in View::urls(&html) {
                    if Url::parse(&url).is_err() {
                        breach(format!("{attribute} {url} is no whole address"));
                    } else if view.lost(&url) {
                        breach(format!("{attribute} {url} leads to no file of the site"));
                    }
                }
                for element in View::elements(&html) {
                    let tag = element.value().name();
                    if matches!(tag, "picture" | "source") || element.value().attr("srcset").is_some() {
                        breach(format!("a <{tag}> that offers more than one picture"));
                    }
                }
            }
        }
        breaches
    }
}
