mod code;
mod detail;
mod fact;
mod text;
use crate::{Key, Level, Off, Path, Route, Size, Special};
pub use code::Severity;
pub use fact::{
    Barred, Credential, Dropped, Effect, Ending, Flaw, Foreign, Gone, Guess, Holder, Maker, Misfit, Over, Reason,
    Still, Unfed, Unlinked, Unopened,
};
use jiff::civil::Date;
use strum::{Display, EnumDiscriminants, EnumMessage, EnumString, VariantArray};

/// Something wrong or odd in one file, with its facts. Its [`Code`] is its stable name, documented in
/// `docs/reference/codes.md`; its text is for the writer.
#[derive(Debug, Clone, PartialEq, Eq, Hash, EnumDiscriminants)]
#[strum_discriminants(name(Code), doc = "The stable name of a [`Problem`], as reports write it: `ink.link.missing`.")]
#[strum_discriminants(derive(PartialOrd, Ord, Hash, Display, EnumString, VariantArray, EnumMessage))]
#[non_exhaustive]
pub enum Problem {
    /// A file larger than the host allows; skipped.
    #[strum_discriminants(strum(serialize = "ink.file.big"))]
    FileBig(Over),
    /// A symbolic link; not followed.
    #[strum_discriminants(strum(serialize = "ink.file.link"))]
    FileLink,
    /// A name that is not UTF-8, or holds a backslash or a control character; skipped.
    #[strum_discriminants(strum(serialize = "ink.file.name"))]
    FileName,
    /// A text file whose bytes are not UTF-8; skipped.
    #[strum_discriminants(strum(serialize = "ink.file.text"))]
    FileText,
    /// A second file of one meaning: a readme, footer, style or settings file beside another, or a name that differs only in how accents are stored; skipped.
    #[strum_discriminants(strum(serialize = "ink.file.twice"))]
    FileTwice(Path),
    /// A footer, a 404 page or a style sheet in a folder, where it does nothing: only the top of the folder has these.
    #[strum_discriminants(strum(serialize = "ink.file.root"))]
    FileRoot(Special),
    /// A file at the top whose name is one slip from that of a file ink reads, which is not there.
    #[strum_discriminants(strum(serialize = "ink.file.near"))]
    FileNear(&'static str),
    /// A `.txt` file that no page links to, named as a page before `.txt` or on a site with no page: it is no page.
    #[strum_discriminants(strum(serialize = "ink.file.page"))]
    FilePage(String),
    /// A file ink has no use for; skipped.
    #[strum_discriminants(strum(serialize = "ink.file.kind"))]
    FileKind(Ending),
    /// A picture or file that no page shows or links to, so it is not on the site.
    #[strum_discriminants(strum(serialize = "ink.file.unlinked"))]
    FileUnlinked,
    /// A picture or file that several drafts show, so it is on the site once under each.
    #[strum_discriminants(strum(serialize = "ink.file.drafts"))]
    FileDrafts(usize),
    /// A picture or file that was on the site and is not, for no page shows or links to it any more.
    #[strum_discriminants(strum(serialize = "ink.file.gone"))]
    FileGone(Path, Still),
    /// A file that holds a private key; skipped.
    #[strum_discriminants(strum(serialize = "ink.file.key"))]
    FileKey,
    /// What looks like an access token (GitHub, GitLab, npm, AWS, Slack, Stripe) in a text; it stays, as an example may.
    #[strum_discriminants(strum(serialize = "ink.text.token"))]
    Token(Credential),
    /// A file nested deeper than the host allows; skipped.
    #[strum_discriminants(strum(serialize = "ink.file.deep"))]
    FileDeep(usize),
    /// A name with no letters or digits, which makes no address; left out.
    #[strum_discriminants(strum(serialize = "ink.name.empty"))]
    NameEmpty(String),
    /// A name that starts like a date but is not one; a page, not a post.
    #[strum_discriminants(strum(serialize = "ink.name.date"))]
    NameDate(String),
    /// A name too long for its address; left out.
    #[strum_discriminants(strum(serialize = "ink.name.long"))]
    NameLong(Route),
    /// A front matter key that does nothing in this kind of file.
    #[strum_discriminants(strum(serialize = "ink.front.unused"))]
    FrontUnused {
        /// The key.
        key: Key,
    },
    /// Front matter that does not parse; the file is left out, since it may be a draft.
    #[strum_discriminants(strum(serialize = "ink.front.syntax"))]
    FrontSyntax(Reason),
    /// Front matter that nothing closes, with what would; the file is left out, since it may be a draft.
    #[strum_discriminants(strum(serialize = "ink.front.open"))]
    FrontOpen(Option<&'static str>),
    /// More front matter or settings than the host reads; the file is left out, since it may be a draft.
    #[strum_discriminants(strum(serialize = "ink.front.big"))]
    FrontBig(Over),
    /// A front matter key ink does not know.
    #[strum_discriminants(strum(serialize = "ink.front.unknown"))]
    FrontUnknown(Guess),
    /// A front matter value of the wrong kind; it counts as not given.
    #[strum_discriminants(strum(serialize = "ink.front.value"))]
    FrontValue(Misfit),
    /// A settings key ink does not know.
    #[strum_discriminants(strum(serialize = "ink.settings.unknown"))]
    SettingsUnknown(Guess),
    /// Settings in a folder that is no section.
    #[strum_discriminants(strum(serialize = "ink.settings.unused"))]
    SettingsUnused,
    /// A key that does nothing in this settings file: it is for the root one, or for front matter.
    #[strum_discriminants(strum(serialize = "ink.settings.idle"))]
    SettingsIdle {
        /// The key.
        key: Key,
    },
    /// A setting of the wrong kind; it counts as not given.
    #[strum_discriminants(strum(serialize = "ink.settings.value"))]
    SettingsValue(Misfit),
    /// A name under `unlinked` that puts nothing on the site.
    #[strum_discriminants(strum(serialize = "ink.settings.unlinked"))]
    Unlinked(String, Unopened),
    /// A section's settings file that does not parse; it counts as empty.
    #[strum_discriminants(strum(serialize = "ink.settings.syntax"))]
    SettingsSyntax(Reason),
    /// Raw HTML in markdown; left out. A file has one note for each tag.
    #[strum_discriminants(strum(serialize = "ink.md.html"))]
    MarkdownHtml(Dropped),
    /// Something of another program that markdown takes for text; shown as written.
    #[strum_discriminants(strum(serialize = "ink.md.foreign"))]
    MarkdownForeign(Foreign),
    /// A link or picture to a name with spaces and no `<` and `>` around it; shown as written.
    #[strum_discriminants(strum(serialize = "ink.md.spaced"))]
    MarkdownSpaced(String),
    /// A block of code that is never closed, so the rest of the file is in it.
    #[strum_discriminants(strum(serialize = "ink.md.open"))]
    MarkdownOpen,
    /// Markdown nested deeper than the host allows; the deeper levels are flattened.
    #[strum_discriminants(strum(serialize = "ink.md.deep"))]
    MarkdownDeep(usize),
    /// A footnote defined but never cited; left out.
    #[strum_discriminants(strum(serialize = "ink.footnote.unused"))]
    FootnoteUnused(String),
    /// Two footnotes with one label; the first is kept.
    #[strum_discriminants(strum(serialize = "ink.footnote.twice"))]
    FootnoteTwice(String),
    /// A footnote cited but never defined; the citation stays as text.
    #[strum_discriminants(strum(serialize = "ink.footnote.missing"))]
    FootnoteMissing(String),
    /// A link with a scheme ink does not allow (`javascript:`), or no link at all; kept as text.
    #[strum_discriminants(strum(serialize = "ink.link.refused"))]
    LinkRefused {
        /// The link as written.
        link: String,
    },
    /// A picture of another site over plain http, which no browser shows on a site over https; its words are kept.
    #[strum_discriminants(strum(serialize = "ink.picture.http"))]
    PictureHttp(String),
    /// A picture whose place is a page, a folder without a `/` at its end, or a heading; its words are kept.
    #[strum_discriminants(strum(serialize = "ink.picture.page"))]
    PicturePage(String),
    /// A folder that a line shows and that has no picture to show; its words are kept.
    #[strum_discriminants(strum(serialize = "ink.picture.none"))]
    PictureNone(String),
    /// A folder shown among other words, where no album goes; its words are kept.
    #[strum_discriminants(strum(serialize = "ink.picture.line"))]
    PictureLine(String),
    /// A link or picture with no address; its words are kept.
    #[strum_discriminants(strum(serialize = "ink.link.empty"))]
    LinkEmpty,
    /// A link to a file that is not in the folder; kept as text.
    #[strum_discriminants(strum(serialize = "ink.link.missing"))]
    LinkMissing(Guess),
    /// A link to a file of the folder that is not on the site (skipped, a draft); kept as text.
    #[strum_discriminants(strum(serialize = "ink.link.skipped"))]
    LinkSkipped {
        /// The link as written.
        link: String,
        /// Why the file has no address.
        off: Off,
    },
    /// A link to an anchor no heading of its page has; same page: text, other page: the page itself.
    #[strum_discriminants(strum(serialize = "ink.link.anchor"))]
    LinkAnchor(Guess),
    /// A picture ink could not read, so its size is unknown; left out.
    #[strum_discriminants(strum(serialize = "ink.picture.broken"))]
    PictureBroken {
        /// What the decoder says.
        reason: Reason,
    },
    /// An AVIF that carries camera data ink cannot remove; left out.
    #[strum_discriminants(strum(serialize = "ink.picture.metadata"))]
    PictureMetadata,
    /// A drawing with an element that ink does not serve, or that shows a file from elsewhere; it is left out of it.
    #[strum_discriminants(strum(serialize = "ink.picture.part"))]
    PicturePart {
        /// The first such element.
        name: String,
    },
    /// A picture with more pixels than the host serves; left out.
    #[strum_discriminants(strum(serialize = "ink.picture.big"))]
    PictureBig {
        /// Its width in pixels.
        width: u32,
        /// Its height in pixels.
        height: u32,
        /// The most pixels a picture may have.
        limit: u64,
    },
    /// A picture that takes more memory to make smaller than the host gives; left out.
    #[strum_discriminants(strum(serialize = "ink.picture.heavy"))]
    PictureHeavy {
        /// The memory the host gives.
        limit: Size,
    },
    /// A picture that is not in the folder; its alt text stays.
    #[strum_discriminants(strum(serialize = "ink.picture.missing"))]
    PictureMissing(Guess),
    /// A picture with nothing between its brackets, so those who cannot see it miss it.
    #[strum_discriminants(strum(serialize = "ink.picture.alt"))]
    PictureAlt(Option<String>),
    /// Code in a language ink has no colours for; shown plain.
    #[strum_discriminants(strum(serialize = "ink.code.lang"))]
    CodeLang(Guess),
    /// More code than the host colours in one file; what is past that is shown plain.
    #[strum_discriminants(strum(serialize = "ink.code.big"))]
    CodeBig,
    /// A line a writer points at that the code does not have, or a range that ends before it starts: the lines as
    /// written, and how many the code has.
    #[strum_discriminants(strum(serialize = "ink.code.line"))]
    CodeLine(String, usize),
    /// Titles with letters no card can be drawn with, and how many: links to their pages show no picture.
    #[strum_discriminants(strum(serialize = "ink.card.letters"))]
    CardLetters(usize),
    /// A name of the site with such letters, which every card would have.
    #[strum_discriminants(strum(serialize = "ink.card.name"))]
    CardName,
    /// A day of change before the post came out, or still to come; left out.
    #[strum_discriminants(strum(serialize = "ink.date.updated"))]
    Updated(Date),
    /// A command of `LaTeX` that ink does not have; the formula is shown as written.
    #[strum_discriminants(strum(serialize = "ink.math.command"))]
    MathCommand(String),
    /// A name in the math of Typst that means nothing; the formula is shown as written.
    #[strum_discriminants(strum(serialize = "ink.math.name"))]
    MathName(String),
    /// A formula that is not whole or not well formed; shown as written.
    #[strum_discriminants(strum(serialize = "ink.math.syntax"))]
    MathSyntax(Flaw),
    /// A formula nested too deep, or past the math the host draws in one file; shown as written.
    #[strum_discriminants(strum(serialize = "ink.math.big"))]
    MathBig,
    /// A link, picture or footnote in the heading that is the title, of which only the words are kept.
    #[strum_discriminants(strum(serialize = "ink.title.more"))]
    TitleMore,
    /// A heading more than one level below the one before it: whoever moves by headings looks for one missing.
    #[strum_discriminants(strum(serialize = "ink.heading.skip"))]
    HeadingSkip {
        /// The deepest it could be.
        next: Level,
    },
    /// A smaller copy of a picture that has no address of its own.
    #[strum_discriminants(strum(serialize = "ink.picture.copy"))]
    PictureCopy(u32),
    /// Two files that want the same address; the second is left out, and what has it is told.
    #[strum_discriminants(strum(serialize = "ink.route.taken"))]
    RouteTaken(Holder),
    /// Two posts that want the same address; the later one has its date in its own, and what has it is told.
    #[strum_discriminants(strum(serialize = "ink.route.dated"))]
    RouteDated(Holder),
    /// An alias whose address something else has; left out.
    #[strum_discriminants(strum(serialize = "ink.alias.taken"))]
    AliasTaken {
        /// The alias as written.
        alias: String,
        /// What has it.
        by: Holder,
    },
    /// A tag whose address something else has, and what has it; it has no page.
    #[strum_discriminants(strum(serialize = "ink.tag.taken"))]
    TagTaken(String, Holder),
    /// CSS that asks for a style or a font from elsewhere, which no site loads.
    #[strum_discriminants(strum(serialize = "ink.style.barred"))]
    StyleBarred(Barred),
    /// A brace in CSS that is never closed, or closes nothing; browsers drop what is around it.
    #[strum_discriminants(strum(serialize = "ink.style.brace"))]
    StyleBrace,
    /// A `newsletter` on a site with no feed for it to read.
    #[strum_discriminants(strum(serialize = "ink.newsletter.unfed"))]
    NewsletterUnfed(Unfed),
    /// What an entry of `me` does, or that it does nothing.
    #[strum_discriminants(strum(serialize = "ink.me.effect"))]
    MeEffect(Effect),
    /// A file where a long list would go on, so the list stays on one page.
    #[strum_discriminants(strum(serialize = "ink.list.taken"))]
    ListTaken(Route),
    /// A file where the site would be searched, so it cannot be.
    #[strum_discriminants(strum(serialize = "ink.search.taken"))]
    SearchTaken(Route),
    /// A file where all tags would be listed, so they are not.
    #[strum_discriminants(strum(serialize = "ink.tag.list"))]
    TagsTaken(Route),
}
