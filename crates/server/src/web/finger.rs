//! A search for a writer by the name of their site, which is sent on to the server of their account.

use axum::body::Body;
use axum::http::{HeaderValue, StatusCode, Uri, header};
use axum::response::Response;
use disk::{Error, Published};
use model::{Account, Handle};

use super::Web;
use super::home::Whose;

impl Web {
    /// Where such a search asks, on every server that others can follow.
    const FINGER: &str = "/.well-known/webfinger";
    /// How what is asked for starts, in any case.
    const ACCOUNT: &str = "acct:";

    /// The answer to a search for this writer at their site: `None` when none was asked, or nothing is to be found. Where
    /// it leads is made of the setting alone, never of what was asked.
    pub(super) fn finger(&self, handle: &Handle, site: &Published, uri: &Uri) -> exn::Result<Option<Response>, Error> {
        let Some(account) = site.account().filter(|_| uri.path() == Self::FINGER) else { return Ok(None) };
        let asked = url::form_urlencoded::parse(uri.query().unwrap_or_default().as_bytes());
        let mut resources = asked.filter(|(key, _)| key == "resource").map(|(_, value)| value);
        let (Some(resource), None) = (resources.next(), resources.next()) else { return Ok(None) };
        // It asks by a name and a host, which is what an account is, after the at that is not written there.
        let who = resource.split_at_checked(Self::ACCOUNT.len());
        let who = who.filter(|(scheme, _)| scheme.eq_ignore_ascii_case(Self::ACCOUNT));
        let who = who.and_then(|(_, who)| format!("@{who}").parse::<Account>().ok());
        let Some(who) = who else { return Ok(None) };
        let named = [handle.as_str(), account.name()].iter().any(|name| who.name().eq_ignore_ascii_case(name));
        let here = named && matches!(self.whose(who.host())?, Some((Whose::Writer(there), _)) if there == *handle);
        // No site here has accounts, and two that name each other would send the search round for ever.
        let here = here && self.whose(account.host())?.is_none();
        let Some(to) = here.then(|| HeaderValue::from_str(&account.finger()).ok()).flatten() else { return Ok(None) };
        let mut response = Response::new(Body::empty());
        *response.status_mut() = StatusCode::FOUND;
        response.headers_mut().insert(header::LOCATION, to);
        response.headers_mut().insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, HeaderValue::from_static("*"));
        Ok(Some(response))
    }
}
