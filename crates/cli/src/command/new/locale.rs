use std::env;

use icu_locale::LanguageIdentifier;
use model::Lang;

/// The language this computer is set to, by the variables every system but Windows has for it.
pub struct Locale;

impl Locale {
    /// The first of these that is set goes before the others.
    const VARIABLES: [&'static str; 3] = ["LC_ALL", "LC_MESSAGES", "LANG"];

    /// That language; none when nothing says one, for a wrong one is worse than none to who is read to.
    #[expect(clippy::disallowed_methods, reason = "this is the host that passes it in")]
    pub fn lang() -> Option<Lang> {
        Self::of(|name| env::var(name).ok())
    }

    fn of(variable: impl Fn(&str) -> Option<String>) -> Option<Lang> {
        let set = Self::VARIABLES.into_iter().filter_map(variable).find(|set| !set.is_empty())?;
        // `de_AT.UTF-8@euro`: what follows the place is about letters and money. `C` and `POSIX` are no languages.
        let tag = set.split(['.', '@']).next()?.replace('_', "-");
        LanguageIdentifier::try_from_str(&tag).ok()?.to_string().parse().ok()
    }
}

#[cfg(test)]
mod tests {
    use super::Locale;

    #[test]
    fn the_language_of_the_computer_is_read_as_the_system_does() {
        let lang = |set: &[(&str, &str)]| {
            let value = |name: &str| set.iter().find(|(of, _)| *of == name).map(|(_, value)| (*value).to_owned());
            Locale::of(value).map(|lang| lang.as_str().to_owned())
        };
        assert_eq!(lang(&[("LANG", "en_GB.UTF-8")]).as_deref(), Some("en-GB"));
        assert_eq!(lang(&[("LANG", "de_AT@euro")]).as_deref(), Some("de-AT"));
        assert_eq!(lang(&[("LANG", "nl")]).as_deref(), Some("nl"));
        assert_eq!(lang(&[("LANG", "en_US.UTF-8"), ("LC_MESSAGES", "fr_CH.UTF-8")]).as_deref(), Some("fr-CH"));
        assert_eq!(lang(&[("LANG", "en_US.UTF-8"), ("LC_ALL", "")]).as_deref(), Some("en-US"));
        for none in [
            &[][..],
            &[("LANG", "C")],
            &[("LANG", "C.UTF-8")],
            &[("LANG", "POSIX")],
            &[("LANG", "??")],
            &[("LANG", "german")],
        ] {
            assert_eq!(lang(none), None, "{none:?}");
        }
        assert_eq!(lang(&[("LC_ALL", "C"), ("LANG", "en_US.UTF-8")]), None, "what is set first is meant");
    }
}
