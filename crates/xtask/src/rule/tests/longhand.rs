use crate::repo::Repo;
use crate::rule::Rule as _;
use crate::rule::longhand::Longhand;

/// How many breaches a sheet with these rules in it has.
fn found(rules: &str) -> usize {
    let sheet = format!("unspliced::css! {{ #[unscoped] pub mod a; {rules} }}");
    Longhand::breaches(&Repo::of(&[("crates/home/src/sheet/a.rs", &sheet)])).len()
}

#[test]
fn a_line_said_with_its_colour_or_style_is_found() {
    assert_eq!(found("a { text-decoration: underline solid var(--sky); }"), 1);
    assert_eq!(found("@media print { a:hover { text-decoration: underline red } }"), 1, "in a condition");
    assert_eq!(found(".a { text-decoration: underline; } .b { text-decoration: line-through; }"), 0);
    assert_eq!(found(".a { text-decoration: none; text-decoration-color: var(--sky); }"), 0);
}
