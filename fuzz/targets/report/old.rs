/// What an editor does to a file that changes none of its words.
#[derive(Debug, Clone, Copy)]
pub enum Old {
    Mark,
    /// Two, when a tool put its own before that of another.
    Marks,
    Returns,
    Both,
}

impl Old {
    pub fn of(how: u8) -> Option<Self> {
        [Self::Mark, Self::Marks, Self::Returns, Self::Both].get(usize::from(how % 8)).copied()
    }

    /// A file that is no text, or says nothing, stays as it is; so do ends of lines where there are some of two kinds.
    pub fn edit(self, bytes: &[u8]) -> Vec<u8> {
        let Ok(text) = str::from_utf8(bytes) else { return bytes.to_vec() };
        if text.is_empty() {
            return Vec::new();
        }
        let ended = |end: &str| {
            if text.contains('\r') { text.to_owned() } else { text.replace('\n', end) }
        };
        let edited = match self {
            Self::Mark => format!("\u{feff}{text}"),
            Self::Marks => format!("\u{feff}\u{feff}{text}"),
            Self::Returns => ended("\r"),
            Self::Both => ended("\r\n"),
        };
        edited.into_bytes()
    }
}
