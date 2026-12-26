use crate::repo::Repo;
use crate::rule::Rule as _;
use crate::rule::scale::Scale;

/// What the rule says of a sheet with these rules in it.
fn says(rules: &str) -> Vec<String> {
    let sheet = format!("unspliced::css! {{ #[unscoped] pub mod a; {rules} }}");
    Scale::breaches(&Repo::of(&[("crates/home/src/sheet/a.rs", &sheet)])).into_iter().map(|(_, says)| says).collect()
}

#[test]
fn a_size_off_the_scale_is_found() {
    let found = |rules: &str| says(rules).len();
    assert_eq!(says(".a { margin: 0 1.15rem; }"), ["margin: 1.15rem is no step of the scale"]);
    assert_eq!(found(".a { padding-left: 13px }"), 1, "the last of a block has no `;`");
    assert_eq!(found("@media print { .a { font-size: clamp(1rem, 2vw, 3rem); } }"), 3, "in a function, in a condition");
    assert_eq!(found(".a { gap: calc((gap::WIDE) + 3px); }"), 1);
    assert_eq!(found(".a { border: 3px solid red; outline-offset: 5px; border-radius: 2px; }"), 3);
    assert_eq!(found(".a { line-height: 1.45; font-weight: 650; }"), 2, "a number alone");
    assert_eq!(found(".a { transition: opacity 180ms cubic-bezier(0.2, 0, 0, 1); }"), 2);
    assert_eq!(found(".a { gap: 1.25 rem; }"), 1, "a unit that stands apart");
    assert_eq!(found(".a { animation-delay: 580ms; }"), 1);
}

#[test]
fn a_step_and_what_goes_by_its_letters_are_not() {
    let steps = ".a { margin: 0 auto calc(-1 * (gap::WIDE)); font-size: (text::SMALL); line-height: (leading::LOOSE); }
        .b { padding: 0.1 em 2ch; font-weight: 400; line-height: 0; animation: beat (pace::SLOW) var(--ease) 3 steps(24), beat (pace::SLOW) 3 alternate; }
        .c { width: 17rem; inset: 0 0 3px; margin: 0 (gap::THIN) 0 auto; font: inherit; }";
    assert_eq!(says(steps), [""; 0]);
}

#[test]
fn a_font_file_has_the_weights_it_has_and_a_rule_after_it_does_not() {
    let face = "@font-face { font-family: \"A\"; font-weight: 700 800; }";
    assert_eq!(says(face), [""; 0]);
    assert_eq!(says(&format!("{face} .a {{ font-weight: 700; }}")), ["font-weight: 700 is no step of the scale"]);
}

#[test]
fn the_line_is_told_and_what_is_no_crate_is_left_alone() {
    let sheet = "css! {\n mod a;\n .a { gap: 3px; }\n}";
    let places = |name: &str| -> Vec<String> {
        Scale::breaches(&Repo::of(&[(name, sheet)])).into_iter().map(|(place, _)| place).collect()
    };
    assert_eq!(places("crates/home/src/sheet.rs"), ["crates/home/src/sheet.rs:3"]);
    assert_eq!(places("mock/shape.rs"), [""; 0]);
}
