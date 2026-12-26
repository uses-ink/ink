use russh::keys::PrivateKey;
use ssh_key::private::Ed25519Keypair;

use super::*;
use crate::keys::Account;
use crate::writers::Writers;

/// What a writer may send, for the docs to say.
pub(super) const ROOM: ::home::Room =
    ::home::Room { file: model::Size(1 << 20), folder: model::Size(1 << 30), files: 100, changes: 10 };

fn here() -> ::home::Here {
    let domain = "https://uses.ink".parse().unwrap();
    ::home::Here {
        gate: model::Gate::new(&domain, 22),
        domain,
        github: true,
        contact: None,
        domains: None,
        print: "SHA256:x".to_owned(),
        room: ROOM,
    }
}

#[test]
fn ink_lives_at_the_domain_and_answers_for_names_nobody_has() {
    let place = Place::new();
    place.layout.furnish(&here()).unwrap();
    for host in ["uses.ink", "uses.ink.", "USES.ink:443"] {
        let front = place.ask(host, "/", &[]);
        assert_eq!(front.status(), StatusCode::OK, "{host}");
        assert!(says(&front, header::CONTENT_SECURITY_POLICY).contains("script-src 'self'"));
        assert!(String::from_utf8(body(front)).unwrap().contains("a little website for your"));
    }
    let nobody = place.ask("robin.uses.ink", "/docs/", &[]);
    assert_eq!(nobody.status(), StatusCode::NOT_FOUND);
    assert!(!nobody.headers().contains_key("speculation-rules"), "no rules are at this name");
    let page = String::from_utf8(body(nobody)).unwrap();
    assert!(page.contains("nobody made one at this name, or it is gone."));
    assert_eq!(place.ask("uses.ink", "/nobody.html", &[]).status(), StatusCode::NOT_FOUND);
    let sheet = page.split('"').find(|part| part.starts_with("/ink/home.")).unwrap();
    assert_eq!(place.ask("robin.uses.ink", sheet, &[]).status(), StatusCode::OK, "the page is dressed at any name");
    assert_eq!(place.ask("wren.uses.ink", sheet, &[]).status(), StatusCode::NOT_FOUND, "a writer's site is their own");
    assert_eq!(place.ask("wren.evil.test", "/", &[]).status(), StatusCode::NOT_FOUND);
    assert_eq!(body(place.ask("wren.uses.ink.", "/", &[])), b"<p>one</p>");
}

#[test]
fn a_stranger_is_told_the_same_of_every_name_without_a_site() {
    let place = Place::new();
    place.layout.furnish(&here()).unwrap();
    let writers = Writers::new(place.layout.clone());
    for (name, seed) in [("wren", 1), ("mira", 2)] {
        let key = PrivateKey::from(Ed25519Keypair::from_seed(&[seed; 32])).public_key().clone();
        writers.admit(&Account { handle: name.parse().unwrap(), key }).unwrap();
    }
    assert_eq!(place.ask("wren.uses.ink", "/", &[]).status(), StatusCode::OK);
    writers.close(&"wren".parse().unwrap()).unwrap();
    let told = |name: &str| {
        let answer = place.ask(&format!("{name}.uses.ink"), "/", &[]);
        (answer.status(), answer.headers().clone(), body(answer))
    };
    let free = told("robin");
    assert_eq!(free.0, StatusCode::NOT_FOUND);
    for (name, why) in [("wren", "closed"), ("mira", "nothing sent"), ("admin", "nobody may have it")] {
        assert!(told(name) == free, "{why}");
    }
}

#[test]
fn a_name_without_a_site_is_to_be_asked_for_again_while_ink_has_no_page_that_says_so() {
    let place = Place::new();
    for host in ["uses.ink", "robin.uses.ink"] {
        let late = place.ask(host, "/", &[]);
        assert_eq!(
            (late.status(), says(&late, header::RETRY_AFTER)),
            (StatusCode::SERVICE_UNAVAILABLE, "10"),
            "{host}"
        );
    }
}
