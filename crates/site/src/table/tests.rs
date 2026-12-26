use model::{Code, Key, Problem};

use super::{Syntax, Table, Toml, Words, Yaml};

const WORDS: Words =
    Words { misfit: Problem::FrontValue, unknown: Problem::FrontUnknown, idle: |key| Problem::FrontUnused { key } };

const USED: [Key; 4] = [Key::Title, Key::Look, Key::Tags, Key::Draft];

/// Every note on a table, as its code and the text it points at.
fn pointed<S: Syntax>(text: &str) -> Vec<(Code, &str)> {
    let mut table = Table::<S>::read(text, 1, &USED, &WORDS).unwrap();
    table.value::<String>(Key::Title);
    table.value::<model::Look>(Key::Look);
    table.list::<String>(Key::Tags);
    let draft = table.flag(Key::Draft);
    table.noted(draft);
    let notes = table.finish().into_iter();
    notes.map(|note| (note.code(), &text.lines().nth(note.line.unwrap() - 1).unwrap()[note.columns.unwrap()])).collect()
}

#[test]
fn a_note_points_at_what_it_is_about_in_both_syntaxes() {
    let yaml = "titel: hé\nlook: 'fancy'\ntags: [a, [b]]\ndraft: maybe\ndate: 1\n";
    let toml = "titel = \"hé\"\nlook = 'fancy'\ntags = [\"a\", [\"b\"]]\ndraft = \"maybe\"\ndate = 1\n";
    let wanted = |look, tag, draft| {
        [
            (Code::FrontValue, look),
            (Code::FrontValue, tag),
            (Code::FrontValue, draft),
            (Code::FrontUnknown, "titel"),
            (Code::FrontUnused, "date"),
        ]
    };
    let sorted = |mut notes: Vec<_>| {
        notes.sort();
        notes
    };
    assert_eq!(sorted(pointed::<Yaml>(yaml)), sorted(wanted("'fancy'", "[b]]", "maybe").to_vec()));
    assert_eq!(sorted(pointed::<Toml>(toml)), sorted(wanted("'fancy'", "[\"b\"]", "\"maybe\"").to_vec()));
}

#[test]
fn a_list_that_is_one_word_is_pointed_at_whole() {
    assert_eq!(pointed::<Yaml>("tags: gears and maps\n"), [(Code::FrontValue, "gears and maps")]);
    assert_eq!(pointed::<Yaml>("title: [a, b] \n"), [(Code::FrontValue, "[a, b]")]);
}

#[test]
fn a_number_or_a_flag_is_the_text_it_was_typed_as() {
    let title = |text: &str| Table::<Yaml>::read(text, 1, &USED, &WORDS).unwrap().value::<String>(Key::Title);
    for typed in ["1.10", "007", "2026", "No", "1e3", "2026-12-18"] {
        assert_eq!(title(&format!("title: {typed}\n")).unwrap().value, typed);
    }
    assert_eq!(title("title:\n"), None);
    assert_eq!(title("# nothing\n"), None);
}

#[test]
fn a_fault_says_where_past_letters_of_many_bytes() {
    let fault = |text| Table::<Yaml>::read(text, 1, &USED, &WORDS).map(|_| ()).unwrap_err();
    let text = "title: héé\nlook: \"open\n";
    assert_eq!(&text[fault(text).at], "\"");
    let twice = "title: é\ntitle: b\n";
    assert_eq!(&twice[fault(twice).at], "title");
    let toml = "title = \nlook = 1\n";
    let fault = Table::<Toml>::read(toml, 1, &USED, &WORDS).map(|_| ()).unwrap_err();
    assert_eq!(fault.at, 8..8);
}

#[test]
fn an_alias_is_what_it_stands_for_and_pointed_at_where_it_stands() {
    let title = |text: &str| Table::<Yaml>::read(text, 1, &USED, &WORDS).unwrap().value::<String>(Key::Title);
    assert_eq!(title("date: &y 2026\ntitle: *y\n").unwrap().value, "2026");
    assert_eq!(title("base: &b {title: 1.10}\n<<: *b\n").unwrap().value, "1.10");
    assert!(pointed::<Yaml>("date: &d 5\ndraft: *d\n").contains(&(Code::FrontValue, "*d")));
}
