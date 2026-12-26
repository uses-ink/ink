/// Heading depth, 1 to 6, shown as markdown writes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, strum::Display)]
pub enum Level {
    /// `#`
    #[strum(serialize = "#")]
    One,
    /// `##`
    #[strum(serialize = "##")]
    Two,
    /// `###`
    #[strum(serialize = "###")]
    Three,
    /// `####`
    #[strum(serialize = "####")]
    Four,
    /// `#####`
    #[strum(serialize = "#####")]
    Five,
    /// `######`
    #[strum(serialize = "######")]
    Six,
}

impl Level {
    /// The deepest a heading may be after one of level `last`, or as the first under the page's title, for a
    /// reader who moves by headings to miss nothing.
    #[must_use]
    pub fn under(last: Option<Self>) -> Self {
        match last {
            None => Self::Two,
            Some(Self::One | Self::Two) => Self::Three,
            Some(Self::Three) => Self::Four,
            Some(Self::Four) => Self::Five,
            Some(Self::Five | Self::Six) => Self::Six,
        }
    }
}
