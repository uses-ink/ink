/// A txtar archive (Go's text archive): a comment, then files, each under a `-- name --` line.
///
/// The format is ten lines of spec, so it is read here rather than through an unmaintained crate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Txtar {
    /// The text before the first file.
    pub comment: String,
    /// Each file's name and text, in order, with the line its text starts on.
    pub files: Vec<Entry>,
}

/// One file of an archive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// The name between the dashes.
    pub name: String,
    /// The text under it, every line ending in a newline.
    pub text: String,
    /// The line of the archive its text starts on, counted from 1.
    pub line: usize,
}

impl Txtar {
    /// Reads an archive. As in Go's format, a file cannot hold a line that is itself a marker.
    #[must_use]
    pub fn parse(text: &str) -> Self {
        let mut comment = String::new();
        let mut files: Vec<Entry> = Vec::new();
        for (n, line) in text.split_inclusive('\n').enumerate() {
            if let Some(name) =
                line.trim_end_matches(['\r', '\n']).strip_prefix("-- ").and_then(|rest| rest.strip_suffix(" --"))
            {
                files.push(Entry { name: name.trim().to_owned(), text: String::new(), line: n + 2 });
                continue;
            }
            let target = files.last_mut().map_or(&mut comment, |entry| &mut entry.text);
            target.push_str(line);
            if !line.ends_with('\n') {
                target.push('\n');
            }
        }
        Self { comment, files }
    }
}

#[cfg(test)]
mod tests {
    use super::Txtar;

    #[test]
    fn files_follow_their_marker_lines() {
        let archive = Txtar::parse("what this is\n-- a.md --\n# A\n-- notes/b.md --\nb\n\n");
        assert_eq!(archive.comment, "what this is\n");
        let names: Vec<_> = archive.files.iter().map(|f| (f.name.as_str(), f.text.as_str(), f.line)).collect();
        assert_eq!(names, [("a.md", "# A\n", 3), ("notes/b.md", "b\n\n", 5)]);
    }

    #[test]
    fn line_endings_are_kept() {
        assert_eq!(Txtar::parse("-- a.md --\r\n# A\r\nb").files[0].text, "# A\r\nb\n");
    }

    #[test]
    fn a_line_that_only_looks_like_a_marker_is_text() {
        let archive = Txtar::parse("-- a.md --\n--- front ---\n-- b\n");
        assert_eq!(archive.files.len(), 1);
        assert_eq!(archive.files[0].text, "--- front ---\n-- b\n");
    }
}
