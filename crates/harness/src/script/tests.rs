use model::Code;

use super::Script;
use super::claim::{Claim, Error, feed, file, page};

fn page(says: page::Says) -> Claim {
    Claim::Page(page::Fact { route: "/a/".into(), says })
}

fn file(says: file::Says) -> Claim {
    Claim::File(file::Fact { path: "a.md".into(), says })
}

/// What a script of `text` panics with.
fn failure(text: &str) -> String {
    let failure = std::panic::catch_unwind(|| Script::parse("inline/wrong", text).run()).unwrap_err();
    failure.downcast_ref::<String>().cloned().unwrap()
}

/// What one claim about a site of one post, `/a/`, panics with.
fn refuted(claim: &str) -> String {
    failure(&format!("-- 2026-01-01-a.md --\n# A: b\nx\n-- @check --\n{claim}\n"))
}

#[test]
fn claims_read_subjects_selectors_and_texts() {
    assert_eq!(Claim::parse("file a.md: post /a/").unwrap(), Some(file(file::Says::Fate("post /a/".into()))));
    let missing = file::Says::Has { code: Code::LinkMissing, line: Some(3), cols: None, subject: None };
    assert_eq!(Claim::parse("file a.md: ink.link.missing line 3").unwrap(), Some(file(missing)));
    assert_eq!(
        Claim::parse(r#"page /a/: has `article h1` "Gear, ratios""#).unwrap(),
        Some(page(page::Says::Has("article h1".into(), Some("Gear, ratios".into()))))
    );
    assert_eq!(Claim::parse(r#"page /a/: holds !"x""#).unwrap(), Some(page(page::Says::Omits("x".into()))));
    assert_eq!(Claim::parse(r#"page /a/: holds "!x""#).unwrap(), Some(page(page::Says::Holds("!x".into()))));
    assert_eq!(
        Claim::parse(r#"feed: "B", "A""#).unwrap(),
        Some(Claim::Feed(feed::Fact::Titles(vec!["B".into(), "A".into()])))
    );
    assert_eq!(
        Claim::parse(r#"item "Gear: ratios": link "x""#).unwrap(),
        Some(Claim::Feed(feed::Fact::Item("Gear: ratios".into(), feed::Field::Link, "x".into())))
    );
    assert_eq!(Claim::parse("  # a comment").unwrap(), None);
}

#[test]
fn a_bad_claim_says_what_is_wrong() {
    let wrong = |line: &str| Claim::parse(line).unwrap_err();
    assert_eq!(wrong("page /a/: has h1"), Error::Unknown { family: "page" });
    assert_eq!(wrong("page /a/ has"), Error::Subject { line: "page /a/ has".into() });
    assert!(matches!(wrong("page /a/: title \"x"), Error::Unclosed { quote: '"', .. }));
    for line in
        ["file a.md: ink.nope", "files a.md: clean", "route /a: blob", "near /a/: oler \"b\"", "page /a/: look neon"]
    {
        assert!(matches!(wrong(line), Error::Expected { .. }), "{line}");
    }
    for line in ["page /a/: count `x` 0", "page /a/: texts `x` none", "page /a/: attrs `x` id none"] {
        assert_eq!(wrong(line), Error::Vacuous { selector: "x".into() }, "{line}");
    }
}

#[test]
fn a_claim_about_something_absent_never_passes() {
    for claim in [
        "route /x/: bytes < 9",
        "route /x/: same /y/",
        "routes /x/: count < 9",
        "page /a/: count `.typo` < 9",
        "page /a/: no-attr `.typo` id",
        "picture x.png: variants none",
    ] {
        let text = refuted(claim);
        assert!(text.starts_with("cases/inline/wrong.case:"), "{claim}: {text}");
    }
}

#[test]
fn a_prefix_matches_whole_segments() {
    let script = "-- 2026-01-01-a.md --\n# A\n-- 2026-01-02-ab.md --\n# AB\n-- @check --\nroutes /a: \"/a/\"\n";
    Script::parse("inline/prefix", script).run();
}

#[test]
fn a_failing_build_leaves_nothing_else_to_claim() {
    assert!(refuted("build: fails site.settings\nfile a.md: clean").contains("stands alone"));
    assert!(refuted("build: fails site.settings").contains("expected the build to fail"));
}

#[test]
fn a_file_written_twice_in_a_stage_is_refused() {
    assert!(failure("-- a.md --\na\n-- a.md --\nb\n").contains("inline/wrong:3: a.md is written twice"));
}

#[test]
fn a_script_runs_its_stages_and_names_the_failing_line() {
    let script = Script::parse(
        "inline/stages",
        "-- a.md --\n# A\n-- @check --\nfile a.md: page /a/\n-- @then --\n-- @remove a.md --\n-- @check --\nfile a.md: removed\nroute /a/: none\n",
    );
    script.run();
    let text = failure("-- a.md --\n# A\n-- @check --\nfile a.md: post /a/\n");
    assert!(text.contains("cases/inline/wrong.case:4"), "{text}");
    assert!(text.contains("expected post /a/, found page /a/"), "{text}");
}

#[test]
fn a_stage_that_claims_nothing_is_refused() {
    let post = "-- 2026-01-01-a.md --\nx\n";
    let claims = "-- @check --\npage /a/: has `main`\n";
    for text in
        [post.to_owned(), format!("{post}-- @check --\n# later\n"), format!("{post}{claims}-- @then --\n{post}")]
    {
        assert!(failure(&text).contains("claims nothing"), "{text}");
    }
}
