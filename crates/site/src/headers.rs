use model::Media;

use crate::emit::Speculation;

/// The response headers every host sends with a file of a site, so the policy has one home.
pub struct Headers;

/// Styles, fonts and pictures come from the site, pictures also from the web; scripts as given.
macro_rules! policy {
    ($scripts:literal) => {
        concat!(
            "default-src 'none'; ",
            $scripts,
            "; style-src 'self'; font-src 'self'; img-src 'self' https: data:; ",
            "base-uri 'none'; form-action 'none'; frame-ancestors 'none'"
        )
    };
}

/// No script runs on an ink site.
const POLICY: &str = policy!("script-src 'none'");

/// The page a site is searched on sends its form to the site, and asks nobody else for anything.
macro_rules! searched {
    ($scripts:literal) => {
        concat!(
            "default-src 'none'; ",
            $scripts,
            "; style-src 'self'; font-src 'self'; img-src 'self' data:; ",
            "base-uri 'none'; form-action 'self'; frame-ancestors 'none'"
        )
    };
}

/// ink's own pages run the one script that moves the little guy.
const HOME: &str = policy!("script-src 'self'");

/// A preview runs the one script that reloads it, which asks the preview for news.
const PREVIEW: &str = policy!("script-src 'self'; connect-src 'self'");

impl Headers {
    /// The headers for a file of this kind, besides its length and encoding. Every kind gets the policy:
    /// an SVG opened on its own is a document that could run script.
    #[must_use]
    pub fn of(media: Media) -> Vec<(&'static str, &'static str)> {
        Self::under(POLICY, media)
    }

    /// The same for a file that is only for who has its address: the address goes to no other site, search engines
    /// are told to leave it, and nothing is loaded before it is asked for.
    #[must_use]
    pub fn shut(media: Media) -> Vec<(&'static str, &'static str)> {
        let mut headers = Self::of(media);
        headers.retain(|(name, _)| *name != "speculation-rules");
        for (name, value) in &mut headers {
            if *name == "referrer-policy" {
                *value = "no-referrer";
            }
        }
        headers.push(("x-robots-tag", "noindex, noarchive"));
        headers
    }

    /// The same for a preview on the writer's own machine, whose pages reload themselves.
    #[must_use]
    pub fn preview(media: Media) -> Vec<(&'static str, &'static str)> {
        Self::under(if media == Media::Html { PREVIEW } else { POLICY }, media)
    }

    /// The same for ink's own pages, whose script is ink's.
    #[must_use]
    pub fn home(media: Media) -> Vec<(&'static str, &'static str)> {
        Self::under(if media == Media::Html { HOME } else { POLICY }, media)
    }

    /// The headers for the page a site is searched on: nobody keeps it, and no other site hears what was typed.
    #[must_use]
    pub fn search() -> [(&'static str, &'static str); 6] {
        Self::searched(searched!("script-src 'none'"))
    }

    /// The same for a preview, whose pages reload themselves.
    #[must_use]
    pub fn tried() -> [(&'static str, &'static str); 6] {
        Self::searched(searched!("script-src 'self'; connect-src 'self'"))
    }

    fn searched(policy: &'static str) -> [(&'static str, &'static str); 6] {
        [
            ("content-type", Media::Html.into()),
            ("x-content-type-options", "nosniff"),
            ("referrer-policy", "same-origin"),
            ("content-security-policy", policy),
            ("cache-control", "no-store"),
            ("x-robots-tag", "noindex"),
        ]
    }

    fn under(policy: &'static str, media: Media) -> Vec<(&'static str, &'static str)> {
        // A feed goes out as plain XML: browsers show it with its sheet only then, and a reader goes by what is in it.
        let kind = if media == Media::Atom { Media::Xml } else { media };
        let mut headers = vec![
            ("content-type", kind.into()),
            ("x-content-type-options", "nosniff"),
            ("referrer-policy", "strict-origin-when-cross-origin"),
            ("content-security-policy", policy),
        ];
        if media == Media::Html {
            headers.push(("speculation-rules", Speculation::HEADER));
        }
        // A feed is for any reader to fetch, one that runs in a browser too; nothing else is.
        if media == Media::Atom {
            headers.push(("access-control-allow-origin", "*"));
        }
        headers
    }
}

#[cfg(test)]
mod tests {
    use model::Media;
    use strum::VariantArray as _;

    use super::Headers;

    fn header(headers: &[(&'static str, &'static str)], name: &str) -> &'static str {
        headers.iter().find(|(held, _)| *held == name).unwrap().1
    }

    #[test]
    fn every_file_of_a_site_is_kept_from_running_anything() {
        for &media in Media::VARIANTS {
            let headers = Headers::of(media);
            assert_eq!(
                header(&headers, "content-security-policy"),
                "default-src 'none'; script-src 'none'; style-src 'self'; font-src 'self'; \
                 img-src 'self' https: data:; base-uri 'none'; form-action 'none'; frame-ancestors 'none'"
            );
            assert_eq!(header(&headers, "x-content-type-options"), "nosniff");
            assert_eq!(header(&headers, "referrer-policy"), "strict-origin-when-cross-origin");
            let kind = if media == Media::Atom { Media::Xml } else { media };
            assert_eq!(header(&headers, "content-type"), <&str>::from(kind));
        }
    }

    #[test]
    fn a_feed_and_nothing_else_may_be_fetched_from_anywhere() {
        for &media in Media::VARIANTS {
            for headers in [Headers::of(media), Headers::preview(media), Headers::home(media)] {
                let open = headers.iter().find(|(name, _)| *name == "access-control-allow-origin");
                assert_eq!(open.map(|(_, whose)| *whose), (media == Media::Atom).then_some("*"), "{media:?}");
            }
        }
    }

    #[test]
    fn only_the_pages_of_a_preview_and_of_ink_itself_run_a_script() {
        for &media in Media::VARIANTS {
            for headers in [Headers::preview(media), Headers::home(media)] {
                let policy = header(&headers, "content-security-policy");
                assert_eq!(policy.contains("script-src 'self'"), media == Media::Html);
                assert!(!policy.contains("unsafe"));
            }
        }
    }
}
