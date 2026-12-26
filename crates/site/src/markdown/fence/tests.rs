use super::Fence;

#[test]
fn the_words_after_a_fence_are_read() {
    let fence = Fence::read("rust title=\"src/main.rs\" {2,4-6}");
    assert_eq!((fence.lang.as_deref(), fence.title.as_deref()), (Some("rust"), Some("src/main.rs")));
    let (lines, all) = fence.highlight(6);
    assert!(all);
    assert_eq!((1..=7).filter(|line| lines.holds(*line)).collect::<Vec<_>>(), [2, 4, 5, 6]);
}

#[test]
fn a_title_is_read_with_either_quote_room_and_quotes_of_its_own() {
    for (line, lang, title) in [
        ("sh title='run it'", Some("sh"), "run it"),
        ("sh title = \"run it\" {1}", Some("sh"), "run it"),
        ("title ='a'", None, "a"),
        ("rust title=\"src/a \"b\".rs\"", Some("rust"), "src/a \"b\".rs"),
        ("rust title=\"it's\",ignore", Some("rust"), "it's"),
    ] {
        let fence = Fence::read(line);
        assert_eq!((fence.lang.as_deref(), fence.title.as_deref()), (lang, Some(title)), "{line}");
    }
    assert_eq!(Fence::read("sh title=\"open").title, None);
}

#[test]
fn what_ink_does_not_know_is_left_alone() {
    for (line, lang) in [("rust,ignore", "rust"), ("js {.wide}", "js"), ("sh{#id}", "sh"), ("py title=x {", "py")] {
        let fence = Fence::read(line);
        assert_eq!((fence.lang.as_deref(), fence.title, fence.marked), (Some(lang), None, None), "{line}");
    }
    assert_eq!(Fence::read("{1}").lang, None);
}

#[test]
fn a_line_that_is_not_there_is_said_and_the_others_are_kept() {
    for (braces, there) in [("2,9", vec![2]), ("3-1", vec![]), ("0", vec![]), ("1,x", vec![])] {
        let (lines, all) = Fence::read(&format!("rust {{{braces}}}")).highlight(4);
        assert!(!all, "{braces}");
        assert_eq!((1..=9).filter(|line| lines.holds(*line)).collect::<Vec<_>>(), there, "{braces}");
    }
}
