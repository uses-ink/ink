use model::math::Notation;
use model::{Code, Key, Look, Origin};

use super::{File, Resolved, Section};
use crate::host::{Host, Limits, Shrink};

fn host() -> Host {
    Host {
        address: "https://wren.uses.ink".parse().unwrap(),
        given: None,
        name: "wren".to_owned(),
        ink: None,
        secret: None,
        now: jiff::Timestamp::MAX,
        cards: false,
        search: true,
        limits: Limits {
            files: 10,
            file_bytes: 10,
            total_bytes: 10,
            folders: 8,
            depth: 8,
            front: 99,
            code: 99,
            math: 99,
            text: 99,
            notes: 9,
            list: std::num::NonZeroUsize::MIN,
            output: 0,
            search: 0,
        },
        shrink: Shrink {
            widths: Vec::new(),
            quality: 50.0,
            speed: 10,
            pixels: 0,
            memory: 0,
            together: 0,
            later: false,
        },
    }
}

#[test]
fn without_a_file_the_host_names_the_site_and_defaults_fill_the_rest() {
    let resolved = Resolved::of(&host(), None, None);
    assert_eq!(resolved.settings.title, "wren");
    assert_eq!(resolved.settings.look, Look::Quiet);
    assert_eq!(resolved.origins.0[&Key::Title], Origin::Host);
    assert_eq!(resolved.origins.0[&Key::Look], Origin::Default);
}

#[test]
fn the_root_file_overrides_and_says_so() {
    let path = "_ink.toml".parse().unwrap();
    let file = File::parse("title = \"wren's notes\"\nlook = \"mono\"\nfeed = false\n").unwrap();
    let resolved = Resolved::of(&host(), Some((&path, file)), None);
    assert_eq!(resolved.settings.title, "wren's notes");
    assert_eq!(resolved.settings.look, Look::Mono);
    assert!(!resolved.settings.feed);
    assert_eq!(resolved.origins.0[&Key::Look], Origin::File(path));
}

#[test]
fn the_math_of_a_site_is_latex_until_its_file_says_otherwise() {
    let path = "_ink.toml".parse().unwrap();
    let math = |text: &str| {
        let resolved = Resolved::of(&host(), Some((&path, File::parse(text).unwrap())), None);
        (resolved.settings.math, resolved.origins.0[&Key::Math].clone(), resolved.notes.len())
    };
    assert_eq!(math(""), (Notation::Latex, Origin::Default, 0));
    assert_eq!(math("math = \"typst\""), (Notation::Typst, Origin::File(path.clone()), 0));
    assert_eq!(math("math = \"asciimath\""), (Notation::Latex, Origin::Default, 1));
}

#[test]
fn unknown_keys_and_bad_values_are_notes() {
    let path = "_ink.toml".parse().unwrap();
    let file = File::parse("titel = \"x\"\nlook = \"fancy\"\nlang = \"not a tag\"\n").unwrap();
    let resolved = Resolved::of(&host(), Some((&path, file)), None);
    let codes: Vec<_> = resolved.notes.iter().map(model::Diagnostic::code).collect();
    assert_eq!(codes, [Code::SettingsValue, Code::SettingsValue, Code::SettingsUnknown]);
    assert_eq!(resolved.settings.look, Look::Quiet);
}

#[test]
fn a_broken_section_file_is_a_note() {
    let (section, notes) = Section::parse("look = \"mono\"\ntitle = ");
    assert!(section.title.is_none() && section.look.is_none());
    assert_eq!(notes[0].line, Some(2));
    assert_eq!(notes[0].code(), Code::SettingsSyntax);
}

#[test]
fn a_text_that_is_never_closed_is_noted_on_its_last_line() {
    let (_, notes) = Section::parse("look = \"mono\"\ntitle = \"\"\"a\n");
    assert_eq!(notes.iter().map(|note| note.line).collect::<Vec<_>>(), [Some(2)]);
}
