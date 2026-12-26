use super::Problem;
use crate::{Curly, Key, YearLast};

impl Problem {
    /// What to say at the place it is about, beside its text: a parser's words, what was probably meant, what
    /// was wanted instead.
    #[must_use]
    pub fn detail(&self) -> Option<String> {
        match self {
            Self::FrontSyntax(reason) | Self::SettingsSyntax(reason) | Self::PictureBroken { reason } => {
                Some(reason.to_string())
            }
            Self::MathSyntax(flaw) => Some(flaw.to_string()),
            Self::NameDate { text } if YearLast::is(text) => {
                Some("write the year first to make it a post, as yyyy-mm-dd".to_owned())
            }
            Self::FrontValue(misfit)
                if matches!(misfit.key, Key::Date | Key::Updated) && YearLast::is(&misfit.text) =>
            {
                Some("write the year first, as yyyy-mm-dd".to_owned())
            }
            Self::FilePage(name) => Some(format!("to make it a page, name it {name}")),
            Self::MarkdownSpaced(written) => Some(format!("write {written}")),
            Self::FrontValue(misfit) | Self::SettingsValue(misfit) if Curly::opening(&misfit.text).is_some() => {
                Curly::opening(&misfit.text).map(|curly| curly.to_string())
            }
            Self::FrontValue(misfit) | Self::SettingsValue(misfit) => {
                Some(misfit.meant().question().unwrap_or_else(|| format!("wanted {}", misfit.wanted)))
            }
            Self::FrontUnknown(guess)
            | Self::SettingsUnknown(guess)
            | Self::LinkMissing(guess)
            | Self::LinkAnchor(guess)
            | Self::PictureMissing(guess)
            | Self::CodeLang(guess) => guess.near.question(),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{Guess, Key, Misfit, Near, Problem};

    #[test]
    fn the_text_says_what_is_wrong_and_the_detail_what_was_wanted() {
        let misfit = Misfit { key: Key::Look, text: "fancy".to_owned(), wanted: "quiet or plain".to_owned() };
        let problem = Problem::FrontValue(misfit);
        assert_eq!(problem.to_string(), "look cannot be fancy");
        assert_eq!(problem.detail().as_deref(), Some("wanted quiet or plain"));
        let slip = Misfit { key: Key::Look, text: "Mno".to_owned(), wanted: "mono or plain".to_owned() };
        assert_eq!(Problem::SettingsValue(slip).detail().as_deref(), Some("did you mean mono?"));
        let guess = Guess { written: "a.md".to_owned(), near: Near::default() };
        assert_eq!(Problem::LinkMissing(guess).detail(), None);
    }
}
