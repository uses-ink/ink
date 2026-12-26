use model::{Code, Diagnostic, Key, Look};

use super::{Front, Rules, Split};

mod said;

const USED: [Key; 5] = [Key::Title, Key::Date, Key::Look, Key::Draft, Key::Tags];
const RULES: Rules<'_> = Rules { limit: 1 << 10, used: &USED };

fn read(text: &str) -> (Front, &str, usize) {
    let Split { front, body, line } = Front::split(text, RULES);
    (front.unwrap(), body, line)
}

fn day(front: &Front) -> String {
    front.date.unwrap().to_string()
}

#[test]
fn yaml_front_matter_is_read_and_the_body_starts_after_it() {
    let (front, body, line) = read("---\ntitle: gears\ndate: 2026-12-18\ndraft: true\n---\n# hi\n");
    assert_eq!(front.title.as_deref(), Some("gears"));
    assert!(front.draft);
    assert_eq!((body, line), ("# hi\n", 6));
    assert_eq!(front.notes, []);
    assert_eq!(day(&front), "2026-12-18");
}

#[test]
fn toml_front_matter_reads_native_dates() {
    let (front, body, _) = read("+++\ndate = 2026-11-30\nlook = \"mono\"\n+++\nbody");
    assert_eq!(front.look, Some(Look::Mono));
    assert_eq!((day(&front), body), ("2026-11-30".to_owned(), "body"));
}

#[test]
fn a_date_may_go_on_to_a_time() {
    for text in ["2026-12-18T10:00:00", "2026-12-18 23:30", "2026-12-18T10:00:00Z", "2026-12-18T23:00:00-05:00"] {
        assert_eq!(day(&read(&format!("---\ndate: {text}\n---\n")).0), "2026-12-18", "{text}");
    }
}

#[test]
fn a_note_names_the_line_and_columns_of_the_file() {
    let (front, ..) = read("---\ntitel: oops\nimage: a.png\nlook: fancy\n---\n");
    let mut notes: Vec<_> =
        front.notes.iter().map(|n| (n.line.unwrap(), n.columns.clone().unwrap(), n.code())).collect();
    notes.sort_by_key(|(line, ..)| *line);
    let wanted = [(2, 0..5, Code::FrontUnknown), (3, 0..5, Code::FrontUnused), (4, 6..11, Code::FrontValue)];
    assert_eq!(notes, wanted);
}

#[test]
fn broken_front_matter_is_never_read_as_none() {
    for (text, line, code) in [
        ("---\ntitle: ok\nbad: [unclosed\n---\nstill here", 3, Code::FrontSyntax),
        ("+++\ntitle = \"ok\"\nbad = \n+++\n", 3, Code::FrontSyntax),
        ("---\ntitle: x\nno end", 1, Code::FrontOpen),
        ("---\ntitle [broken\ndraft: true\n---\n", 2, Code::FrontSyntax),
        ("---\ntitle [broken\n\n\"draft\" : true\nno end", 1, Code::FrontOpen),
        ("+++\n\ndraft = true\nno end", 1, Code::FrontOpen),
        ("---\ndraft true\nno end", 1, Code::FrontOpen),
        ("---\n\ndraft = true\nno end", 1, Code::FrontOpen),
        ("---\nlayout: post\nno end", 1, Code::FrontOpen),
        ("{\n  \"title\": \"x\",\n  \"draft\": true\n}\n", 1, Code::FrontOpen),
        ("{\"draft\": true}\n", 1, Code::FrontOpen),
        ("--- # mine\ndraft: true\n---\n", 1, Code::FrontOpen),
        ("---yaml\nlayout: post\n---\n", 1, Code::FrontOpen),
        ("---toml\ndraft = true\n---\n", 1, Code::FrontOpen),
        ("----\ndraft: true\n----\n", 1, Code::FrontOpen),
        ("\n \n  ---\ndraft: true\nno end", 3, Code::FrontOpen),
        ("\n---\ntitle: x\nbad: [unclosed\n---\n", 4, Code::FrontSyntax),
        ("---\ntitle: x\ndraft: maybe\n---\n", 3, Code::FrontValue),
        ("---\ntitle: x\ndraft:\n---\n", 3, Code::FrontValue),
        ("+++\ndraft = \"\"\n+++\n", 2, Code::FrontValue),
    ] {
        let note: Diagnostic = Front::split(text, RULES).front.unwrap_err();
        assert_eq!((note.code(), note.line), (code, Some(line)), "{note:?}");
    }
}

#[test]
fn a_fence_after_blank_lines_or_spaces_opens_front_matter_when_a_key_follows() {
    for (text, line) in [
        ("\n\n---\ntitle: gears\ndraft: true\n---\nhi\n", 7),
        ("\u{200b}---\ntitle: gears\ndraft: true\n---\nhi\n", 5),
        ("  ---\n  title: gears\n  draft: true\n  ---\nhi\n", 5),
        ("\n+++\ntitle = \"gears\"\ndraft = true\n+++\nhi\n", 6),
    ] {
        let (front, body, at) = read(text);
        assert!(front.draft && front.title.as_deref() == Some("gears"), "{text:?}");
        assert_eq!((body, at), ("hi\n", line), "{text:?}");
    }
}

#[test]
fn a_line_that_is_drawn_opens_none() {
    for text in [
        "---\n\nA post under a rule.\n",
        "---\nhttps://example.com\nat 12:30, and he said: no\n",
        "\n---\n\nBetween two rules.\n\n---\n\nNote: after them.\n",
        "\n---\nWarning: spoilers\n---\nbody\n",
        "---\n\nNote: a word before\n",
        "----\n\nUnder a longer one.\n",
        "{\n  let a = 1;\n}\n\nUnder some code.\n",
        "---\n",
    ] {
        let (front, body, line) = read(text);
        assert_eq!((body, line, front.notes), (text, 1, vec![]));
    }
}

#[test]
fn a_draft_left_empty_says_so() {
    let note = Front::split("---\ndraft:\n---\n", RULES).front.unwrap_err();
    assert!(note.problem.to_string().starts_with("draft cannot be empty"), "{note:?}");
}

#[test]
fn text_without_a_fence_is_all_body() {
    let (_, body, line) = read("# just text\n---\n");
    assert_eq!((body, line), ("# just text\n---\n", 1));
}
