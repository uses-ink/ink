//! What `ink explain` shows: each folder of an example gets its note, and the one put right gets none.

use ink_harness::{Case, Law, Png};
use model::{Code, Example, Holds, Media, Sample};
use strum::VariantArray as _;

/// A tiny AVIF with a box that says where it was taken: a copy ink made, and one more.
fn tagged() -> Option<Vec<u8>> {
    let made = Case::new("tagged").host(|plan| plan.shrink.widths = vec![std::num::NonZeroU32::MIN]);
    let made = made.picture("a.png", 4, 4).file("a.md", "![a](a.png)\n").laws(()).build();
    let mut artifacts = made.built().artifacts.iter();
    let (_, avif) = artifacts.find(|(_, artifact)| artifact.media == Media::Avif)?;
    let place = b"GPS 52.5200,13.4050";
    let size = u32::try_from(place.len() + 8).ok()?.to_be_bytes();
    Some([avif.bytes.as_ref(), &size, b"uuid", place].concat())
}

/// The codes a folder of these files is noted with.
fn noted(code: Code, half: &str, example: &Example, files: &[Sample]) -> Option<Vec<Code>> {
    let name = format!("{code}-{half}");
    let case = Case::new(&name).host(|plan| {
        for (key, value) in &example.host {
            plan.set(key, value);
        }
    });
    let case = case.laws(());
    let case = if example.before.is_empty() { case } else { written(case, &example.before)?.build().then() };
    let built = written(case, files)?.build();
    Some(built.built().report.diagnostics().map(model::Diagnostic::code).collect())
}

/// The case with these files written to its folder.
fn written<L: Law>(mut case: Case<L>, files: &[Sample]) -> Option<Case<L>> {
    for Sample { name, holds } in files {
        case = match holds {
            Holds::Text(text) => case.file(name, text),
            Holds::Long { text, at, times } => {
                let lines = text.lines().enumerate();
                let long: Vec<&str> =
                    lines.flat_map(|(n, line)| std::iter::repeat_n(line, if n == *at { *times } else { 1 })).collect();
                case.file(name, &long.join("\n"))
            }
            Holds::Latin(text) => {
                let latin: Vec<u8> = text.chars().map(u8::try_from).collect::<Result<_, _>>().ok()?;
                case.bytes(name, &latin)
            }
            Holds::Picture(width, height) => case.bytes(name, &Png::gradient(*width, *height)),
            Holds::Tagged => case.bytes(name, &tagged()?),
            Holds::Link(target) => case.link(name, target),
        };
    }
    Some(case)
}

/// What `wrong` says of the codes, one line each; the two halves are two tests, so that neither takes long.
fn all(wrong: impl Fn(Code) -> Option<String>) {
    let found: Vec<String> = Code::VARIANTS.iter().filter_map(|&code| wrong(code)).collect();
    assert!(found.is_empty(), "{}", found.join("\n"));
}

#[test]
fn every_example_gets_its_note() {
    all(|code| {
        let example = code.example().expect("an example of each");
        let noted = noted(code, "bad", &example, &example.bad).expect("files that can be made");
        (!noted.contains(&code)).then(|| format!("{code}: the bad folder is noted {noted:?}"))
    });
}

#[test]
fn every_example_put_right_gets_none() {
    all(|code| {
        let example = code.example().expect("an example of each");
        let noted = noted(code, "good", &example, &example.good).expect("files that can be made");
        (!noted.is_empty()).then(|| format!("{code}: the good folder is noted {noted:?}"))
    });
}
