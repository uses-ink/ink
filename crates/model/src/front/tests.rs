use super::{Front, FrontError};

fn read(text: &str) -> Result<String, FrontError> {
    text.parse::<Front>().map(|front| front.to_string())
}

#[test]
fn a_name_is_kept_as_ascii_in_lowercase() {
    assert_eq!(read("Blog.Example.COM."), Ok("blog.example.com".to_owned()));
    assert_eq!(read("blog.bücher.example"), Ok("blog.xn--bcher-kva.example".to_owned()));
    let shown = "blog.bücher.example".parse::<Front>().unwrap().shown();
    assert_eq!(shown, "blog.bücher.example (blog.xn--bcher-kva.example)");
    assert_eq!("blog.example.com".parse::<Front>().unwrap().shown(), "blog.example.com");
}

#[test]
fn what_is_no_name_a_site_can_be_at_is_refused() {
    for text in [
        "",
        "a b.example.com",
        "https://user@blog.example.com",
        "ftp://blog.example.com",
        "co.uk",
        "blog.example.com/x",
        "blog.example.com:443",
        "*.example.com",
        "-a.example.com",
        "a..example.com",
        "_ink.example.com",
        "com",
        "blog%2e.example.com",
    ] {
        assert_eq!(read(text), Err(FrontError::Shape), "{text:?}");
    }
    let long = format!("{}.example.com", "a".repeat(64));
    assert_eq!(read(&long), Err(FrontError::Shape));
    for text in ["127.0.0.1", "[::1]", "0x7f.1"] {
        assert!(matches!(read(text), Err(FrontError::Number | FrontError::Shape)), "{text:?}");
    }
}

#[test]
fn ink_s_own_names_and_those_that_read_like_them_are_refused() {
    let ink = "https://uses.ink".parse().unwrap();
    let outside = |text: &str| text.parse::<Front>().unwrap().outside(&ink);
    for text in ["wren.uses.ink", "a.b.uses.ink", "www.uses.ink"] {
        assert_eq!(outside(text), Err(FrontError::Ours(text.to_owned())));
    }
    assert_eq!(outside("uses.ink.example.net"), Err(FrontError::Alike("uses.ink.example.net".to_owned())));
    assert_eq!(outside("blog.example.com"), Ok(()));
    assert_eq!(outside("blog.misuses.ink"), Ok(()));
}

#[test]
fn a_name_has_those_above_it() {
    let front: Front = "a.blog.example.com".parse().unwrap();
    assert_eq!(front.up().collect::<Vec<_>>(), ["a.blog.example.com", "blog.example.com", "example.com"]);
    assert_eq!(front.parent(), "blog.example.com");
}

#[test]
fn the_name_that_was_bought_is_known_and_its_twin() {
    let front = |text: &str| text.parse::<Front>().unwrap();
    for (name, apex, label, twin) in [
        ("example.com", "example.com", "@", Some("www.example.com")),
        ("www.example.co.uk", "example.co.uk", "www", Some("example.co.uk")),
        ("example.co.uk", "example.co.uk", "@", Some("www.example.co.uk")),
        ("blog.example.com", "example.com", "blog", None),
        ("www.blog.example.com", "example.com", "www.blog", None),
    ] {
        let read = front(name);
        assert_eq!((read.apex(), read.label(), read.twin()), (apex, label, twin.map(front)), "{name}");
        assert_eq!(read.bare(), apex == name, "{name}");
    }
    assert_eq!(read("https://Blog.Example.com/a/b?c"), Ok("blog.example.com".to_owned()));
}

#[test]
fn only_the_name_as_it_is_kept_is_taken_from_a_stranger() {
    assert!(Front::sent("blog.example.com").is_some());
    for text in [
        "BLOG.example.com",
        "blog.example.com.",
        "bl\u{ad}og.example.com",
        "\u{ff42}log.example.com",
        "http://blog.example.com",
    ] {
        assert_eq!(Front::sent(text), None, "{text:?}");
    }
    assert_eq!(read(&format!("{}example.com", "a.".repeat(9))), Err(FrontError::Shape));
}

#[test]
fn a_public_ending_is_nobodys_name_and_a_name_under_it_is_bare() {
    for text in ["co.uk", "github.io"] {
        assert_eq!(read(text), Err(FrontError::Shape), "{text}");
    }
    for text in ["alice.github.io", "example.co.uk"] {
        assert!(text.parse::<Front>().unwrap().bare(), "{text}");
    }
}
