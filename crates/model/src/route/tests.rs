use super::{Lead, Route};
use crate::{Hash, Slug};

#[test]
fn pages_end_with_a_slash_and_write_an_index() {
    let notes: Slug = "notes".parse().unwrap();
    let gears: Slug = "gears".parse().unwrap();
    let route = Route::page([&notes, &gears]);
    assert_eq!(route.as_str(), "/notes/gears/");
    assert_eq!((route.name(), Route::page([]).name()), (Some("gears"), None));
    assert_eq!(route.output().as_str(), "notes/gears/index.html");
    assert_eq!(Route::home().output().as_str(), "index.html");
    assert_eq!(Route::file("feed.xml").output().as_str(), "feed.xml");
}

#[test]
fn a_file_of_inks_own_is_named_by_what_it_holds() {
    let stamp = Hash::of(b"ink").stamp();
    assert_eq!(Route::stamped("quiet", stamp, "css").as_str(), format!("/ink/quiet.{stamp}.css"));
}

#[test]
fn hrefs_encode_everything_but_safe_bytes() {
    let route = Route::kept(&"my pics/été.jpg".parse().unwrap());
    assert_eq!(route.href(), "/my%20pics/%C3%A9t%C3%A9.jpg");
}

#[test]
fn every_route_is_a_url_unspliced_accepts() {
    let odd = Route::kept(&"a:b/javascript:x.png".parse().unwrap());
    assert!(unspliced::Url::checked(odd.href()).is_ok());
    assert!(unspliced::Url::checked(Route::home().href()).is_ok());
}

#[test]
fn what_a_browser_asks_for_is_the_route_of_the_link_it_followed() {
    for text in ["/", "/old/post/", "/feed.xml", "/my pics/été.jpg", "/100%/", "/a?b/#c/"] {
        let route: Route = text.parse().unwrap();
        assert_eq!(Route::asked(route.href()), Some(route));
    }
    assert_eq!(Route::asked("/a").and_then(|a| a.paged()), "/a/".parse().ok());
    for bad in ["/a/../b", "/a/%2e%2e/b", "/%ff", "a"] {
        assert_eq!(Route::asked(bad), None, "{bad}");
    }
}

#[test]
fn a_route_reads_back_from_its_text() {
    for text in ["/", "/old/post/", "/feed.xml", "/my pics/été.jpg"] {
        assert_eq!(text.parse::<Route>().unwrap().as_str(), text);
    }
    assert_eq!("/a/index.html".parse::<Route>().unwrap().as_str(), "/a/");
    assert_eq!("/a/index.html/".parse::<Route>().unwrap().as_str(), "/a/");
    assert_eq!("/index.html/".parse::<Route>().unwrap(), Route::home());
    for bad in ["old", "", "/a/../b", "//evil.test/", "/a//b/", "/./"] {
        assert!(bad.parse::<Route>().is_err(), "{bad}");
    }
}

#[test]
fn an_escaped_slash_divides_nothing() {
    assert_eq!(Route::asked("/notes%2Fgears/"), None);
    assert_eq!(Route::asked("/notes%20/gears/"), "/notes /gears/".parse().ok());
}

#[test]
fn a_log_holds_no_address_of_a_draft() {
    let draft = Route::draft(&[7; 32]);
    assert!(draft.as_str().len() > draft.logged().len());
    assert_eq!([draft.logged(), Route::home().logged()], ["/drafts/", "/"]);
}

#[test]
fn an_address_typed_without_its_slash_leads_to_the_page() {
    let has = |route: &Route| ["/a/", "/b.pdf"].contains(&route.as_str());
    let lead = |path: &str| Route::lead(path, has);
    assert_eq!(lead("/b.pdf"), Some(Lead::Here("/b.pdf".parse().unwrap())));
    assert_eq!(lead("/a"), Some(Lead::Page("/a/".parse().unwrap())));
    assert_eq!((lead("/c"), lead("/b.pdf/")), (None, None));
    assert_eq!("/notes/a/".parse::<Route>().unwrap().to_string(), "/notes/a/");
}
