use model::Report;
use similar::TextDiff;

/// What a failed check names: the case, and the report to show beside the failure.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Context<'a> {
    pub name: &'a str,
    pub report: &'a Report,
}

impl Context<'_> {
    /// Both values as a diff, when they differ.
    pub fn differ<T: std::fmt::Debug + PartialEq>(found: &T, wanted: &T) -> Option<String> {
        if found == wanted {
            return None;
        }
        let (wanted, found) = (format!("{wanted:#?}"), format!("{found:#?}"));
        Some(TextDiff::from_lines(&wanted, &found).unified_diff().header("wanted", "found").to_string())
    }

    /// Markup with one tag per line, to read and to diff.
    pub fn lines(markup: &str) -> String {
        markup.replace("><", ">\n<")
    }
}
