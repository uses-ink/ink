use std::sync::Arc;

use axum::http::{HeaderMap, HeaderValue, StatusCode, Uri, header};
use axum::response::Response;
use model::Artifacts;
use site::Built;
use tokio::sync::watch;
use unspliced::{Render, Url, html};

use super::Serve;
use super::panel::panel;
use super::wrong::Wrong;

/// The site being previewed and which build it is, so an open page can ask for the next.
#[derive(Debug, Clone)]
pub struct Live {
    /// Counts builds from 0.
    pub build: u64,
    /// The files.
    pub site: Arc<Artifacts>,
    /// What the writer has to put right, shown over every page.
    pub wrong: Arc<[Wrong]>,
}

impl Live {
    /// The script, and the address it asks for the next build, beside it. They start with a dot so no site can
    /// have them.
    const LIVE: &'static str = "/.ink/live.js";
    const NEXT: &'static str = "/.ink/next";
    /// How what is wrong is drawn over a page.
    const STYLE: &'static str = "/.ink/live.css";

    /// The first build.
    pub fn first(site: Artifacts) -> Self {
        Self { build: 0, site: Arc::new(site), wrong: Arc::from([]) }
    }

    /// The first build of a folder.
    pub fn of(built: &Built) -> Self {
        let wrong = Wrong::noted(&built.report).into();
        Self { wrong, ..Self::first(built.artifacts.clone()) }
    }

    /// Takes the place of this build with the `next` one.
    pub fn follow(&mut self, next: Self) {
        *self = Self { build: self.build.wrapping_add(1), ..next };
    }

    /// Keeps the site there is, and says why it is not a newer one.
    pub fn fail(&mut self, why: Wrong) {
        *self = Self { build: self.build.wrapping_add(1), wrong: Arc::from([why]), ..self.clone() };
    }

    /// A page with the script that reloads it. Only the preview adds one: a published site runs no script.
    pub fn page(&self, page: &[u8]) -> Vec<u8> {
        let script = html! { script src=(Url::new(Self::LIVE)) "data-build"=(self.build) {} };
        let wrong = html! {
            @if !self.wrong.is_empty() {
                link rel="stylesheet" href=(Url::new(Self::STYLE));
                aside "data-wrong"="" role="alert" { @for wrong in self.wrong.iter() { pre { (wrong.text()) } } }
            }
        };
        [page, wrong.html().as_bytes(), script.html().as_bytes()].concat()
    }

    /// Answers the preview's own addresses. A page of another site gets nothing: each of its questions
    /// would hold one of the few connections a browser opens to a site.
    pub async fn answer(mut site: watch::Receiver<Self>, headers: &HeaderMap, uri: &Uri) -> Option<Response> {
        let own = matches!(uri.path(), Self::LIVE | Self::NEXT | Self::STYLE);
        if own && headers.get("sec-fetch-site").is_some_and(|from| from != "same-origin") {
            return Some(Serve::plain(StatusCode::FORBIDDEN, "only pages of this preview may ask"));
        }
        match uri.path() {
            Self::STYLE => {
                let mut style = Serve::plain(StatusCode::OK, panel::SHEET.text());
                style.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("text/css"));
                Some(style)
            }
            Self::LIVE => {
                let mut script = Serve::plain(StatusCode::OK, include_str!("live.js"));
                script.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("text/javascript"));
                Some(script)
            }
            Self::NEXT => {
                let seen = uri.query().and_then(|build| build.parse::<u64>().ok());
                let next = site.wait_for(|live| Some(live.build) != seen);
                // An open question must not keep the preview from stopping.
                let status = tokio::select! {
                    found = next => if found.is_ok() { StatusCode::OK } else { StatusCode::GONE },
                    _ = tokio::signal::ctrl_c() => StatusCode::GONE,
                };
                Some(Serve::plain(status, ""))
            }
            _ => None,
        }
    }
}
