use annotate_snippets::Level;
use exn::{Exn, IteratorExt as _};
use model::{Blame, Coded, Excerpt};

use super::Failure;
use crate::screen::Screen;

#[derive(Debug, thiserror::Error)]
enum Outer {
    #[error("the site could not be built")]
    Build,
    #[error("ink lost count")]
    Bug,
}

#[derive(Debug, thiserror::Error)]
enum Inner {
    #[error("could not read {0}")]
    Read(&'static str),
    #[error("_ink.toml does not parse")]
    Settings(Excerpt),
}

impl Coded for Outer {
    fn code(&self) -> &'static str {
        "outer.code"
    }

    fn help(&self) -> String {
        "look outside".to_owned()
    }

    fn blame(&self) -> Blame {
        match self {
            Self::Build => Blame::Folder,
            Self::Bug => Blame::Ink,
        }
    }
}

impl Coded for Inner {
    fn code(&self) -> &'static str {
        "inner.code"
    }

    fn help(&self) -> String {
        "look inside".to_owned()
    }

    fn blame(&self) -> Blame {
        Blame::Machine
    }

    fn excerpt(&self) -> Option<&Excerpt> {
        match self {
            Self::Settings(at) => Some(at),
            Self::Read(_) => None,
        }
    }
}

fn draw(error: &Exn<Outer>) -> String {
    Failure::<(Outer, Inner)>::of(error).draw(Level::ERROR, &Screen::plain())
}

fn missing() -> std::io::Error {
    std::io::Error::from_raw_os_error(2)
}

#[test]
fn the_innermost_error_of_ours_is_the_headline() {
    let error = Exn::new(missing()).raise(Inner::Read("notes")).raise(Outer::Build);
    insta::assert_snapshot!(draw(&error), @"
    error[inner.code]: could not read notes: there is no such file or folder
     │
     ├ note: so the site could not be built
     ╰ help: look inside
    ");
    assert_eq!(Failure::<(Outer, Inner)>::of(&error).blame(), Blame::Machine);
}

#[test]
fn an_error_about_a_text_is_drawn_on_it() {
    let text = "title = \"wren\"\nlook = \n".to_owned();
    let at = Excerpt { origin: "_ink.toml".to_owned(), text, span: 22..22, label: "nothing after =".to_owned() };
    let error = Exn::new(Inner::Settings(at)).raise(Outer::Build);
    insta::assert_snapshot!(draw(&error));
}

#[test]
fn causes_that_failed_alike_are_all_told() {
    let failed = [Inner::Read("a"), Inner::Read("b")].map(|inner| Exn::new(missing()).raise(inner));
    let error = failed.into_iter().raise(Outer::Build);
    let drawn = draw(&error);
    assert!(drawn.starts_with("error[outer.code]: the site could not be built\n"), "{drawn}");
    for file in ["a", "b"] {
        let because = format!("because could not read {file}: there is no such file or folder [inner.code]");
        assert!(drawn.contains(&because), "{drawn}");
    }
}

#[test]
fn a_bug_says_where_ink_gave_up() {
    let drawn = draw(&Exn::new(Outer::Bug));
    assert!(drawn.contains("ink gave up at crates/show/src/failure/tests.rs:"), "{drawn}");
}

#[test]
fn what_steers_a_terminal_is_shown_as_its_code() {
    let error = Exn::new(Inner::Read("\u{1b}[2J")).raise(Outer::Build);
    assert!(draw(&error).contains("\\u{1b}[2J"), "{}", draw(&error));
}

#[test]
fn a_full_disk_is_known_however_deep_it_lies() {
    use exn::ResultExt as _;

    let of = |kind: std::io::ErrorKind| {
        Err::<(), _>(std::io::Error::from(kind)).or_raise(|| Inner::Read("a.md")).or_raise(|| Outer::Build).unwrap_err()
    };
    for (kind, full) in [
        (std::io::ErrorKind::StorageFull, true),
        (std::io::ErrorKind::QuotaExceeded, true),
        (std::io::ErrorKind::NotFound, false),
    ] {
        assert_eq!(Failure::<(Outer, Inner)>::of(&of(kind)).full(), full, "{kind}");
    }
}
