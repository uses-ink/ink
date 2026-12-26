use std::fmt;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode, header};
use axum::response::Response;
use disk::{Error, Item, Published, Stretch};
use exn::ResultExt;
use headers::{CacheControl, ContentLength, ETag, HeaderMapExt, IfNoneMatch};
use model::{Codec, Hash, Keep, Media, Route};

use super::Web;
use super::accept::Accept;
use super::home::Whose;

/// One request, as far as ink answers it.
pub(super) struct Asked<'a> {
    pub(super) headers: &'a HeaderMap,
    pub(super) whose: Whose,
    pub(super) site: Arc<Published>,
}

/// What tells one version of a file from another: its hash and how it is compressed, since each compression is other
/// bytes.
struct Tag {
    hash: Hash,
    codec: Option<Codec>,
}

impl fmt::Display for Tag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.codec {
            Some(codec) => write!(f, "\"{}-{}\"", self.hash, codec.coding()),
            None => write!(f, "\"{}\"", self.hash),
        }
    }
}

impl Asked<'_> {
    /// How many bytes of a file are held at once.
    const PIECE: usize = 64 << 10;

    /// A file that may be another after the next upload is asked for every time, which costs one empty answer. A shut
    /// one is kept by its reader alone, if at all.
    fn keep(keep: Keep, shut: bool) -> CacheControl {
        if shut {
            return CacheControl::new().with_private().with_no_cache();
        }
        let public = CacheControl::new().with_public();
        match keep {
            Keep::Ask => public.with_no_cache(),
            Keep::Forever => public.with_max_age(Web::YEAR).with_immutable(),
        }
    }

    /// The versions a reader says they have. `headers` asserts that no quoted tag has a space, which anyone may send.
    fn had(&self) -> Option<IfNoneMatch> {
        let sound = self.headers.get_all(header::IF_NONE_MATCH).iter().all(|value| {
            let parts = value.as_bytes().split(|byte| *byte == b'"');
            let (count, mut quoted) = (parts.clone().count(), parts.skip(1).step_by(2));
            count % 2 == 1 && quoted.all(|tag| !tag.iter().any(u8::is_ascii_whitespace))
        });
        sound.then(|| self.headers.typed_get()).flatten()
    }

    /// What is in a file: all of it when it is one piece, as nearly every page is, else a piece at a time, however large
    /// the file and slow the reader.
    fn body(&self, mut whole: Stretch) -> exn::Result<Body, Error> {
        if whole.left() <= Self::PIECE as u64 {
            return Ok(Body::from(whole.next(Self::PIECE).or_raise(|| self.site.unread())?));
        }
        let pieces = futures_util::stream::try_unfold(whole, |mut whole| async {
            if whole.left() == 0 {
                return Ok(None);
            }
            let read = tokio::task::spawn_blocking(move || whole.next(Self::PIECE).map(|piece| (piece, whole)));
            read.await.map_err(std::io::Error::other)?.map(Some)
        });
        Ok(Body::from_stream(pieces))
    }

    /// What a redirect to the page at `to` says beside where it is: one to a shut page is as shut as that page.
    pub(super) fn leads(&self, response: &mut Response, to: &Route) {
        if !self.site.get(to).is_some_and(|item| item.shut) {
            return;
        }
        let headers = response.headers_mut();
        for (name, value) in self.whose.headers(Media::Text, true) {
            headers.insert(HeaderName::from_static(name), HeaderValue::from_static(value));
        }
        headers.typed_insert(Self::keep(Keep::Ask, true));
    }

    pub(super) fn file(&self, status: StatusCode, route: &Route) -> exn::Result<Response, Error> {
        let Some(item) = self.site.get(route) else {
            return Ok(Web::plain(StatusCode::NOT_FOUND, "nothing here"));
        };
        let Item { media, keep, shut, hash, .. } = *item;
        let offered: Vec<_> = item.copies.keys().copied().collect();
        let codec = Accept::of(self.headers).best(&offered);
        let tag = Tag { hash, codec }.to_string().parse::<ETag>().ok();
        let has = self.had();
        let known = has.zip(tag.as_ref()).is_some_and(|(has, tag)| !has.precondition_passes(tag));
        let known = known && status == StatusCode::OK;
        let (body, length) = match self.site.stretch(item, codec) {
            Some(whole) if !known => {
                let length = ContentLength(whole.left());
                (self.body(whole)?, Some(length))
            }
            _ => (Body::empty(), None),
        };
        let mut response = Response::new(body);
        *response.status_mut() = if known { StatusCode::NOT_MODIFIED } else { status };
        let headers = response.headers_mut();
        if let Some(length) = length {
            headers.typed_insert(length);
        }
        for (name, value) in self.whose.headers(media, shut) {
            headers.insert(HeaderName::from_static(name), HeaderValue::from_static(value));
        }
        headers.typed_insert(Self::keep(keep, shut));
        if let Some(tag) = tag {
            headers.typed_insert(tag);
        }
        // Said also while a new page has no copies yet: it will have.
        if media.compresses() {
            headers.insert(header::VARY, HeaderValue::from_name(header::ACCEPT_ENCODING));
        }
        if let Some(codec) = codec.filter(|_| !known) {
            headers.insert(header::CONTENT_ENCODING, HeaderValue::from_static(codec.coding()));
        }
        Ok(response)
    }
}
