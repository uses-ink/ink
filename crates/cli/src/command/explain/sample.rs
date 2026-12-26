use model::{Holds, Sample};
use show::{Columns, Line, Tone};

/// A name longer than this is shown by its two ends.
const NAME: usize = 36;

/// The files of a folder, each name beside the first of its lines.
pub fn rows(files: &[Sample]) -> Columns<2> {
    let rows = files.iter().flat_map(|Sample { name, holds }| {
        let name =
            std::iter::once(Line::from(Tone::Strong.say(short(name)))).chain(std::iter::repeat_with(Line::default));
        name.zip(lines(holds)).map(|(name, line)| [name, line])
    });
    Columns(rows.collect())
}

fn short(name: &str) -> String {
    let letters = name.chars().count();
    if letters <= NAME {
        return name.to_owned();
    }
    let start = name.chars().take(NAME / 2);
    let end = name.chars().skip(letters - NAME / 3);
    start.chain(['\u{2026}']).chain(end).collect()
}

/// What is in a file, as lines: its text, or words for what is no text.
fn lines(holds: &Holds) -> Vec<Line> {
    let said = |words: String| vec![Line::from(Tone::Quiet.say(words))];
    match holds {
        Holds::Text(text) => text.lines().map(|line| Line::from(line.to_owned())).collect(),
        Holds::Latin(text) => {
            let text = text.lines().map(|line| Line::from(line.to_owned()));
            text.chain(said("(saved as Latin-1, not UTF-8)".to_owned())).collect()
        }
        Holds::Long { text, at, times } => {
            let lines = text.lines().enumerate().flat_map(|(n, line)| {
                let again = (n == *at).then(|| said(format!("(that line {times} times)")));
                std::iter::once(Line::from(line.to_owned())).chain(again.into_iter().flatten())
            });
            lines.collect()
        }
        Holds::Picture(width, height) => said(format!("(a picture, {width} by {height} pixels)")),
        Holds::Tagged => said("(an AVIF that says where it was taken)".to_owned()),
        Holds::Link(target) => said(format!("(a symbolic link to {target})")),
    }
}
