use super::{Address, AddressError, Local, Reference};
use crate::{Anchor, Path, Place, Route};

fn site() -> Address {
    "https://wren.uses.ink/".parse().unwrap()
}

fn path(text: &str) -> Path {
    text.parse().unwrap()
}

fn local(written: &str) -> Local {
    match site().read(&path("notes/a.md"), written).unwrap() {
        Reference::Local(local) => local,
        other => panic!("{written} is {other:?}"),
    }
}

#[test]
fn an_address_joins_routes_into_urls_unspliced_accepts() {
    let url = site().at(&Route::file("feed.xml"));
    assert_eq!(url.as_str(), "https://wren.uses.ink/feed.xml");
    assert!(unspliced::Url::checked(url.as_str()).is_ok());
    assert_eq!(site().to_string(), "https://wren.uses.ink");
}

#[test]
fn an_address_is_a_scheme_and_a_host_only() {
    assert_eq!("ftp://x".parse::<Address>(), Err(AddressError::Scheme));
    assert_eq!("https://x/blog".parse::<Address>(), Err(AddressError::Shape));
    assert_eq!("https://me:pw@x".parse::<Address>(), Err(AddressError::Shape));
    assert_eq!("wren".parse::<Address>(), Err(AddressError::Url));
}

#[test]
fn a_relative_link_leads_to_the_file_a_browser_would_ask_for() {
    let at = |text: &str| Some(Place::At(path(text)));
    assert_eq!(local("b.md").place, at("notes/b.md"));
    assert_eq!(local("../about.md#me").place, at("about.md"));
    assert_eq!(local("../about.md#me").anchor, Some(Anchor::from_text("me")));
    assert_eq!(local("my%20pic.jpg").place, at("notes/my pic.jpg"));
    assert_eq!(local("my pic.jpg").place, at("notes/my pic.jpg"));
    assert_eq!(local("../").place, Some(Place::Root));
    assert_eq!(local("10:30.md").place, at("notes/10:30.md"), "a scheme starts with a letter");
    assert_eq!(local("/a.md?x=1").place, at("a.md"));
    assert_eq!(local("e\u{301}te\u{301}.md").place, at("notes/été.md"), "one spelling of every accent");
    assert_eq!(local("a%00b").place, None);
}

#[test]
fn links_are_told_apart_by_where_they_lead() {
    let read = |written: &str| site().read(&path("notes/a.md"), written);
    assert_eq!(read("https://example.com"), Ok(Reference::Web));
    assert_eq!(read("//x.test/y"), Ok(Reference::Web));
    assert_eq!(read("mailto:me@x.test"), Ok(Reference::Web));
    assert_eq!(read("#%C3%89t%C3%A9"), Ok(Reference::Here(Anchor::from_text("été"))));
    assert_eq!(read("a.md#x"), Ok(Reference::Here(Anchor::from_text("x"))));
    assert!(read("https://").is_err());
}

#[test]
fn a_page_is_written_with_or_without_its_last_slash() {
    let old: Route = "/old/".parse().unwrap();
    assert_eq!(site().route("/old"), Some(old.clone()));
    assert_eq!(site().route("/old/"), Some(old.clone()));
    assert_eq!(site().route("/old/index.html"), Some(old));
    assert_eq!(site().route("/caf%C3%A9/").unwrap().as_str(), "/café/");
    assert_eq!(site().route("/old.html").unwrap().as_str(), "/old.html");
    for bad in ["old", "", "/a?b", "/a#b", "//evil.test/", "/a//b/", "https://wren.uses.ink/a/"] {
        assert_eq!(site().route(bad), None, "{bad}");
    }
}

#[test]
fn a_host_names_the_site_it_asks_for() {
    let handle = "https://uses.ink".parse::<Address>().unwrap().handle("wren.uses.ink..");
    assert_eq!(handle, None, "one dot ends a whole name, two end none");
    let ink: Address = "https://uses.ink".parse().unwrap();
    let asks = |host: &str| ink.handle(host).map(|handle| handle.to_string());
    assert_eq!(asks("wren.uses.ink").as_deref(), Some("wren"));
    assert_eq!(asks("WREN.uses.ink").as_deref(), Some("wren"));
    assert_eq!(asks("wren.uses.ink.").as_deref(), Some("wren"));
    for other in
        ["uses.ink", "a.wren.uses.ink", "wrenuses.ink", "wren.uses.ink.evil.test", "", ".uses.ink", "127.0.0.1"]
    {
        assert_eq!(asks(other), None, "{other}");
    }
}

#[test]
fn a_writer_has_an_address_under_the_domain() {
    let under =
        |domain: &str| domain.parse::<Address>().unwrap().under(&"wren".parse().unwrap()).map(|site| site.to_string());
    assert_eq!(under("https://uses.ink").as_deref(), Some("https://wren.uses.ink"));
    assert_eq!(under("http://localhost:8080").as_deref(), Some("http://wren.localhost:8080"));
    assert_eq!(under("http://127.0.0.1"), None);
}

#[test]
fn an_address_knows_whether_it_is_encrypted_and_is_shown_as_typed() {
    assert!(site().secure());
    let local = Address::local(8080).unwrap();
    assert!(!local.secure());
    assert_eq!(local.to_string(), "http://localhost:8080");
    assert_eq!(local.at(&Route::home()).to_string(), "http://localhost:8080/");
}

#[test]
fn an_address_is_said_without_what_only_a_browser_reads() {
    for (written, said) in [
        ("https://example.org/", "example.org"),
        ("https://me@example.org:8443/an%20album/?page=2#top", "example.org/an album?page=2"),
        ("https://xn--mnchen-3ya.de/stra%C3%9Fe", "münchen.de/straße"),
        ("http://127.0.0.1/a", "127.0.0.1/a"),
        ("https://example.org/%E4%B8%80", "example.org/一"),
        ("https://example.org/a%0Ab", "example.org/a%0Ab"),
        ("mailto:me@example.org?subject=hi", "me@example.org"),
        ("tel:+31201234567", "+31201234567"),
    ] {
        assert_eq!(Address::spoken(written), said, "{written}");
    }
}

#[test]
fn a_site_is_at_its_own_name_under_the_domain_and_at_no_other() {
    let domain: Address = "https://uses.ink".parse().unwrap();
    let holds = |host: &str| domain.holds(&"wren".parse().unwrap(), host);
    assert!(holds("wren.uses.ink") && holds("Wren.Uses.INK."));
    for other in ["uses.ink", "robin.uses.ink", "a.wren.uses.ink", "wren.uses.ink.test", "wren", ""] {
        assert!(!holds(other), "{other}");
    }
}
