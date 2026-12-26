mod against;
mod deep;
mod generated;
mod hostile;
mod latex;
mod refused;
mod tables;
mod typst;

use model::math::Notation;

use crate::shown::Shown;
use crate::{Fault, read};

/// What a formula is read as, or the bytes and the sentence of what is wrong with it.
fn shown(notation: Notation, text: &str) -> String {
    match read(notation, text, 32) {
        Ok(parts) => Shown(&parts).to_string(),
        Err(Fault { problem, at }) => {
            let quoted = text.get(at.clone()).unwrap_or("the end");
            format!("{at:?} {quoted}: {}", problem.detail().unwrap_or_else(|| problem.to_string()))
        }
    }
}

/// Each formula is read as what stands beside it; all that are not are shown at once.
fn all(notation: Notation, cases: &[(&str, &str)]) {
    let wrong = cases.iter().filter_map(|(text, wanted)| {
        let read = shown(notation, text);
        (read != *wanted).then(|| format!("{text}\n  wanted {wanted}\n  got    {read}\n"))
    });
    let wrong: String = wrong.collect();
    assert!(wrong.is_empty(), "{wrong}");
}
