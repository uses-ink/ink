use axum::http::StatusCode;

use super::{BLOG, DAY, HOUR, Host, clock, handle, pass};
use crate::front::{Found, Kind, State};

const APEX: &str = "example.com";
const WWW: &str = "www.example.com";
const OURS: &str = "192.0.2.1";

/// A host whose writers' names are at [`OURS`], and a zone where `APEX` names `who` and leads here.
fn pointed(who: &str) -> Host {
    let host = Host::new();
    for site in ["wren.uses.ink", "robin.uses.ink"] {
        host.zone.address(site, &[OURS, "2001:db8::1"]);
    }
    host.zone.address(APEX, &[OURS]);
    host.zone.say("_ink.example.com", &[&format!("{who}.uses.ink.")]);
    host
}

#[tokio::test(flavor = "multi_thread")]
async fn a_bare_name_needs_the_record_that_names_its_writer_and_addresses_of_ours_at_every_look() {
    let host = pointed("wren");
    host.zone.address(APEX, &[]);
    host.zone.say("_ink.example.com", &[]);
    host.add("wren", APEX);
    assert_eq!(host.look("wren").await.1, Some(Found::Nothing));
    host.zone.address(APEX, &[OURS]);
    assert_eq!(host.look("wren").await.1, Some(Found::Unnamed), "addresses alone name nobody");
    host.zone.address(APEX, &[]);
    host.zone.say("_ink.example.com", &["wren.uses.ink"]);
    assert_eq!(host.look("wren").await.1, Some(Found::Unpointed), "the TXT record alone never serves");
    host.zone.address(APEX, &[OURS, "198.51.100.7"]);
    let stray = Found::Strays(vec!["198.51.100.7".parse().unwrap()]);
    assert_eq!(host.look("wren").await, (Some(State::Waiting), Some(stray)));
    assert_eq!(host.asked(APEX), StatusCode::NOT_FOUND);
    host.zone.address(APEX, &[OURS]);
    assert_eq!(host.look("wren").await, (Some(State::Live), None));
    assert_eq!(host.asked(APEX), StatusCode::OK);
    for break_it in [
        |host: &Host| host.zone.say("_ink.example.com", &[]),
        |host: &Host| {
            host.zone.address(APEX, &["198.51.100.7"]);
        },
    ] {
        break_it(&host);
        host.look("wren").await;
        pass(4 * HOUR);
        assert_eq!(host.look("wren").await.0, Some(State::Quiet));
        host.zone.say("_ink.example.com", &["wren.uses.ink"]);
        host.zone.address(APEX, &[OURS]);
        assert_eq!(host.look("wren").await.0, Some(State::Live));
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn of_two_records_naming_two_writers_the_one_served_stays_and_else_neither_is() {
    let host = pointed("wren");
    host.add("wren", APEX);
    host.look("wren").await;
    host.add("robin", APEX);
    for both in [["wren.uses.ink", "robin.uses.ink"], ["robin.uses.ink", "wren.uses.ink"]] {
        host.zone.say("_ink.example.com", &both);
        assert_eq!(host.look("wren").await, (Some(State::Live), None));
        assert_eq!(host.look("robin").await.1, Some(Found::Another(handle("wren"))));
    }
    let host = pointed("wren");
    host.zone.say("_ink.example.com", &["robin.uses.ink", "wren.uses.ink"]);
    for who in ["wren", "robin"] {
        host.add(who, APEX);
        assert_eq!(host.look(who).await, (Some(State::Waiting), Some(Found::Several)), "{who}");
    }
    assert_eq!(host.asked(APEX), StatusCode::NOT_FOUND);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_bare_name_sold_on_goes_to_whoever_the_new_record_names() {
    let host = pointed("wren");
    host.add("wren", APEX);
    host.look("wren").await;
    host.zone.say("_ink.example.com", &["robin.uses.ink"]);
    host.add("robin", APEX);
    assert_eq!(host.look("robin").await.0, Some(State::Live));
    assert_eq!((host.served("wren"), host.served("robin").as_deref()), (None, Some(APEX)));
}

#[tokio::test(flavor = "multi_thread")]
async fn the_other_name_of_a_pair_is_sent_to_the_one_added() {
    let host = pointed("wren");
    host.add("wren", APEX);
    host.look("wren").await;
    assert_eq!(host.asked(WWW), StatusCode::NOT_FOUND);
    host.zone.point(WWW, "wren.uses.ink");
    host.look("wren").await;
    let whose = |name: &str| host.proof.fronts.whose(&name.parse().unwrap()).unwrap();
    assert_eq!(whose(WWW), Some((handle("wren"), Some(APEX.parse().unwrap()))));
    assert_eq!((whose(APEX), host.asked(WWW)), (Some((handle("wren"), None)), StatusCode::OK));
    // Turned round: the www name is where the site is, once it was asked for.
    host.add("wren", WWW);
    host.look("wren").await;
    assert_eq!(host.served("wren").as_deref(), Some(WWW));
    host.look("wren").await;
    assert_eq!(whose(APEX), Some((handle("wren"), Some(WWW.parse().unwrap()))));
    host.zone.say("_ink.example.com", &[]);
    host.look("wren").await;
    assert_eq!((host.served("wren").as_deref(), whose(APEX)), (Some(WWW), None));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_record_made_with_the_name_written_twice_is_said() {
    let host = Host::new();
    host.zone.point("blog.example.com.example.com", "wren.uses.ink");
    host.zone.say("_ink.example.com.example.com", &["wren.uses.ink"]);
    host.add("wren", BLOG);
    assert_eq!(host.look("wren").await.1, Some(Found::Doubled("blog.example.com.example.com".to_owned())));
    host.add("wren", APEX);
    assert_eq!(host.look("wren").await.1, Some(Found::Doubled("_ink.example.com.example.com".to_owned())));
}

#[tokio::test(flavor = "multi_thread")]
async fn another_name_takes_the_served_ones_place_only_once_it_is_proven() {
    let host = Host::new();
    host.zone.point(BLOG, "wren.uses.ink");
    host.add("wren", BLOG);
    host.look("wren").await;
    host.add("wren", "notes.example.com");
    assert_eq!(host.look("wren").await, (Some(State::Waiting), Some(Found::Nothing)));
    assert_eq!((host.served("wren").as_deref(), host.asked(BLOG)), (Some(BLOG), StatusCode::OK));
    host.zone.point("notes.example.com", "wren.uses.ink");
    host.look("wren").await;
    assert_eq!(host.served("wren").as_deref(), Some("notes.example.com"));
    assert_eq!(host.asked(BLOG), StatusCode::NOT_FOUND);
    // One wished for is given up by its name alone, and a slip takes nothing down.
    host.add("wren", BLOG);
    assert!(host.proof.remove(&handle("wren"), Some("other.example.com")).unwrap().is_none());
    assert!(host.proof.remove(&handle("wren"), Some(BLOG)).unwrap().is_some());
    assert_eq!(host.served("wren").as_deref(), Some("notes.example.com"));
}

#[tokio::test(flavor = "multi_thread")]
async fn what_the_host_takes_stays_in_the_writers_book_until_they_were_told_long_enough() {
    let host = Host::new();
    host.zone.point(BLOG, "wren.uses.ink");
    host.add("wren", BLOG);
    host.look("wren").await;
    assert_eq!(host.proof.fronts.remove(BLOG, clock()).unwrap(), [handle("wren")]);
    assert_eq!(host.look("wren").await, (Some(State::Taken), Some(Found::Removed)), "a look does not bring it back");
    assert_eq!(host.asked(BLOG), StatusCode::NOT_FOUND);
    host.add("wren", BLOG);
    assert_eq!(host.look("wren").await.0, Some(State::Live));
    host.proof.fronts.block(BLOG, clock()).unwrap();
    assert_eq!(host.look("wren").await, (Some(State::Taken), Some(Found::Blocked)));
    pass(31 * DAY);
    assert_eq!(host.look("wren").await.0, None);
}

#[test]
fn a_bare_name_is_offered_the_caa_record_no_cname_leads_it_to() {
    let kinds = |host: &Host, name: &str| {
        let records = host.proof.records(&handle("wren"), &name.parse().unwrap());
        records.into_iter().map(|record| record.kind).collect::<Vec<_>>()
    };
    let host = Host::new();
    assert_eq!(kinds(&host, APEX), [Kind::Alias, Kind::Txt, Kind::Cname, Kind::Caa]);
    assert_eq!(kinds(&host, BLOG), [Kind::Cname]);
    let host = Host::with(|rules| rules.account = None);
    assert_eq!(kinds(&host, APEX), [Kind::Alias, Kind::Txt, Kind::Cname], "with no account it would hold nobody off");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_start_keeps_the_twin_of_a_served_name() {
    let host = pointed("wren");
    host.zone.point(WWW, "wren.uses.ink");
    host.add("wren", APEX);
    host.look("wren").await;
    assert_eq!(host.proof.fronts.free().unwrap().there, []);
    assert_eq!(host.proof.fronts.holder(&WWW.parse().unwrap()).unwrap(), Some(handle("wren")));
}
