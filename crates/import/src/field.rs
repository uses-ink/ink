/// What front matter says in other programs, under any name it has there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, strum::EnumString)]
#[strum(ascii_case_insensitive, serialize_all = "lowercase")]
pub enum Field {
    /// The title.
    Title,
    /// The day.
    #[strum(serialize = "date", serialize = "publishdate")]
    Date,
    /// A sentence about it.
    #[strum(serialize = "description", serialize = "summary", serialize = "excerpt", serialize = "subtitle")]
    Description,
    /// Not to be seen.
    Draft,
    /// To be seen, which is the same said the other way round.
    #[strum(serialize = "published", serialize = "publish")]
    Published,
    /// Who may see it or until when, which ink has nothing for.
    #[strum(
        serialize = "password",
        serialize = "expirydate",
        serialize = "unpublishdate",
        serialize = "build",
        serialize = "_build",
        serialize = "headless",
        serialize = "private",
        serialize = "hidden",
        serialize = "unlisted"
    )]
    Hidden,
    /// The same for all in its folder.
    Cascade,
    /// What it is about. A category is a tag to ink.
    #[strum(serialize = "tags", serialize = "tag", serialize = "categories", serialize = "category")]
    Tags,
    /// Addresses it had before.
    #[strum(serialize = "aliases", serialize = "redirect_from")]
    Aliases,
    /// The picture for it.
    #[strum(serialize = "image", serialize = "images", serialize = "cover", serialize = "thumbnail")]
    Image,
    /// What it is a part of.
    Series,
    /// Whether it lists its headings.
    #[strum(serialize = "toc", serialize = "showtoc")]
    Contents,
    /// The last part of its address.
    Slug,
    /// Its whole address.
    #[strum(serialize = "url", serialize = "permalink")]
    Address,
}
