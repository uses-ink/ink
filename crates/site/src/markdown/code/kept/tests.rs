use model::Hash;
use store::{Recipe as _, Shelf};

use super::{Code, Codes, Cutting, Piece};

fn read(shelf: &Shelf, codes: &[(&str, &str)]) -> Vec<Vec<Piece>> {
    let mut file = Codes::new(shelf, Some(Hash::digest(&codes)));
    let read = codes.iter().map(|(lang, text)| file.read(lang, text).unwrap()).collect();
    file.finish();
    read
}

#[test]
fn code_that_was_cut_before_is_the_same_and_is_not_cut_again() {
    let shelf = Shelf::default();
    let (a, b) = (("rs", "fn a() -> &'static str { \"\u{e9}\" }\n"), ("sh", "$ ls -l # all\nnotes\n"));
    let c = ("toml", "a = 1\n");
    let fresh = |codes: &[(&str, &str)]| -> Vec<_> {
        codes.iter().map(|(lang, text)| Code::read(lang, text).unwrap()).collect()
    };
    // Some begin with the same code, and one has the same twice.
    for _ in 0..2 {
        for codes in [&[a, b, a][..], &[a, b, c], &[a], &[b, c]] {
            assert_eq!(read(&shelf, codes), fresh(codes));
        }
        assert_eq!(shelf.made(), 4, "each file is kept once, and none takes the place of another");
    }
    assert_eq!(read(&shelf, &[("py", a.1)]), fresh(&[("py", a.1)]), "another language is other code");
}

#[test]
fn what_is_not_of_a_text_is_not_taken_for_it() {
    let parts = [(None, 2), (None, 1)];
    assert!(Codes::pieces(&parts, "abc").is_some());
    assert!(["ab", "abcd", "a\u{e9}b"].iter().all(|text| Codes::pieces(&parts, text).is_none()));
    assert!(Codes::parsed(b"something else").is_none());
}

#[test]
fn code_is_cut_as_it_was_when_format_was_raised_last() {
    let long = format!("let long = \"{}\";\n", "x".repeat(3000));
    let sample = [
        ("rs", "/// Doc.\n#[derive(Debug)]\npub struct A<'a>(&'a str); // b\nfn a() { println!(\"{}\\n\", 1); }\n"),
        ("rs", &long),
        ("sh", "$ cd /tmp && ls -l \\\n    --all \"$HOME\" # all\nnotes $ here\n$ exit 1\n"),
        ("sh", "for a in *.md; do echo \"$a\"; done\n"),
        ("json", "{ \"key\": [1, true, null, \"text\"] }\n"),
        ("html", "<a class=\"b\" href=\"/\">c</a><!-- d -->\n"),
        ("diff", "--- a\n+++ b\n@@ -1 +1 @@\n-c\n+d\n"),
        ("md", "# A\n\n**b** `c` <https://example.com>\n"),
    ];
    let cut: Vec<(u8, String)> = sample
        .iter()
        .flat_map(|(lang, text)| Code::read(lang, text).unwrap())
        .map(|piece| (Codes::number(piece.token), piece.text))
        .collect();
    assert_eq!(
        (Cutting::FORMAT, Hash::digest(&cut).to_string().as_str()),
        (2, "a747cf65a9ce94b55200e2a9fce91a0ee46fc586985a11b0064e3c356973ee06"),
        "code is cut in another way: raise FORMAT, or what was kept has the old colours for ever, then write both here"
    );
}
