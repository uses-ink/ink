use std::fmt;

/// What a mark of another program becomes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Turn {
    /// It stays: ink has nothing like it.
    Leave,
    /// This text.
    Put(String),
    /// With all up to its end, a block of code in this language.
    Code(String),
    /// With all up to its end, what is between, untouched.
    Keep,
    /// With all up to its end, nothing.
    Drop,
}

impl Turn {
    /// A picture, with words for those who cannot see it.
    pub fn picture(words: &str, place: &str, title: Option<&str>) -> Self {
        Self::Put(format!("![{words}]({})", Target { place, title: title.unwrap_or_default() }))
    }

    /// The same, leading somewhere when there is a place to lead to.
    pub fn leading(self, to: Option<&str>) -> Self {
        match (self, to) {
            (Self::Put(shown), Some(to)) => Self::Put(format!("[{shown}]({})", Target { place: to, title: "" })),
            (turn, _) => turn,
        }
    }

    /// The place of a link: brackets keep a space in it from ending it.
    pub fn place(place: &str) -> Self {
        Self::Put(Target { place, title: "" }.to_string())
    }

    /// A link to a film: no page of ink's loads one from elsewhere.
    pub fn youtube(id: &str) -> Self {
        Self::Put(format!("<https://www.youtube.com/watch?v={id}>"))
    }
}

/// Where a link leads and what it says when pointed at, as markdown has them between its round brackets.
#[derive(Debug, Clone, Copy)]
pub struct Target<'a> {
    /// Where.
    pub place: &'a str,
    /// The words; empty for none.
    pub title: &'a str,
}

impl fmt::Display for Target<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.place.contains([' ', '(', ')']) { write!(f, "<{}>", self.place) } else { f.write_str(self.place) }?;
        if self.title.is_empty() { Ok(()) } else { write!(f, " \"{}\"", self.title.replace('"', "\\\"")) }
    }
}
