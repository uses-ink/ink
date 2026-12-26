use std::fmt;

use model::math::Notation;
use model::{Either, Key, Lang, Look, Special};
use strum::VariantArray as _;

/// The settings file of a new site: every key a site takes, each said and commented out, but for the language where one
/// is known.
pub struct Commented {
    pub lang: Option<Lang>,
}

impl Commented {
    /// What a key does, and a line that would set it.
    fn said(key: Key) -> Option<(String, &'static str)> {
        let (what, example) = match key {
            Key::Title => ("the name at the top; without it, the folder's name", r#"title = "wren""#),
            Key::Description => ("one sentence about the site", r#"description = "bikes, bread and tiny synths""#),
            Key::Look => return Some((format!("how it looks: {}", Either(Look::VARIANTS)), r#"look = "quiet""#)),
            Key::Math => {
                return Some((
                    format!("what formulas are typed in: {}", Either(Notation::VARIANTS)),
                    r#"math = "latex""#,
                ));
            }
            Key::Lang => ("the language you write in", r#"lang = "en""#),
            Key::Author => ("your name in the feed", r#"author = "wren""#),
            Key::Feed => ("a feed of your posts at /feed.xml", "feed = true"),
            Key::Aliases => ("where your feed was before, so its readers stay", r#"aliases = ["/index.xml"]"#),
            Key::Search => ("a page at /search/ that finds what you wrote", "search = true"),
            Key::Credit => ("\"made with ink\" under every page of a site ink hosts", "credit = true"),
            Key::Timezone => ("where the day of a post begins", r#"timezone = "Europe/Berlin""#),
            Key::Me => (
                "where else you are: a page of yours, a mail address readers reply to, an account",
                r#"me = ["https://social.example/@wren"]"#,
            ),
            Key::Mentions => ("what takes in webmentions for you", r#"mentions = "https://webmention.example/wren""#),
            Key::Newsletter => {
                ("where readers sign up to get posts by mail", r#"newsletter = "https://example.com/join""#)
            }
            Key::Server => ("the server you send this folder to, to be told how", r#"server = "example.com""#),
            // An example that named a file would name one the new site does not have.
            Key::Unlinked => {
                ("files that go up though no page links to them, like [\"cv.pdf\", \"press/\"]", "unlinked = []")
            }
            Key::Address
            | Key::Contents
            | Key::Date
            | Key::Draft
            | Key::Image
            | Key::Series
            | Key::Tags
            | Key::Updated => return None,
        };
        Some((what.to_owned(), example))
    }
}

impl fmt::Display for Commented {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "# the settings of your site, all of them optional. take the \"# \" off a line to use it.")?;
        writeln!(f, "# this file is {}, and ink explain says what a note about it means.", Special::Settings)?;
        for &key in Key::SITE {
            let Some((what, example)) = Self::said(key) else { continue };
            if let Some(lang) = self.lang.as_ref().filter(|_| key == Key::Lang) {
                writeln!(f, "\n# {what}, which this computer says is this one\n{key} = \"{}\"", lang.as_str())?;
            } else {
                writeln!(f, "\n# {what}\n# {example}")?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use model::Key;

    use super::Commented;

    #[test]
    fn every_key_of_a_site_is_in_it_with_a_line_that_would_set_it() {
        let text = Commented { lang: None }.to_string();
        for &key in Key::SITE {
            assert!(text.contains(&format!("\n# {key} = ")), "{key}");
        }
    }

    #[test]
    fn the_language_is_set_where_one_is_known() {
        let text = Commented { lang: "pt-BR".parse().ok() }.to_string();
        assert_eq!(
            text.lines().filter(|line| !line.is_empty() && !line.starts_with('#')).collect::<Vec<_>>(),
            ["lang = \"pt-BR\""]
        );
    }
}
