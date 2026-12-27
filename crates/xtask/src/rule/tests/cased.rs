use super::super::cased::Cased;
use super::places;

#[test]
fn names_that_differ_only_by_capitals_are_found() {
    assert_eq!(places::<Cased>(&[("a/About.md", ""), ("a/about.md", "")]), ["a/about.md"]);
    assert_eq!(places::<Cased>(&[("A/one.md", ""), ("a/two.md", "")]), ["a"], "folders too");
    assert_eq!(places::<Cased>(&[("a/about.md", ""), ("b/About.md", "")]), [""; 0], "apart by their folders");
}
