use super::places;
use crate::rule::listed::Listed;
use crate::rule::told::Told;
use model::Look;
use strum::VariantArray as _;

#[test]
fn a_list_typed_by_hand_is_found() {
    let found = |text: &str| !places::<Listed>(&[("crates/a/src/b.rs", text)]).is_empty();
    assert!(found(r#"fn a() { say("a readme takes title, look and draft") }"#));
    assert!(found(r#"fn a() { html! { p { "send a JPEG, PNG or WebP" } } }"#), "in a macro too");
    assert!(found(r#"const A: &str = "fix your _ink.toml";"#));
    assert!(found(r#"#[error("write quiet, plain or mono")] struct A;"#));
    assert!(!found("/// Reads title, look and draft of _ink.toml.\nfn a() {}"), "docs are for those who read the code");
    assert!(!found(r#"#[cfg(test)] mod tests { const A: &str = "title, look, draft"; }"#));
    assert!(!found(r#"const A: &str = "a long title or a footer";"#));
    let elsewhere = r#"const A: &str = "title, look, draft";"#;
    assert_eq!(
        places::<Listed>(&[("crates/a/tests/b.rs", elsewhere), ("crates/harness/src/a.rs", elsewhere)]),
        [""; 0]
    );
}

#[test]
fn a_page_that_leaves_out_a_setting_is_found() {
    let place = "crates/home/words/docs/site/looks.md";
    let missing = |text: &str| places::<Told>(&[(place, text)]).iter().filter(|found| *found == place).count();
    let whole = Look::VARIANTS.iter().map(|look| format!("`{look}`")).collect::<Vec<_>>().join(" ");
    let plain = whole.replace("`plain`", "plain");
    assert_eq!((missing(&whole), missing(&plain), missing("")), (0, 1, Look::VARIANTS.len()));
}
