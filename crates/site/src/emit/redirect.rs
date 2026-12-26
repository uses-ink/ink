use std::fmt;

use model::{Artifacts, Emit, Failed, Media, Report, Route, Site};
use unspliced::{Render, html};

use super::words::Words;

/// A small page at each alias that sends readers on to where the writing lives now.
#[derive(Debug, Clone, Copy, Default)]
pub struct Redirects;

/// The content of `<meta http-equiv="refresh">`: leave for the route at once.
struct Refresh<'a>(&'a Route);

impl fmt::Display for Refresh<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "0; url={}", self.0.href())
    }
}

impl Emit for Redirects {
    fn emit(&self, site: &Site, out: &mut Artifacts, _report: &mut Report) -> exn::Result<(), Failed> {
        let lang = site.settings.lang.as_ref();
        let words = Words::of(lang);
        let tag = lang.and_then(|lang| unspliced::Lang::checked(lang.as_str()).ok());
        for (from, to) in &site.aliases {
            let target = site.settings.address.at(to);
            let refresh = Refresh(to).to_string();
            let page = html! {
                doctype
                html lang=[tag] {
                    head {
                        meta charset="utf-8";
                        title { (words.moved) }
                        meta http_equiv="refresh" content=(refresh.as_str());
                        link rel="canonical" href=(&target);
                    }
                    body { p { (words.moved_to) a href=(to) { (to.as_str()) } "." } }
                }
            };
            out.put(from.clone(), Media::Html, page.html().into_bytes())?;
        }
        Ok(())
    }
}
