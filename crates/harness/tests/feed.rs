//! A feed stays small however long a writer has been at it.

#![cfg(test)]

use std::num::NonZeroU32;

use ink_harness::Case;
use percent_encoding::percent_decode_str;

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
fn an_avif_wider_than_any_copy_is_in_the_feed_as_it_was_sent_with_its_description() {
    let first = Case::new("an avif").host(|host| host.shrink.widths = copies(32)).picture("a.png", 64, 32);
    let built = first.file("2026-10-01-a.md", "![](a.png)\n").build();
    let avif = built.served("/a.png-32w.avif").bytes.to_vec();
    let case = Case::new("an avif sent").host(|host| host.shrink.widths = copies(16)).bytes("canal.avif", &avif);
    let built = case.file("2026-10-01-ride.md", "![the canal](canal.avif)\n").build();
    let content = built.feed().remove(0).content;
    let img = r#"<img src="https://wren.uses.ink/canal.avif" alt="the canal" width="16" height="8">"#;
    assert!(content.contains(img), "{content}");
}

fn copies(width: u32) -> Vec<NonZeroU32> {
    NonZeroU32::new(width).into_iter().collect()
}

#[test]
fn a_mail_address_in_me_ends_each_entry_and_the_subject_is_the_title_whole() {
    let title = "Salt & why? 塩の話 🚲";
    let case = Case::new("a reply").file("_ink.toml", "me = [\"wren@example.org\"]\n");
    let built = case.file("2026-10-01-salt.md", &format!("# {title}\n\nSalt.\n")).build();
    let content = built.feed().remove(0).content;
    let link = content.split(r#"<a href="mailto:"#).nth(1).unwrap();
    let (link, words) = link.split_once("\">").unwrap();
    assert!(words.starts_with("reply by mail</a></p>"), "{words}");
    let (to, subject) = link.split_once("?subject=").unwrap();
    let decoded = |part: &str| percent_decode_str(part).decode_utf8().unwrap().into_owned();
    assert_eq!(decoded(to), "wren@example.org");
    assert_eq!(decoded(subject), format!("re: {title}"));
    let page = String::from_utf8_lossy(&built.served("/salt/").bytes).into_owned();
    assert!(page.contains(link) && !page.contains("wren@example.org") && !content.contains("wren@example.org"));
}

/// What a feed shows of a text is drawn once and kept, so all that decides it has to be what it is kept by. A drawing is
/// shown no wider than the narrowest copy the host makes, and nothing else about it says how wide that is.
#[test]
fn a_kept_feed_text_is_drawn_again_for_a_host_with_narrower_copies() {
    let drawing =
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="16"><rect width="32" height="16"/></svg>"#;
    let case = Case::new("narrower copies").host(|host| host.shrink.widths = copies(64)).file("a.svg", drawing);
    let built = case.file("2026-10-01-ride.md", "![a drawing](a.svg)\n").build();
    assert!(built.feed().remove(0).content.contains(r#"width="32" height="16""#));
    let narrowed = built.then().host(|host| host.shrink.widths = copies(16)).build();
    let content = narrowed.feed().remove(0).content;
    assert!(content.contains(r#"width="16" height="8""#), "{content}");
}
