use axum::http::StatusCode;
use axum::response::{IntoResponse as _, Redirect};

use ink_server::Github;
use model::Why;

use crate::town::Town;

/// Something that answers as GitHub does: `robin` has a key there, `acme` is there with none, `moved` is called `robin` now, and of `lost` it does
/// not know what to say.
pub async fn github() -> model::Address {
    let answer = |uri: axum::http::Uri| async move {
        match uri.path() {
            "/robin.keys" => (StatusCode::OK, format!("{}\nssh-new AAAA\n", Town::line("robin"))),
            "/acme.keys" => (StatusCode::OK, String::new()),
            "/moved.keys" => return Redirect::temporary("/robin.keys").into_response(),
            "/lost.keys" => (StatusCode::BAD_GATEWAY, String::new()),
            _ => (StatusCode::NOT_FOUND, "Not Found".to_owned()),
        }
        .into_response()
    };
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let at = format!("http://{}", listener.local_addr().unwrap()).parse().unwrap();
    tokio::spawn(async move { axum::serve(listener, axum::Router::new().fallback(answer)).await.unwrap() });
    at
}

/// What a host reads in the log, for the one who signs up is told no more than that there was no answer.
#[test]
fn an_answer_that_says_nothing_is_known_by_its_status() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let github = Github::new(runtime.block_on(github()));
    let error = github.ask(&"lost".parse().unwrap()).unwrap_err();
    let why = Why::of(&error).to_string();
    assert!(why.contains("whose name lost is") && why.contains("status 502"), "{why}");
}
