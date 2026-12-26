use strum::EnumMessage as _;

/// The media type of a file ink writes or keeps.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    strum::Display,
    strum::EnumString,
    strum::IntoStaticStr,
    strum::VariantArray,
    strum::EnumMessage,
)]
pub enum Media {
    /// `text/html`
    #[strum(serialize = "text/html; charset=utf-8")]
    Html,
    /// `text/css`
    #[strum(serialize = "text/css; charset=utf-8")]
    Css,
    /// An Atom feed.
    #[strum(serialize = "application/atom+xml")]
    Atom,
    /// A sitemap or other XML.
    #[strum(serialize = "application/xml")]
    Xml,
    /// Speculation rules: which links a browser may load before they are followed.
    #[strum(serialize = "application/speculationrules+json")]
    Rules,
    /// Plain text (`robots.txt`).
    #[strum(serialize = "text/plain; charset=utf-8")]
    Text,
    /// A table as text.
    #[strum(serialize = "text/csv; charset=utf-8")]
    Csv,
    /// A document to print.
    #[strum(serialize = "application/pdf")]
    Pdf,
    /// A book for a reader of books.
    #[strum(serialize = "application/epub+zip")]
    Epub,
    /// JavaScript, which only ink's own pages and a preview run.
    #[strum(serialize = "text/javascript; charset=utf-8")]
    Script,
    /// A WOFF2 font.
    #[strum(serialize = "font/woff2")]
    Woff2,
    /// JPEG.
    #[strum(serialize = "image/jpeg", message = "JPEG")]
    Jpeg,
    /// PNG.
    #[strum(serialize = "image/png", message = "PNG")]
    Png,
    /// WebP.
    #[strum(serialize = "image/webp", message = "WebP")]
    Webp,
    /// AVIF.
    #[strum(serialize = "image/avif", message = "AVIF")]
    Avif,
    /// GIF.
    #[strum(serialize = "image/gif", message = "GIF")]
    Gif,
    /// SVG, served as an image only.
    #[strum(serialize = "image/svg+xml", message = "SVG")]
    Svg,
}

impl Media {
    /// Whether it is text that compresses, so a sink may keep compressed copies beside it.
    #[must_use]
    pub fn compresses(self) -> bool {
        matches!(
            self,
            Self::Html
                | Self::Css
                | Self::Atom
                | Self::Xml
                | Self::Rules
                | Self::Text
                | Self::Csv
                | Self::Script
                | Self::Svg
        )
    }
}

impl Media {
    /// The pictures that programs which show one beside a link know.
    pub const PREVIEWS: [Self; 4] = [Self::Jpeg, Self::Png, Self::Webp, Self::Gif];

    /// What people call a kind of picture: `JPEG`. Any other goes by its type.
    #[must_use]
    pub fn name(self) -> &'static str {
        self.get_message().unwrap_or(self.into())
    }

    /// Whether the programs that show a picture beside a link know this kind.
    #[must_use]
    pub fn previews(self) -> bool {
        Self::PREVIEWS.contains(&self)
    }

    /// The media type for a file extension of what a reader takes home as it is, if ink serves such files. None can
    /// run anything on the site.
    #[must_use]
    pub fn file(extension: &str) -> Option<Self> {
        match extension {
            "pdf" => Some(Self::Pdf),
            "epub" => Some(Self::Epub),
            "txt" => Some(Self::Text),
            "csv" => Some(Self::Csv),
            _ => None,
        }
    }

    /// The picture media type for a file extension, if ink keeps such pictures.
    #[must_use]
    pub fn picture(extension: &str) -> Option<Self> {
        match extension {
            "jpg" | "jpeg" => Some(Self::Jpeg),
            "png" => Some(Self::Png),
            "webp" => Some(Self::Webp),
            "avif" => Some(Self::Avif),
            "gif" => Some(Self::Gif),
            "svg" => Some(Self::Svg),
            _ => None,
        }
    }
}
