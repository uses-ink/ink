use super::places;
use crate::rule::program::Program;

#[test]
fn code_that_asks_which_program_a_folder_is_for_is_found() {
    let home = ("crates/import/src/engine/hugo.rs", "");
    let found = |place: &str, text: &str| !places::<Program>(&[home, (place, text)]).is_empty();
    for text in [
        "fn a(engine: Engine) -> bool { engine == Engine::Hugo }",
        "fn a(engine: Engine) -> bool { matches!(engine, import::Engine::Hugo) }",
        "use import::Engine::*;",
        "use import::Engine::{self, Hugo};",
        "impl Engine { fn a(self) {} }",
        "impl Spelled for Engine {}",
    ] {
        assert!(found("crates/cli/src/a.rs", text), "{text}");
        assert!(!found("crates/import/src/engine.rs", text) && !found("crates/import/src/tests/a.rs", text), "{text}");
    }
    assert!(!found("crates/cli/src/a.rs", "fn a() { Engine::VARIANTS; Engine::of(tree); }"));
}
