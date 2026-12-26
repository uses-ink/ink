#![no_main]
//! Any bytes in a picture of every kind ink takes: it is served without what it carried, or not at all, and what is
//! served is served the same when sent again.

#![expect(clippy::indexing_slicing, reason = "a target: a panic is what it finds")]

use harness::Case;
use libfuzzer_sys::fuzz_target;

const KINDS: [&str; 7] = ["jpg", "png", "webp", "avif", "gif", "svg", "pdf"];

fuzz_target!(|bytes: &[u8]| {
    let Some((&kind, picture)) = bytes.split_first() else { return };
    let name = format!("a.{}", KINDS[usize::from(kind) % KINDS.len()]);
    let case = |picture: &[u8]| {
        let case = Case::new("media").laws(()).file("a.md", &format!("![one]({name})"));
        case.bytes(&name, picture).settle()
    };
    let route = format!("/{name}");
    let Ok(outcome) = case(picture) else { return };
    let Some(served) = outcome.artifact(&route).map(|artifact| artifact.bytes.clone()) else { return };
    let again = case(&served).ok().and_then(|outcome| outcome.artifact(&route).map(|artifact| artifact.bytes.clone()));
    assert_eq!(again.as_deref(), Some(&*served), "what is served changes when sent again");
});
