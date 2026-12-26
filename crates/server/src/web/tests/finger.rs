use axum::http::{StatusCode, header};

use super::{Place, says};

const TO: &str = "https://social.example/.well-known/webfinger?resource=acct%3Abo%40social.example";

fn finger(resource: &str) -> String {
    format!("/.well-known/webfinger?resource={resource}")
}

#[test]
fn a_search_for_the_writer_goes_on_to_the_server_of_their_account() {
    let place = Place::new();
    place.publish_for("one", "@bo@social.example");
    for resource in
        ["acct:wren@wren.uses.ink", "acct:bo@wren.uses.ink", "acct%3ABo%40Wren.uses.ink", "ACCT:wren@wren.uses.ink"]
    {
        for path in [finger(resource), format!("{}&rel=self", finger(resource))] {
            let response = place.ask("wren.uses.ink", &path, &[]);
            assert_eq!(response.status(), StatusCode::FOUND, "{path}");
            assert_eq!(says(&response, header::LOCATION), TO, "{path}");
            assert_eq!(says(&response, header::ACCESS_CONTROL_ALLOW_ORIGIN), "*", "{path}");
        }
    }
}

#[test]
fn any_other_question_finds_nothing() {
    let place = Place::new();
    let nothing = |host: &str, path: &str| {
        let response = place.ask(host, path, &[]);
        assert_eq!(response.status(), StatusCode::NOT_FOUND, "{host} {path}");
    };
    // A site with no account.
    nothing("wren.uses.ink", &finger("acct:wren@wren.uses.ink"));
    place.publish_for("one", "@bo@social.example");
    let twice = format!("{}&resource=acct:wren@wren.uses.ink", finger("acct:wren@wren.uses.ink"));
    for path in [
        "/.well-known/webfinger".to_owned(),
        finger("acct:robin@wren.uses.ink"),
        finger("acct:wren@robin.uses.ink"),
        finger("acct:wren@social.example"),
        finger("acct:wren"),
        finger("https://wren.uses.ink/"),
        twice,
    ] {
        nothing("wren.uses.ink", &path);
    }
    // An account at the site itself, at another one here, or at ink's own.
    for (text, account) in
        [("two", "@wren@wren.uses.ink"), ("three", "@robin@robin.uses.ink"), ("four", "@wren@uses.ink")]
    {
        place.publish_for(text, account);
        nothing("wren.uses.ink", &finger("acct:wren@wren.uses.ink"));
    }
    // Ink's own site is no writer's: it is not sent on.
    let own = place.ask("uses.ink", &finger("acct:wren@wren.uses.ink"), &[]);
    assert_ne!(own.status(), StatusCode::FOUND);
}
