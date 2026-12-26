use crate::front::Found;
use crate::front::Fronts;
use crate::front::State;
use crate::writers::Writers;
use axum::http::StatusCode;

use super::{BLOG, Host, handle};

#[tokio::test(flavor = "multi_thread")]
async fn a_name_is_served_only_once_its_cname_leads_to_the_writer() {
    let host = Host::new();
    host.add("wren", BLOG);
    assert_eq!(host.asked(BLOG), StatusCode::NOT_FOUND, "a wish is not enough");
    assert_eq!(host.look("wren").await, (Some(State::Waiting), Some(Found::Nothing)));
    host.zone.address(BLOG, &["192.0.2.9"]);
    assert_eq!(host.look("wren").await.1, Some(Found::Address));
    for (to, found) in [
        ("pages.example.net", Found::Elsewhere("pages.example.net".to_owned())),
        ("uses.ink", Found::Elsewhere("uses.ink".to_owned())),
        ("robin.uses.ink", Found::Another(handle("robin"))),
    ] {
        host.zone.point(BLOG, to);
        assert_eq!(host.look("wren").await, (Some(State::Waiting), Some(found)), "{to}");
        assert_eq!(host.asked(BLOG), StatusCode::NOT_FOUND);
    }
    // A chain that ends at the writer counts.
    host.zone.point(BLOG, "sites.example.com");
    host.zone.point("sites.example.com", "wren.uses.ink");
    assert_eq!(host.look("wren").await, (Some(State::Live), None));
    assert_eq!((host.served("wren").as_deref(), host.asked(BLOG)), (Some(BLOG), StatusCode::OK));
    for name in ["other.example.com", "wren.uses.ink", "uses.ink", "", "1.2.3.4"] {
        assert_eq!(host.asked(name), StatusCode::NOT_FOUND, "{name}");
    }
    assert_eq!(host.proof.ask("name=blog.example.com"), StatusCode::NOT_FOUND);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_cname_loop_ends() {
    let host = Host::new();
    host.zone.point(BLOG, "a.example.com");
    host.zone.point("a.example.com", BLOG);
    host.add("wren", BLOG);
    assert!(matches!(host.look("wren").await.1, Some(Found::Elsewhere(_))));
}

#[tokio::test(flavor = "multi_thread")]
async fn nobody_takes_a_name_that_still_points_at_another_writer() {
    let host = Host::new();
    host.zone.point(BLOG, "wren.uses.ink");
    host.add("wren", BLOG);
    assert_eq!(host.look("wren").await.0, Some(State::Live));
    host.add("robin", BLOG);
    assert_eq!(host.look("robin").await, (Some(State::Waiting), Some(Found::Another(handle("wren")))));
    assert_eq!(host.served("wren").as_deref(), Some(BLOG));
    // Wren leaves: the record stays, and names a handle nobody gets again.
    Fronts::new(host.layout.clone()).release(&handle("wren")).unwrap();
    assert_eq!(host.look("robin").await.0, Some(State::Waiting));
    assert_eq!(host.asked(BLOG), StatusCode::NOT_FOUND);
    // The owner of the zone gives it to robin, and it is robin's.
    host.zone.point(BLOG, "robin.uses.ink");
    assert_eq!(host.look("robin").await.0, Some(State::Live));
}

#[tokio::test(flavor = "multi_thread")]
async fn whoever_the_record_names_takes_the_name_from_one_who_had_it() {
    let host = Host::new();
    host.zone.point(BLOG, "wren.uses.ink");
    host.add("wren", BLOG);
    host.look("wren").await;
    host.zone.point(BLOG, "robin.uses.ink");
    host.add("robin", BLOG);
    assert_eq!(host.look("robin").await.0, Some(State::Live));
    assert_eq!((host.served("wren"), host.served("robin").as_deref()), (None, Some(BLOG)));
}

#[tokio::test(flavor = "multi_thread")]
async fn closing_a_writer_frees_their_name() {
    let host = Host::new();
    let writers = Writers::new(host.layout.clone());
    let key = russh::keys::PrivateKey::from(russh::keys::ssh_key::private::Ed25519Keypair::from_seed(&[7; 32]));
    let account = crate::keys::Account { handle: handle("wren"), key: key.public_key().clone() };
    host.layout.claim().unwrap().bring().unwrap();
    writers.admit(&account).unwrap();
    host.zone.point(BLOG, "wren.uses.ink");
    host.add("wren", BLOG);
    host.look("wren").await;
    writers.close(&handle("wren")).unwrap();
    assert_eq!((host.asked(BLOG), host.proof.fronts.list().unwrap().there.len()), (StatusCode::NOT_FOUND, 0));
}

/// As a backup has it that read the names before they left and the rest after.
#[tokio::test(flavor = "multi_thread")]
async fn a_name_whose_owner_has_it_no_more_is_free_at_the_next_start() {
    let host = Host::new();
    let fronts = &host.proof.fronts;
    let name: model::Front = BLOG.parse().unwrap();
    host.zone.point(BLOG, "wren.uses.ink");
    host.add("wren", BLOG);
    host.look("wren").await;
    assert!(fronts.free().unwrap().there.is_empty() && fronts.holder(&name).unwrap().is_some());
    fronts.release(&handle("wren")).unwrap();
    fronts.hold(&name, &handle("wren")).unwrap();
    assert_eq!(fronts.free().unwrap().there, std::slice::from_ref(&name));
    assert_eq!(fronts.held().unwrap(), 0);
    // One that cannot be read is said, and is not taken from anyone.
    fronts.hold(&name, &handle("wren")).unwrap();
    std::fs::write(host.layout.book(&handle("wren")), "{").unwrap();
    let freed = fronts.free().unwrap();
    assert_eq!((freed.there.len(), freed.bad.len(), fronts.held().unwrap()), (0, 1, 1));
}

#[test]
fn a_start_beside_a_look_that_has_just_proven_a_name_keeps_it() {
    let host = Host::new();
    host.add("wren", BLOG);
    let (wren, name): (_, model::Front) = (handle("wren"), BLOG.parse().unwrap());
    let fronts = &host.proof.fronts;
    // The look, between the file of the name and the book that says it is served.
    let look = fronts.change().unwrap();
    fronts.hold(&name, &wren).unwrap();
    std::thread::scope(|scope| {
        let start = scope.spawn(|| fronts.free().unwrap().there);
        std::thread::sleep(std::time::Duration::from_millis(100));
        let mut book = fronts.book(&wren).unwrap();
        book.tie.as_mut().unwrap().state = State::Live;
        fronts.keep(&wren, &book).unwrap();
        drop(look);
        assert_eq!(start.join().unwrap(), []);
    });
    assert_eq!(fronts.holder(&name).unwrap(), Some(wren));
}
