//! A preview that others in a network may open: who has the key, which the printed address carries, and nobody else.

use axum::http::{HeaderMap, HeaderValue, StatusCode, Uri, header};
use axum::response::Response;
use data_encoding::BASE32_NOPAD;
use headers::{Cookie, HeaderMapExt as _};
use model::{Hash, Route, Secret};

use super::Serve;
use super::networks::Network;

/// The preview as one network gets it.
pub struct Lan {
    /// The one address it listens on there.
    pub network: Network,
    /// Where the address to hand on leads, and what lets a browser in after that: new at each start.
    door: Route,
    /// What the addresses of drafts are made from, also new: who saw one does not know the next.
    pub drafts: Secret,
}

impl Lan {
    /// One there, with fresh secrets. The key is short enough to type on a phone, and its 80 bits are out of reach of
    /// guessing.
    pub fn on(network: Network) -> Self {
        let key = BASE32_NOPAD.encode(&rand::random::<[u8; 10]>()).to_ascii_lowercase();
        Self { network, door: Route::door(&key), drafts: Secret::new(rand::random()) }
    }

    /// Where on the preview the address to hand on leads.
    pub fn door(&self) -> &Route {
        &self.door
    }

    /// What is answered in place of the site: to who brings the key, the cookie that keeps them in; to who has
    /// neither, nothing. `None` lets them through.
    pub fn stops(&self, port: u16, headers: &HeaderMap, uri: &Uri) -> Option<Response> {
        // By port: a browser keeps one jar for a host, and two previews are two keys.
        let name = format!("ink-{port}");
        if self.opens(uri.path()) {
            let cookie = format!("{name}={}; Path=/; HttpOnly; SameSite=Lax", self.door.href());
            let mut response = Serve::plain(StatusCode::SEE_OTHER, "");
            let headers = response.headers_mut();
            headers.insert(header::LOCATION, HeaderValue::from_static("/"));
            headers.insert(header::SET_COOKIE, HeaderValue::from_str(&cookie).ok()?);
            return Some(response);
        }
        let kept = headers.typed_get::<Cookie>();
        let inside = kept.as_ref().and_then(|kept| kept.get(&name)).is_some_and(|key| self.opens(key));
        (!inside).then(Self::nothing)
    }

    /// The same for every path and every mistake: not even that ink is here. Who gets it does not keep the line.
    pub fn nothing() -> Response {
        let mut response = Serve::plain(StatusCode::NOT_FOUND, "");
        response.headers_mut().insert(header::CONNECTION, HeaderValue::from_static("close"));
        response
    }

    /// Marks an answer: a picture or a link elsewhere is not told where this preview is.
    pub fn seal(mut answer: Response) -> Response {
        answer.headers_mut().insert(header::REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
        answer
    }

    /// Compared by hash, so that how long it takes says nothing of the key.
    fn opens(&self, key: &str) -> bool {
        Hash::of(key.as_bytes()) == Hash::of(self.door.href().as_bytes())
    }
}
