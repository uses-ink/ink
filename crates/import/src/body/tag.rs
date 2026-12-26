use winnow::ascii::{multispace0, multispace1};
use winnow::combinator::{alt, delimited, opt, preceded, repeat, separated, terminated};
use winnow::token::{rest, take_while};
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
    given: Vec<Given>,
}

/// Something given to one.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Given {
    name: Option<String>,
    value: String,
}

impl Tag {
    const QUOTES: [char; 3] = ['"', '\'', '`'];

    /// Reads what is between the marks of one.
    pub fn read(inside: &str) -> Option<Self> {
        Self::whole.parse(inside).ok().or_else(|| Self::call(inside)).or_else(|| Self::loose.parse(inside).ok())
    }

    /// The one that ends another of this name.
    pub fn closing(name: &str) -> Self {
        Self { closes: true, name: name.trim().to_owned(), text: false, given: Vec::new() }
    }

    /// One whose quotes do not add up, as in `note Ann's own`: they are words like any other.
    fn loose(input: &mut &str) -> Result<Self> {
        let _ = (opt('-'), multispace0).parse_next(input)?;
        let closes = opt(terminated('/', multispace0)).parse_next(input)?.is_some();
        let name = take_while(1.., |c: char| c.is_alphanumeric() || c == '_' || c == '-').parse_next(input)?.to_owned();
        let _ = multispace1.parse_next(input)?;
        let given = rest.parse_next(input)?.split_whitespace().map(|word| Given { name: None, value: word.to_owned() });
        Ok(Self { closes, name, text: false, given: given.collect() })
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

    /// Reads one written as a call, with commas: `youtube(id="abc", autoplay=true)`.
    pub fn call(inside: &str) -> Option<Self> {
        Self::called.parse(inside).ok()
    }

    fn called(input: &mut &str) -> Result<Self> {
        let _ = (opt('-'), multispace0).parse_next(input)?;
        let name = take_while(1.., |c: char| c.is_alphanumeric() || c == '_').map(str::to_owned).parse_next(input)?;
        let bare = take_while(1.., |c: char| !c.is_whitespace() && !")],".contains(c)).map(str::to_owned);
        let value = alt((Self::quoted, bare));
        let named =
            terminated(take_while(1.., |c: char| c.is_alphanumeric() || c == '_'), (multispace0, '=', multispace0));
        let given = (opt(named.map(str::to_owned)), value).map(|(name, value)| Given { name, value });
        let comma = (multispace0, ',', multispace0);
        let list = terminated(separated(0.., given, comma), (opt((multispace0, ',')), multispace0));
        let given = opt(delimited(('(', multispace0), list, ')')).parse_next(input)?.unwrap_or_default();
        let _ = (multispace0, opt('-')).parse_next(input)?;
        Ok(Self { closes: false, name, text: false, given })
    }

    fn argument(input: &mut &str) -> Result<Given> {
        let named = terminated(take_while(1.., |c: char| c.is_alphanumeric() || c == '-' || c == '_'), '=');
        let name = opt(named.map(str::to_owned)).parse_next(input)?;
        Ok(Given { name, value: Self::value.parse_next(input)? })
    }

    fn quoted(input: &mut &str) -> Result<String> {
        let quoted = |mark: char| delimited(mark, take_while(0.., move |c| c != mark), mark);
        alt((quoted('"'), quoted('\''), quoted('`'))).map(str::to_owned).parse_next(input)
    }

    fn value(input: &mut &str) -> Result<String> {
        let bare = take_while(1.., |c: char| !c.is_whitespace() && !Self::QUOTES.contains(&c));
        alt((Self::quoted, bare.map(str::to_owned))).parse_next(input)
    }

    fn alone(&self) -> impl Iterator<Item = &Given> {
        self.given.iter().filter(|given| given.name.is_none())
    }

    /// The values without a name.
    pub fn words(&self) -> impl Iterator<Item = &str> {
        self.alone().map(|given| given.value.as_str())
    }

    /// The value given by this name.
    pub fn named(&self, name: &str) -> Option<&str> {
        self.given.iter().find(|given| given.name.as_deref() == Some(name)).map(|given| given.value.as_str())
    }

    /// The first value without a name.
    pub fn first(&self) -> Option<&str> {
        self.words().next()
    }

    /// The value given by this name, or else the first without one.
    pub fn either(&self, name: &str) -> Option<&str> {
        self.named(name).or_else(|| self.first())
    }

    /// Whether more is given than the first word: how code is to be shown, for one.
    pub fn more(&self) -> bool {
        self.given.len() > 1
    }

    /// Whether what is given is these words and nothing else, none with a name.
    pub fn only(&self, words: &[&str]) -> bool {
        self.given
            .iter()
            .map(|given| (given.name.as_deref(), given.value.as_str()))
            .eq(words.iter().map(|word| (None, *word)))
    }

    /// What is called, without what a program in other marks gives to it in brackets.
    pub fn short(&self) -> &str {
        self.name.split('(').next().unwrap_or(&self.name)
    }

    /// The name to call it by when it is told of; `None` when it has none but what is given to it.
    pub fn told(&self) -> Option<String> {
        let name = self.end().unwrap_or(self.short());
        (!self.text && name.starts_with(char::is_alphabetic)).then(|| name.to_owned())
    }

    /// The name of what it ends, `/highlight` or `endhighlight`; `""` when that is whatever is open.
    pub fn end(&self) -> Option<&str> {
        if self.closes { Some(&self.name) } else { self.name.strip_prefix("end") }
    }
}
