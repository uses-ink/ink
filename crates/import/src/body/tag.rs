use winnow::ascii::{multispace0, multispace1};
use winnow::combinator::{alt, delimited, opt, preceded, repeat, terminated};
use winnow::token::take_while;
use winnow::{Parser as _, Result};

/// A call of a template: `figure src="a.png"`, `"/a.png" | relative_url`, `/highlight`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tag {
    /// Whether it ends one that was open.
    pub closes: bool,
    /// What is called.
    pub name: String,
    /// Whether that is a text in quotes, and not the name of something.
    pub text: bool,
    given: Vec<(Option<String>, String)>,
}

impl Tag {
    const QUOTES: [char; 3] = ['"', '\'', '`'];

    /// Reads what is between the marks of one.
    pub fn read(inside: &str) -> Option<Self> {
        Self::whole.parse(inside).ok()
    }

    fn whole(input: &mut &str) -> Result<Self> {
        let _ = (opt('-'), multispace0).parse_next(input)?;
        let closes = opt(terminated('/', multispace0)).parse_next(input)?.is_some();
        let text = input.starts_with(Self::QUOTES);
        let name = Self::value.parse_next(input)?;
        let given = repeat(0.., preceded(multispace1, Self::argument)).parse_next(input)?;
        let _ = (multispace0, opt(alt(("-", "/")))).parse_next(input)?;
        Ok(Self { closes, name, text, given })
    }

    fn argument(input: &mut &str) -> Result<(Option<String>, String)> {
        let named = terminated(take_while(1.., |c: char| c.is_alphanumeric() || c == '-' || c == '_'), '=');
        (opt(named.map(str::to_owned)), Self::value).parse_next(input)
    }

    fn value(input: &mut &str) -> Result<String> {
        let quoted = |mark: char| delimited(mark, take_while(0.., move |c| c != mark), mark);
        let bare = take_while(1.., |c: char| !c.is_whitespace() && !Self::QUOTES.contains(&c));
        alt((quoted('"'), quoted('\''), quoted('`'), bare)).map(str::to_owned).parse_next(input)
    }

    /// The value given by this name.
    pub fn named(&self, name: &str) -> Option<&str> {
        self.given.iter().find(|(given, _)| given.as_deref() == Some(name)).map(|(_, value)| value.as_str())
    }

    /// The first value without a name.
    pub fn first(&self) -> Option<&str> {
        self.given.iter().find(|(name, _)| name.is_none()).map(|(_, value)| value.as_str())
    }

    /// Whether more is given than the first word: how code is to be shown, for one.
    pub fn more(&self) -> bool {
        self.given.len() > 1
    }

    /// Whether what is given is these words and nothing else, none with a name.
    pub fn only(&self, words: &[&str]) -> bool {
        self.given
            .iter()
            .map(|(name, value)| (name.as_deref(), value.as_str()))
            .eq(words.iter().map(|word| (None, *word)))
    }

    /// Whether it ends what `open` opened: `/highlight` or `endhighlight`.
    pub fn ends(&self, open: &str) -> bool {
        self.closes && self.name == open || self.name.strip_prefix("end") == Some(open)
    }
}
