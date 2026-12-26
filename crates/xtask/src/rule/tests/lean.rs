use super::super::Rule as _;
use super::super::lean::Lean;
use crate::repo::Repo;

const CALM: &str = "[profile.dev]\nopt-level = 1\n[profile.dev.package.\"*\"]\ndebug = false\n";

/// What is said of a repository with this manifest, `packages` in its lock file and `twice` of their names there again.
fn said(manifest: &str, packages: usize, twice: usize) -> Vec<String> {
    let names = (0..packages - twice).chain(0..twice);
    let package = |name| format!("[[package]]\nname = \"p{name}\"\nversion = \"1.0.0\"\n");
    let lock = names.map(package).collect::<Vec<_>>().concat();
    let repo = Repo::of(&[("Cargo.toml", manifest), ("Cargo.lock", &lock)]);
    Lean::breaches(&repo).into_iter().map(|(place, says)| format!("{place}: {says}")).collect()
}

#[test]
fn a_tree_that_grew_or_shrank_unsaid_is_found() {
    let (packages, twice) = (Lean::PACKAGES, Lean::TWICE);
    assert_eq!(said(CALM, packages, twice), [""; 0]);
    for (packages, twice, says) in [
        (packages + 1, twice, "packages, over"),
        (packages - 1, twice, "lower it"),
        (packages, twice + 1, "version, over"),
        (packages, twice - 1, "lower it"),
    ] {
        let said = said(CALM, packages, twice);
        assert!(matches!(&said[..], [one] if one.starts_with("Cargo.lock: ") && one.contains(says)), "{said:?}");
    }
}

#[test]
fn macros_built_to_run_fast_are_found() {
    let found = |more: &str| said(&format!("[profile.dev]\nopt-level = 1\n{more}"), Lean::PACKAGES, Lean::TWICE).len();
    assert_eq!(found("[profile.dev.package.image]\nopt-level = 3\n"), 0, "one that is named is meant");
    assert_eq!(found("[profile.dev.package.\"*\"]\nopt-level = 2\n"), 1);
    assert_eq!(found("[profile.dev.build-override]\nopt-level = 2\n"), 1);
    assert_eq!(Lean::breaches(&Repo::of(&[])).len(), 2, "what cannot be read breaks the rule");
}
