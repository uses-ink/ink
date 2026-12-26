//! A feed stays small however long a writer has been at it.

#![cfg(test)]

use std::num::NonZeroU32;

use ink_harness::Case;

#[test]
fn a_feed_has_the_newest_posts_only() {
    let days = (1..=31).map(|day| (format!("2026-10-{day:02}-day-{day}.md"), format!("# Day {day}\n\nx\n")));
    let case = days.fold(Case::new("a long feed"), |case, (name, text)| case.file(&name, &text));
    let titles: Vec<String> = case.build().feed().into_iter().map(|item| item.title).collect();
    let newest: Vec<String> = (2..=31).rev().map(|day| format!("Day {day}")).collect();
    assert_eq!(titles, newest);
}

/// ink reads no AVIF, so the one here is a copy it made itself, sent back to a host whose copies are narrower.
#[test]
fn an_avif_wider_than_any_copy_is_its_words_in_the_feed_and_leads_to_its_post() {
    let first = Case::new("an avif").host(|host| host.shrink.widths = copies(32)).picture("a.png", 64, 32);
    let built = first.file("2026-10-01-a.md", "![](a.png)\n").build();
    let avif = built.served("/a.png-32w.avif").bytes.to_vec();
    let case = Case::new("an avif sent").host(|host| host.shrink.widths = copies(16)).bytes("canal.avif", &avif);
    let post = "![the canal](canal.avif)\n\n![](canal.avif)\n\n[![to about](canal.avif)](about.md)\n";
    let built = case.file("2026-10-01-ride.md", post).file("about.md", "Me.\n").build();
    let content = built.feed().remove(0).content;
    let page = "https://wren.uses.ink/ride/";
    assert!(!content.contains("<img"), "{content}");
    assert!(content.contains(&format!(r#"<a href="{page}">the canal</a>"#)), "{content}");
    assert!(content.contains(&format!(r#"<a href="{page}">canal.avif</a>"#)), "{content}");
    assert!(content.contains(r#"<a href="https://wren.uses.ink/about/">to about</a>"#), "{content}");
    // The page shows it, and so does the feed of a host whose copies are as wide.
    assert!(String::from_utf8_lossy(&built.served("/ride/").bytes).contains(r#"src="/canal.avif""#));
    let wide = built.then().host(|host| host.shrink.widths = copies(32)).build();
    assert!(wide.feed().remove(0).content.contains(r#"<img src="https://wren.uses.ink/canal.avif""#));
}

fn copies(width: u32) -> Vec<NonZeroU32> {
    NonZeroU32::new(width).into_iter().collect()
}

/// A mail that was sent shows its pictures from the site for as long as somebody keeps it.
#[test]
fn a_post_the_feed_no_longer_has_keeps_the_jpeg_it_was_mailed_with() {
    let mut case = Case::new("an old post").host(|host| host.shrink.widths = copies(16)).picture("canal.png", 32, 16);
    case = case.file("2020-01-01-old.md", "![the canal](canal.png)\n");
    let built = case.build();
    assert!(built.served("/canal.png-16w.jpg").bytes.starts_with(&[0xff, 0xd8]));
    let mut case = built.then();
    for day in 1..=31 {
        case = case.file(&format!("2021-01-{day:02}-new.md"), "More.\n");
    }
    let built = case.build();
    assert!(!built.feed().iter().any(|entry| entry.content.contains("canal")));
    assert!(built.served("/canal.png-16w.jpg").bytes.starts_with(&[0xff, 0xd8]));
}

/// A host limits how large a finished site is, and the JPEG is the one thing on it that the site can do without.
#[test]
fn a_site_with_no_room_for_the_jpeg_is_published_with_the_picture_as_it_was_sent() {
    let case = Case::new("no room").host(|host| host.shrink.widths = copies(16)).picture("canal.png", 32, 16);
    let built = case.file("2026-10-01-ride.md", "![the canal](canal.png)\n").build();
    let jpeg = built.served("/canal.png-16w.jpg").bytes.len();
    let whole: usize = built.built().artifacts.iter().map(|(_, file)| file.bytes.len()).sum();
    let room = u64::try_from(whole - jpeg / 2).unwrap();
    let built = built.then().host(move |host| host.limits.output = room).build();
    built.lacks("/canal.png-16w.jpg");
    let content = built.feed().remove(0).content;
    assert!(content.contains(r#"<img src="https://wren.uses.ink/canal.png""#), "{content}");
}
