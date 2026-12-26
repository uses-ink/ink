use jiff::civil::Date;
use unspliced::{Halt, Out, Renderable, html};

/// What a page says of itself to whoever shows a link to it, as Open Graph has it.
pub struct Graph<'a> {
    pub title: &'a str,
    /// The site's name.
    pub site: &'a str,
    /// Whether it is a writing or a list, and not the front.
    pub article: bool,
    pub url: String,
    pub description: Option<&'a str>,
    pub published: Option<Date>,
    pub updated: Option<Date>,
    pub picture: Option<Shown<'a>>,
}

/// The picture beside such a link.
pub struct Shown<'a> {
    pub url: String,
    pub size: Option<(u32, u32)>,
    /// What it shows.
    pub said: Option<&'a str>,
}

impl Renderable for Graph<'_> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        let Self { title, site, article, url, description, published, updated, picture } = self;
        let kind = if *article { "article" } else { "website" };
        let [published, updated] = [published, updated].map(|day| day.map(|day| day.to_string()));
        html! {
            meta property="og:title" content=(*title);
            meta property="og:site_name" content=(*site);
            meta property="og:type" content=(kind);
            meta property="og:url" content=(url.as_str());
            @if let Some(description) = description { meta property="og:description" content=(*description); }
            @if let Some(day) = &published { meta property="article:published_time" content=(day.as_str()); }
            @if let Some(day) = &updated { meta property="article:modified_time" content=(day.as_str()); }
            @if let Some(Shown { url, size, said }) = picture {
                meta property="og:image" content=(url.as_str());
                @if let Some(said) = said { meta property="og:image:alt" content=(*said); }
                @if let Some((width, height)) = size {
                    meta property="og:image:width" content=(width);
                    meta property="og:image:height" content=(height);
                }
                meta name="twitter:card" content="summary_large_image";
            }
        }
        .render_to(out)
    }
}
