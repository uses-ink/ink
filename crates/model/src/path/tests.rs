use super::{Path, PathError, Place};

fn path(text: &str) -> Path {
    text.parse().unwrap()
}

#[test]
fn a_nested_path_keeps_its_parts() {
    let p = path("notes/2026-12-18-gears.md");
    assert_eq!(p.name(), "2026-12-18-gears.md");
    assert_eq!(p.stem(), "2026-12-18-gears");
    assert_eq!(p.extension().as_deref(), Some("md"));
    assert_eq!(p.parent(), Some(path("notes")));
    assert_eq!(p.depth(), 1);
}

#[test]
fn escaping_paths_are_refused() {
    assert_eq!("../x.md".parse::<Path>(), Err(PathError::Part));
    assert_eq!("/x.md".parse::<Path>(), Err(PathError::Absolute));
    assert_eq!("a//b".parse::<Path>(), Err(PathError::Part));
    assert_eq!("a\\b".parse::<Path>(), Err(PathError::Character));
    assert_eq!("".parse::<Path>(), Err(PathError::Empty));
}

#[test]
fn a_dotfile_is_hidden_and_has_no_extension() {
    let p = path(".github/workflows/ci.yml");
    assert!(p.is_hidden());
    assert_eq!(path(".env").extension(), None);
}

#[test]
fn a_sibling_is_a_name_in_the_same_folder() {
    let p = path("notes/a.md");
    assert_eq!(p.sibling("b.md"), Some(path("notes/b.md")));
    assert_eq!(path("a.md").sibling("b.md"), Some(path("b.md")));
    assert_eq!(p.sibling("../b.md"), None);
    assert_eq!(p.sibling("c/b.md"), None);
}

#[test]
fn a_decomposed_name_is_the_same_path() {
    assert_eq!(path("e\u{301}te\u{301}.md"), path("été.md"));
}

#[test]
fn an_underscore_anywhere_makes_a_path_private() {
    assert!(path("_drafts/a.md").is_private());
    assert!(path("pics/_later.jpg").is_private());
    assert!(!path("pics/not_this.jpg").is_private());
}

proptest::proptest! {
    #[test]
    fn whatever_parses_prints_back(text in "[a-z.]{1,6}(/[a-z.]{1,6}){0,3}") {
        if let Ok(p) = text.parse::<Path>() {
            proptest::prop_assert_eq!(p.to_string(), text);
        }
    }
}

#[test]
fn a_typed_path_starts_at_the_top_and_stays_in() {
    for root in ["", "/", ".", "./", "//", "..", "/../..", "notes/.."] {
        assert_eq!(Place::typed(root), Ok(Place::Root), "{root}");
    }
    for a in ["a.md", "/a.md", "./a.md", "/a.md/", "/notes/../a.md", "../../a.md"] {
        assert_eq!(Place::typed(a), Ok(Place::At(path("a.md"))), "{a}");
    }
    assert_eq!(Place::typed("/a\\b"), Err(PathError::Character));
}

#[test]
fn a_tilde_is_the_top_only_where_a_shell_reads_it_so() {
    let at = |text: &str| Place::shell(text).unwrap();
    assert_eq!(at("~"), Place::Root);
    assert_eq!(at("~/notes/a.md"), Place::At(path("notes/a.md")));
    assert_eq!(at("~wren.md"), Place::At(path("~wren.md")));
}

#[test]
fn a_path_is_found_by_its_text_and_most_are_not_hidden() {
    let known = std::collections::BTreeSet::from([path("a.md"), path("notes/b.md")]);
    assert!(known.contains("a.md") && known.contains("notes/b.md") && !known.contains("c.md"));
    assert!(!path("notes/b.md").is_hidden());
}
