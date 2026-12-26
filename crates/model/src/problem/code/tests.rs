use std::collections::BTreeSet;

use strum::VariantArray;

use crate::Code;
use crate::example::{Holds, Sample};

#[test]
fn the_table_of_codes_is_the_list_of_codes() {
    let doc = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/reference/codes.md")).unwrap();
    let row = |line: &str| {
        let mut cells = line.split('|').map(str::trim).skip(1);
        let code = cells.next()?.trim_matches('`').parse::<Code>();
        line.starts_with("| `ink.").then(|| (code, cells.next().unwrap_or_default().to_owned()))
    };
    let rows: BTreeSet<(Code, String)> = doc
        .lines()
        .filter_map(row)
        .map(|(code, severity)| (code.expect("a row names a code that does not exist"), severity))
        .collect();
    let codes: BTreeSet<(Code, String)> =
        Code::VARIANTS.iter().map(|code| (*code, code.severity().to_string())).collect();
    let said = |one: &BTreeSet<_>, other: &BTreeSet<_>| {
        one.difference(other)
            .map(|(code, severity): &(Code, String)| format!("{code} | {severity}"))
            .collect::<Vec<_>>()
    };
    let (wanting, wrong) = (said(&codes, &rows), said(&rows, &codes));
    assert!(
        wanting.is_empty() && wrong.is_empty(),
        "codes.md has no row for {wanting:?}, and a wrong one for {wrong:?}"
    );
}

#[test]
fn every_code_says_what_it_means_and_what_to_do() {
    let meanings: BTreeSet<&str> = Code::VARIANTS.iter().map(|code| code.meaning()).collect();
    assert_eq!(meanings.len(), Code::VARIANTS.len(), "no two codes mean the same");
    for code in Code::VARIANTS {
        let (meaning, many, help) = (code.meaning(), code.many(), code.help());
        assert!([meaning, many, &help].iter().all(|said| said.contains(' ')), "{code}");
    }
    assert!(Code::PictureMetadata.help().ends_with("send it as a JPEG, PNG, WebP or GIF"), "as people call them");
}

#[test]
fn a_help_that_writes_a_link_or_a_picture_writes_it_as_the_example_does() {
    for &code in Code::VARIANTS {
        let help = code.help();
        let Some((_, after)) = help.split_once("![") else { continue };
        let written = format!("![{}", &after[..=after.find(')').unwrap()]);
        let good = code.example().unwrap().good;
        let writes = |sample: &Sample| matches!(&sample.holds, Holds::Text(text) if text.contains(&written));
        assert!(good.iter().any(writes), "{code}: help writes {written}, which its example does not");
    }
}
