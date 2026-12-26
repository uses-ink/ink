//! A JPEG a feed has shown is in mails that are out: it keeps its address, however full the site.

#![cfg(test)]

use std::num::NonZeroU32;

use disk::{Boot, Folder, Pack, Squeeze};
use ink_harness::{Case, Law, Outcome};
use model::Tells;
use site::{Build, Built, Cache, Scan};

const JPEG: &str = "/canal.png-16w.jpg";

/// A post with a wide picture, on a host whose copies are narrower.
fn ride(name: &str) -> Case {
    let case = Case::new(name).host(|host| host.shrink.widths = NonZeroU32::new(16).into_iter().collect());
    case.picture("canal.png", 32, 16).file("2026-10-01-ride.md", "![the canal](canal.png)\n")
}

/// The bytes of all files of a site.
fn whole<L: Law>(built: &Outcome<L>) -> u64 {
    built.built().artifacts.iter().map(|(_, file)| file.bytes.len() as u64).sum()
}

/// The most a site may take for this one to be half a JPEG too large.
fn short<L: Law>(built: &Outcome<L>, jpeg: &str) -> u64 {
    whole(built) - built.served(jpeg).bytes.len() as u64 / 2
}

/// A mail that was sent shows its pictures from the site for as long as somebody keeps it.
#[test]
fn a_post_the_feed_no_longer_has_keeps_the_jpeg_it_was_mailed_with() {
    let built = ride("an old post").build();
    assert!(built.served(JPEG).bytes.starts_with(&[0xff, 0xd8]));
    let mut case = built.then();
    for day in 2..=31 {
        case = case.file(&format!("2026-10-{day:02}-new.md"), "More.\n");
    }
    let built = case.build();
    assert!(!built.feed().iter().any(|entry| entry.content.contains("canal")));
    assert!(built.served(JPEG).bytes.starts_with(&[0xff, 0xd8]));
}

#[test]
fn a_site_with_no_room_for_a_new_jpeg_is_published_with_the_picture_as_it_was_sent() {
    let room = short(&ride("room").build(), JPEG);
    let built = ride("no room").host(move |host| host.limits.output = room).build();
    built.lacks(JPEG);
    let content = built.feed().remove(0).content;
    assert!(content.contains(r#"<img src="https://wren.uses.ink/canal.png""#), "{content}");
}

/// A build from nothing knows of no mails, so it is not the same as one after another, which the laws would ask.
#[test]
fn a_published_jpeg_stays_when_the_site_fills_up_and_a_new_one_is_left_out() {
    let case = ride("filling up").laws(()).build().then();
    let case = case.picture("boat.png", 32, 16).file("2026-10-02-sail.md", "![a boat](boat.png)\n");
    let room = short(&case.clone().build(), "/boat.png-16w.jpg");
    let built = case.host(move |host| host.limits.output = room).build();
    assert!(built.served(JPEG).bytes.starts_with(&[0xff, 0xd8]));
    built.lacks("/boat.png-16w.jpg");
}

#[test]
fn a_site_too_large_with_the_jpegs_it_published_is_refused() {
    let built = ride("too large").build();
    let room = whole(&built) - 1;
    let refusal = built.then().host(move |host| host.limits.output = room).fails();
    assert!(format!("{refusal}").contains("site.limit.output"), "{refusal}");
}

fn build(case: &Case, cache: &mut Cache, output: u64) -> Built {
    let mut host = case.plan().host();
    host.limits.output = output;
    let tree = Folder::new(case.root()).read(Scan::new(host.limits)).unwrap();
    Build::new(host).run(&tree, cache).unwrap()
}

/// What a server does between two builds: the record goes to the disk and is read back. A report that tells all,
/// as if for the first time, forgets none of it.
#[test]
fn what_was_published_is_still_known_after_a_save_and_a_load() {
    let case = ride("saved").file("2026-10-02-more.md", "More.\n");
    let mut cache = Cache::default();
    let first = build(&case, &mut cache, u64::MAX);
    let size = |built: &Built| built.artifacts.iter().map(|(_, file)| file.bytes.len() as u64).sum::<u64>();
    let jpeg = first.artifacts.get(&JPEG.parse().unwrap()).unwrap().bytes.len() as u64;
    let room = size(&first) - jpeg / 2;

    // The post is gone for a build, and then sent again.
    let case = case.remove("2026-10-01-ride.md");
    assert!(build(&case, &mut cache, u64::MAX).artifacts.get(&JPEG.parse().unwrap()).is_none());
    let folder = tempfile::tempdir().unwrap();
    let folder = camino::Utf8Path::from_path(folder.path()).unwrap();
    let open = || Pack::open(folder, Squeeze { brotli: 1, gzip: 1 }, Boot::now()).unwrap();
    let mut pack = open();
    pack.take(first.artifacts).unwrap();
    pack.settle(cache.last()).unwrap();
    let case = case.file("2026-10-01-ride.md", "![the canal](canal.png)\n");

    drop(pack);
    let loaded = open().record().unwrap();
    let mut cache = Cache::default().after(loaded).telling(Tells::All);
    // With no room for it, a JPEG that was forgotten would be left out, and one that is known stops the build.
    let mut host = case.plan().host();
    host.limits.output = room;
    let tree = Folder::new(case.root()).read(Scan::new(host.limits)).unwrap();
    assert!(Build::new(host).run(&tree, &mut cache).is_err());
    assert!(build(&case, &mut cache, u64::MAX).artifacts.get(&JPEG.parse().unwrap()).is_some());
}

#[test]
fn a_build_nobody_hears_promises_its_jpegs_and_leaves_its_news() {
    let case = ride("unheard").remove("2026-10-01-ride.md").file("2026-10-02-more.md", "More.\n");
    let mut cache = Cache::default();
    build(&case, &mut cache, u64::MAX);
    let case = case.file("2026-10-01-ride.md", "![the canal](canal.png)\n");
    for tells in [Tells::Nobody, Tells::All] {
        cache = cache.telling(tells);
        build(&case, &mut cache, u64::MAX);
    }
    let record = cache.last().unwrap();
    assert!(record.promised(&"canal.png".parse().unwrap(), &JPEG.parse().unwrap()));
    let mut cache = cache.telling(Tells::News);
    let told = |built: &Built| built.report.news().0.next().is_some();
    assert!(told(&build(&case, &mut cache, u64::MAX)));
    assert!(!told(&build(&case, &mut cache, u64::MAX)));
}

#[test]
fn a_kept_feed_text_is_drawn_again_once_the_jpeg_is_there() {
    let room = short(&ride("room").build(), JPEG);
    let without = ride("a jpeg that comes");
    let all = without.plan().host().limits.output;
    let without = without.host(move |host| host.limits.output = room).build();
    assert!(without.feed().remove(0).content.contains(r#"/canal.png""#));
    let with = without.then().host(move |host| host.limits.output = all).build();
    let content = with.feed().remove(0).content;
    assert!(content.contains(r#"src="https://wren.uses.ink/canal.png-16w.jpg""#), "{content}");
}

/// The first picture of a post stands beside a link to it and has one all the same, so it is the second that shows this.
#[test]
fn a_site_with_no_feed_has_no_jpeg_for_it() {
    let case = ride("no feed").picture("boat.png", 32, 16).file("_ink.toml", "feed = false\n");
    let case = case.file("2026-10-01-ride.md", "![the canal](canal.png)\n\n![a boat](boat.png)\n");
    case.build().lacks("/boat.png-16w.jpg");
}
