use model::{Barred, Problem};

use super::Css;

fn said(text: &str) -> Vec<(Problem, Option<usize>)> {
    Css::notes(text).into_iter().map(|note| (note.problem, note.line)).collect()
}

#[test]
fn what_a_site_never_loads_is_told_where_it_is_asked_for() {
    let text = "@import url(\"https://fonts.test/a.css\");\n\
                @font-face {\n  font-family: Shoe;\n  src: local(Shoe), url(shoe.woff2);\n}\n\
                @font-face { src: url('https://fonts.test/b.woff2') }\n\
                body { background: url(https://pics.test/a.png) }\n";
    let barred = |what, line| (Problem::StyleBarred(what), Some(line));
    assert_eq!(said(text), [barred(Barred::Import, 1), barred(Barred::Font, 4), barred(Barred::Font, 6)]);
}

#[test]
fn a_rule_that_ends_at_once_says_nothing_of_the_next() {
    assert_eq!(said("@font-face;\na { background: url(pic.png) }\n"), []);
}

#[test]
fn a_brace_that_is_alone_is_told() {
    assert_eq!(said("a { color: red }\n@media print { a { color: blue } }\n"), []);
    assert_eq!(said("a { color: red }\n}\nb {}\n"), [(Problem::StyleBrace, Some(2))]);
    let open = said("a {}\n@media print {\n  a { color: blue }\n");
    assert_eq!(open, [(Problem::StyleBrace, Some(2))]);
    assert_eq!(said("a { content: \"}\" } /* } */\n"), []);
}

#[test]
fn css_nested_without_end_is_read_in_linear_time() {
    assert!(said(&"{".repeat(100_000)).len() < 100);
}
