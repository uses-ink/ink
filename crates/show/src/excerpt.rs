use std::borrow::Cow;
use std::ops::Range;

use annotate_snippets::{Annotation, AnnotationKind, Snippet};
use model::{Excerpt, Visible};

/// Something said at a place in a text.
pub struct Mark {
    /// The bytes it is about.
    pub span: Range<usize>,
    /// What it says there.
    pub label: Option<String>,
}

/// The lines of a text an error is about, with what it says there.
pub fn draw(excerpt: &Excerpt) -> Snippet<'_, Annotation<'_>> {
    let label = Some(excerpt.label.clone()).filter(|label| !label.is_empty());
    place(&excerpt.origin, excerpt.text.as_str().into(), [Mark { span: excerpt.span.clone(), label }])
}

/// The lines of a text that is only lent, with all that is said there.
pub fn place<'a>(
    origin: &'a str,
    text: Cow<'a, str>,
    marks: impl IntoIterator<Item = Mark>,
) -> Snippet<'a, Annotation<'a>> {
    let (text, moved) = shown(text);
    let marks = marks.into_iter().map(|Mark { span, label }| {
        let primary = AnnotationKind::Primary.span(moved(span.start)..moved(span.end));
        match label {
            Some(label) => primary.label(Visible::of(&label)),
            None => primary,
        }
    });
    let marks: Vec<_> = marks.collect();
    Snippet::source(text).path(origin).annotations(marks)
}

/// The text fit to show, and where a byte of it is in that. annotate-snippets makes the control characters of ASCII
/// fit itself, and knows none of the others that steer a terminal.
fn shown(text: Cow<'_, str>) -> (Cow<'_, str>, impl Fn(usize) -> usize + use<>) {
    let mut out = String::new();
    // Where each character that was made longer ends, and by how much all is moved from there on.
    let mut longer = Vec::new();
    let mut done = 0;
    for (at, found) in text.match_indices(|c: char| !c.is_ascii() && model::steers(c)) {
        out.push_str(text.get(done..at).unwrap_or_default());
        out.extend(found.chars().flat_map(char::escape_unicode));
        done = at + found.len();
        longer.push((done, out.len() - done));
    }
    let shown = if longer.is_empty() {
        text
    } else {
        out.push_str(text.get(done..).unwrap_or_default());
        Cow::Owned(out)
    };
    let moved = move |at: usize| {
        let past = longer.partition_point(|(end, _)| *end <= at);
        at + past.checked_sub(1).and_then(|last| longer.get(last)).map_or(0, |(_, by)| *by)
    };
    (shown, moved)
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_text_that_steers_is_shown_as_its_code_and_the_places_move_with_it() {
        let text = "a\u{9b}b\u{200e}c\r\n";
        let (shown, moved) = super::shown(text.into());
        assert_eq!(shown, "a\\u{9b}b\\u{200e}c\r\n");
        let at = |letter: char| moved(text.find(letter).unwrap());
        assert_eq!((at('a'), at('b'), at('c')), (0, 7, 16));
    }
}
