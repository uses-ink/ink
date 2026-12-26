use crate::front::Found;
use crate::front::Issue;
use crate::front::State;
use crate::front::Turned;
use model::FrontError;

use super::{BLOG, DAY, Host, clock, handle, pass};

#[test]
fn every_name_ink_does_not_take_is_refused() {
    let host = Host::new();
    let fronts = &host.proof.fronts;
    fronts.block("bad.example", clock()).unwrap();
    for (name, refused) in [
        ("example.com", FrontError::Bare("example.com".to_owned())),
        ("wren.uses.ink", FrontError::Ours("wren.uses.ink".to_owned())),
        ("uses.ink.example.net", FrontError::Alike("uses.ink.example.net".to_owned())),
        ("127.0.0.1", FrontError::Number),
        ("a.b.local", FrontError::Special("local".to_owned())),
        ("https://blog.example.com", FrontError::Shape),
    ] {
        let turned = host.proof.add(&handle("wren"), name);
        assert!(matches!(&turned, Err(Turned::Name(error)) if *error == refused), "{name}: {turned:?}");
    }
    for name in ["x.bad.example", "a.b.bad.example"] {
        assert!(matches!(host.proof.add(&handle("wren"), name), Err(Turned::Blocked(_))), "{name}");
    }
    assert!(host.proof.add(&handle("wren"), "x.notbad.example").is_ok());
    assert_eq!(fronts.book(&handle("wren")).unwrap().tie.unwrap().name.as_str(), "x.notbad.example");
}

#[tokio::test(flavor = "multi_thread")]
async fn caa_records_that_keep_the_authority_out_are_said() {
    let issue = |issuer: &str, account: Option<&str>| Issue {
        issuer: Some(issuer.to_owned()),
        account: account.map(str::to_owned),
    };
    let ours = "https://ca.example/acct/7";
    for (records, allowed) in [
        (vec![issue("other.example", None)], false),
        (vec![issue("letsencrypt.org", Some("https://ca.example/acct/8"))], false),
        (vec![Issue { issuer: None, account: None }], false),
        (vec![issue("other.example", None), issue("letsencrypt.org", Some(ours))], true),
        (vec![issue("letsencrypt.org", None)], true),
        // Only a place to report to restricts nobody.
        (Vec::new(), true),
    ] {
        let host = Host::new();
        host.zone.point(BLOG, "wren.uses.ink");
        host.zone.caa.lock().unwrap().insert("example.com".to_owned(), records.clone());
        host.add("wren", BLOG);
        let forbidden = Some(Found::Forbidden("example.com".to_owned()));
        let expected = if allowed { (Some(State::Live), None) } else { (Some(State::Waiting), forbidden) };
        assert_eq!(host.look("wren").await, expected, "{records:?}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn certificates_have_an_end_for_each_writer_and_in_all() {
    let host = Host::with(|rules| rules.weekly = 2);
    for (name, state, found) in
        [("a", State::Live, None), ("b", State::Live, None), ("c", State::Waiting, Some(Found::Often))]
    {
        let name = format!("{name}.example.com");
        host.zone.point(&name, "wren.uses.ink");
        host.add("wren", &name);
        assert_eq!(host.look("wren").await, (Some(state), found), "{name}");
    }
    // One that was served this week is no new certificate.
    host.add("wren", "a.example.com");
    assert_eq!(host.look("wren").await.0, Some(State::Live));
    pass(8 * DAY);
    host.add("wren", "c.example.com");
    assert_eq!(host.look("wren").await.0, Some(State::Live));

    let host = Host::with(|rules| rules.most = 1);
    host.zone.point("a.example.com", "wren.uses.ink");
    host.zone.point("b.example.com", "robin.uses.ink");
    host.add("wren", "a.example.com");
    host.add("robin", "b.example.com");
    host.look("wren").await;
    assert_eq!(host.look("robin").await, (Some(State::Waiting), Some(Found::Full)));
    host.proof.remove(&handle("wren")).unwrap();
    assert_eq!(host.look("robin").await.0, Some(State::Live));
}
