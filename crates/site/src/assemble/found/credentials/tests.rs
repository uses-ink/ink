use model::{Maker, Problem};

use super::Credentials;

/// Letters as chance draws them, made here: no token was ever near them.
fn drawn(many: usize) -> String {
    "q7Rk2mZ9xLw4TbVn".chars().cycle().take(many).collect()
}

/// The makers, lines and checksums of what is noted in a text.
fn noted(text: &str) -> Vec<(Maker, Option<usize>, bool)> {
    let note = |note: model::Diagnostic| match note.problem {
        Problem::Token(found) => (found.maker, note.line, found.summed),
        other => panic!("{other:?}"),
    };
    Credentials::notes(text).into_iter().map(note).collect()
}

#[test]
fn a_token_is_noted_on_its_line() {
    let aws = format!("AKIA{}", "Q7RK2MZ3XLW4TBVN");
    let slack = ["xoxb", "2048576102", "4096153627", &drawn(24)].join("-");
    let text = format!(
        "one\ntoken: ghp_{}\r\nkey `{aws}` here\n{slack}\nglpat-{}\nnpm_{}\nsk_live_{}\ngithub_pat_{}_{}\n",
        drawn(36),
        drawn(20),
        drawn(36),
        drawn(32),
        drawn(22),
        drawn(59),
    );
    let lines: Vec<(Maker, Option<usize>)> = noted(&text).into_iter().map(|(maker, line, _)| (maker, line)).collect();
    let wanted = [Maker::GitHub, Maker::Aws, Maker::Slack, Maker::GitLab, Maker::Npm, Maker::Stripe, Maker::GitHub];
    assert_eq!(lines, wanted.into_iter().zip((2..).map(Some)).collect::<Vec<_>>());
    let columns = Credentials::notes(&text).first().and_then(|note| note.columns.clone());
    assert_eq!(columns, Some(7..47));
}

/// A sample that is published with the recipe of the checksum (the README of the npm package base62-token), in two halves
/// so that no scanner takes this file for a leak.
#[test]
fn a_right_checksum_is_told_and_a_wrong_one_is_not() {
    let sample = format!("ghp_{}{}", "zQWBuTSOoRi4A9spHcVY5ncnsDkxkJ", "0mLq17");
    assert_eq!(noted(&sample), [(Maker::GitHub, Some(1), true)]);
    assert_eq!(noted(&sample.replace("0mLq17", "0mLq18")), [(Maker::GitHub, Some(1), false)]);
}

#[test]
fn an_example_a_blank_and_a_longer_word_are_none() {
    let all = [
        "AKIAIOSFODNN7EXAMPLE".to_owned(),
        "ASIAIOSFODNN7EXAMPLE".to_owned(),
        format!("ghp_{}", "x".repeat(36)),
        "ghp_1234567890abcdefghijklmnopqrstuvwxyz".to_owned(),
        "ghp_your_token_here".to_owned(),
        format!("ghp_{}", drawn(35)),
        format!("ghp_{}", drawn(37)),
        ["xoxb", "123456789012", "123456789012", "abcdefghijklmnopqrstuvwx"].join("-"),
        "xoxb-your-bot-token".to_owned(),
        // In base64, as a picture written into a page is.
        format!("aGVsbG8AKIA{}", "Q7RK2MZ3XLW4TBVN"),
        format!("AKIA{}", drawn(16)),
    ];
    let found: Vec<&String> = all.iter().filter(|text| !noted(text).is_empty()).collect();
    assert_eq!(found, Vec::<&String>::new());
}
