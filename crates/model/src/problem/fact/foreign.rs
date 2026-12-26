/// What a writer brought along from another program, which markdown does not have.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, strum::Display, strum::VariantArray)]
pub enum Foreign {
    /// `[[gears]]`, a link of Obsidian.
    #[strum(to_string = "[[ ]] makes no link here, [words](page.md) does")]
    Wikilink,
    /// `%% later %%`, which Obsidian hides.
    #[strum(to_string = "%% hides nothing here, so everyone can read what follows it")]
    Comment,
    /// `==loud==`, which some editors mark as with a pen.
    #[strum(to_string = "== marks nothing here, **words** does")]
    Highlight,
    /// `{{< figure >}}` or `{% image %}`, which Hugo or Jekyll run.
    #[strum(to_string = "nothing runs a template here, so it shows as written")]
    Template,
    /// `[words](my file.md)`, which some editors take for a link.
    #[strum(to_string = "a link to a name with spaces needs < and > around the name, so this shows as written")]
    Spaced,
    /// `$x{$`, which markdown takes for no formula.
    #[strum(
        to_string = "one brace in this formula is alone, so it shows as written: put a backslash before a brace that is a sign"
    )]
    Braces,
    /// `これは**「x」**です`, whose stars markdown takes for no bold: a mark of punctuation is inside, a letter outside.
    #[strum(
        to_string = "** makes nothing bold here, with punctuation just inside it and a letter just outside: put a space outside"
    )]
    Stars,
    /// `## Gears {#teeth}`, a name Hugo and Jekyll give a heading.
    #[strum(to_string = "{{#…}} names no heading here, a link goes by the heading's words")]
    Anchor,
    /// `> [!note] a title`, a callout of Obsidian.
    #[strum(
        to_string = "a callout here is NOTE, TIP, IMPORTANT, WARNING or CAUTION alone on its line, so this is a quote"
    )]
    Callout,
}

impl Foreign {
    /// What it opens with, and what it closes with; nothing when its end may be past other marks.
    #[must_use]
    pub fn marks(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::Wikilink => &[("[[", "]]")],
            Self::Comment => &[("%%", "")],
            Self::Highlight => &[("==", "==")],
            Self::Template => &[("{{", "}}"), ("{%", "%}")],
            Self::Spaced => &[("](", ")")],
            Self::Braces => &[("$", "$")],
            Self::Stars => &[("**", "**")],
            Self::Anchor | Self::Callout => &[],
        }
    }
}
