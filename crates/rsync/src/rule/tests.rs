use super::Rules;

fn spares(rules: &[&str], name: &str) -> bool {
    let mut read = Rules::new(1 << 20);
    for rule in rules {
        read.add(rule.as_bytes(), 31, false).unwrap();
    }
    read.spare(name.trim_end_matches('/').as_bytes(), name.ends_with('/'), false)
}

#[test]
fn a_rule_fits_what_it_fits_in_rsync() {
    for (rule, fits, not) in [
        ("- .git", &[".git", ".git/", "a/.git/"][..], &["x.git", ".gitignore", ".git/a"][..]),
        ("- /a", &["a", "a/"], &["b/a", "a/b"]),
        ("- a/b", &["a/b", "x/a/b"], &["b", "xa/b", "a/b/c"]),
        ("- *.tmp", &["a.tmp", "x/a.tmp"], &["a.tmpx"]),
        ("- old/", &["old/", "a/old/"], &["old"]),
        ("- /a/*", &["a/b"], &["a", "a/b/c", "x/a/b"]),
        ("- a**z", &["az", "a/b/z", "x/a/z"], &["ba/z"]),
        ("- **/b", &["b", "b/", "a/b", "x/a/b"], &["xb"]),
        ("- x[]]", &["x]"], &["x", "xx"]),
        ("- [a-]", &["a", "-"], &["b"]),
        ("- /a/***", &["a/", "a/b", "a/b/c"], &["b", "ab"]),
        ("- a?[0-9!].md", &["ab1.md", "ab!.md"], &["a/1.md", "abc.md"]),
        ("- [!a-c]", &["d"], &["a", "b", "dd"]),
        (r"- \*\[", &["*["], &[r"\*\["]),
        (r"- a\b", &[r"a\b"], &["ab"]),
        (r"- \*?", &["*a"], &["aa"]),
        ("-! *.md", &["a.txt"], &["a.md"]),
    ] {
        for name in fits {
            assert!(spares(&[rule], name), "{rule} should fit {name}");
        }
        for name in not {
            assert!(!spares(&[rule], name), "{rule} should not fit {name}");
        }
    }
}

#[test]
fn the_first_rule_that_fits_decides() {
    assert!(!spares(&["+ keep.tmp", "- *.tmp"], "keep.tmp"));
    assert!(spares(&["- *.tmp", "+ keep.tmp"], "keep.tmp"));
    assert!(!spares(&["-s *.tmp"], "a.tmp"));
    assert!(!spares(&["- *.tmp", "!"], "a.tmp"));
}

#[test]
fn a_rule_says_with_its_marks_whom_it_is_for() {
    for (rules, spared) in
        [(&["-r a"][..], true), (&["-,r a"], true), (&["-s a"], false), (&["-sr a"], true), (&["-x a"], false)]
    {
        assert_eq!(spares(rules, "a"), spared, "{rules:?}");
    }
    let mut read = Rules::new(1 << 20);
    read.add(b"-r b", 29, false).unwrap();
    assert!(read.spare(b"b", false, false), "marks begin with protocol 29");
    read.add(b"-p *.tmp", 31, false).unwrap();
    assert!(read.spare(b"a.tmp", false, false) && !read.spare(b"a.tmp", false, true));
}

#[test]
fn before_protocol_29_a_rule_leaves_out_unless_it_starts_with_a_plus() {
    let mut read = Rules::new(1 << 20);
    for rule in ["+ keep.tmp", "- *.tmp", "x y"] {
        read.add(rule.as_bytes(), 28, false).unwrap();
    }
    let spared = ["a.tmp", "x y", "keep.tmp"].map(|name| read.spare(name.as_bytes(), false, false));
    assert_eq!(spared, [true, true, false]);
}

#[test]
fn rules_that_read_files_of_rules_are_refused() {
    for rule in [": .rsync-filter", ":C ", "-C ", "-/ /srv/a", "- [a", "- [[:alpha:]]", "x"] {
        assert!(Rules::new(1 << 20).add(rule.as_bytes(), 31, false).is_err(), "{rule}");
    }
}

#[test]
fn a_hostile_rule_takes_no_more_time_or_memory() {
    let rule = format!("- {}b", "*a".repeat(200));
    assert!(!spares(&[&rule], &"a".repeat(4000)));
    assert!(Rules::new(1000).add(rule.as_bytes(), 31, false).is_err());
}
