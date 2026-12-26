//! What a writer hears of those who read them.

use axum::http::{HeaderName, HeaderValue, Method, header};
use serde_json::{Value, json};

use crate::seat::Seat;
use crate::town::Town;

/// Someone asks for something of wren's and says this of themselves.
pub fn ask(town: &Town, path: &str, more: &[(HeaderName, &'static str)]) {
    let headers = [(header::HOST, "wren.localhost")].iter().chain(more).cloned().collect::<Vec<_>>();
    let headers = headers.into_iter().map(|(name, value)| (name, HeaderValue::from_static(value)));
    town.runtime.block_on(town.web.answer(&Method::GET, headers.collect(), path.parse().unwrap()));
}

/// So many reads in June 1969, and on these days of the December after it, as the server keeps them.
fn series(june: u64, december: &[(usize, u64)]) -> Value {
    let mut days = [0; 31];
    for (day, count) in december {
        days[day - 1] = *count;
    }
    let last: u64 = days.iter().sum();
    let best = december.iter().max_by_key(|(_, count)| *count).unwrap();
    json!({
        "since": if june > 0 { "1969-06-01".to_owned() } else { format!("1969-12-{:02}", december[0].0) },
        "all": june + last,
        "best": if june > 0 { json!(["1969-06-01", june]) } else { json!([format!("1969-12-{:02}", best.0), best.1]) },
        "days": [["1969-12-01", days]],
        "months": [["1969-06-01", [june, 0, 0, 0, 0, 0, last]]],
    })
}

/// A site with a past, and readers today.
fn town() -> Town {
    let town = Town::new();
    for name in ["hi.md", "b.md", "1969-12-01-gears.md"] {
        assert!(town.ssh("wren", &[name], b"Hi.\n").ok());
    }
    let none = json!([]);
    let nothing = json!({"since": null, "all": 0, "best": null, "days": none, "months": none});
    let past = json!({
        "anew": null,
        "site": series(385, &[(5, 20), (6, 1), (10, 4), (20, 9), (31, 2)]),
        "hours": none,
        "pages": [
            ["/", series(385, &[(10, 4), (20, 9), (31, 2)])],
            ["/gears/", series(0, &[(5, 20), (6, 1)])],
            ["/hello/", series(3, &[(1, 0)])],
        ],
        "from": [["google.com", series(74, &[(20, 6)])]],
        "own": nothing,
        "unsaid": series(311, &[(5, 20), (6, 1), (10, 4), (20, 3), (31, 2)]),
        "other": nothing,
        "links": [],
        "lost": [],
        "missed": nothing,
        "feeds": [],
    });
    std::fs::write(town.layout.reads(&"wren".parse().unwrap()), past.to_string()).unwrap();
    for _ in 0..10 {
        ask(&town, "/hi/", &[(header::REFERER, "https://news.test/")]);
    }
    ask(&town, "/b/", &[(header::REFERER, "http://wren.localhost/")]);
    ask(&town, "/hi/", &[(header::REFERER, "https://lobste.rs/")]);
    ask(&town, "/hello/", &[(header::REFERER, "https://news.test/")]);
    ask(&town, "/hello/", &[(header::REFERER, "https://lobste.rs/")]);
    ask(&town, "/helo/", &[(header::REFERER, "https://news.test/")]);
    ask(&town, "/helo/", &[]);
    ask(&town, "/feed.xml", &[(header::USER_AGENT, "Feedly/1.0 (+http://feedly.com; 12 subscribers)")]);
    town
}

#[test]
fn stats_say_which_pages_are_read_and_from_where() {
    let town = town();
    let said = |words: &[&str]| {
        let done = town.ssh("wren", words, b"");
        assert!(done.ok(), "{words:?}: {}", done.err);
        done.out
    };
    insta::assert_snapshot!("stats", said(&["stats"]));
    insta::assert_snapshot!("stats-page", said(&["stats", "hi.md"]));
    for part in ["pages", "from", "feed", "lost"] {
        insta::assert_snapshot!(format!("stats-{part}"), said(&["stats", part]));
    }
    insta::assert_snapshot!("stats-csv", said(&["stats", "--csv", "7d"]));
    assert_eq!(said(&["stats", "/hi/"]), said(&["stats", "hi.md"]), "a page by its address or its file");
    let status = said(&[]);
    assert!(status.contains("48 reads in 30 days"), "{status}");
}

#[test]
fn a_link_that_is_mended_is_lost_no_more_and_what_is_not_there_is_said() {
    let town = town();
    assert!(town.ssh("wren", &["stats", "lost"], b"").out.contains("/hello/"));
    assert!(town.ssh("wren", &["b.md"], b"---\naliases: [/hello/]\n---\nHi.\n").ok());
    let lost = town.ssh("wren", &["stats", "lost"], b"").out;
    assert!(!lost.contains("/hello/") && lost.contains("any you never had"), "{lost}");
    for (asked, says) in
        [("nope.md", "nothing of yours is at nope.md"), ("fortnight", "stats has no fortnight"), ("200d", "12m")]
    {
        let done = town.ssh("wren", &["stats", asked], b"");
        assert!(!done.ok() && done.err.contains(says), "{asked}: {}", done.err);
    }
}

#[test]
fn a_file_the_list_has_no_room_for_is_asked_for_by_its_address() {
    let town = Town::with(|host| host.worker.report = 100);
    for n in 10..30 {
        assert!(town.ssh("wren", &[&format!("n{n}.md")], b"Hi.\n").ok());
    }
    assert!(town.ssh("wren", &["stats", "n10.md"], b"").out.contains("/n10/"));
    let left = town.ssh("wren", &["stats", "n29.md"], b"");
    assert!(!left.ok() && left.err.contains("too many files to look n29.md up"), "{}", left.err);
    assert!(town.ssh("wren", &["stats", "/n29/"], b"").out.contains("/n29/"));
}

#[test]
fn one_nobody_read_is_told_what_to_do() {
    let none = Town::new().ssh("wren", &["stats"], b"");
    assert!(none.ok() && none.out.contains("nobody has opened"), "{}", none.err);
}

#[test]
fn a_writer_goes_through_the_numbers_with_a_few_keys() {
    let town = town();
    let mut seat = Seat::new(&town, "wren", "xterm-256color");
    insta::assert_snapshot!("visit-stats", seat.press("3").see("read most"));
    seat.press("t").see("in 90 days");
    seat.press("\r").see("q back");
    seat.press("qtt").see("since June 1, 1969");
    seat.press("\x1b[F\r").see("aliases");
}
