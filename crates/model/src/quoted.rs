use std::borrow::Cow;

use shlex::Quoter;

/// What is printed for someone to type into a shell: the one place that quotes it.
#[derive(Debug, Clone, Copy)]
pub struct Quoted;

impl Quoted {
    /// Words as a shell reads them back.
    #[must_use]
    pub fn line(words: &[&str]) -> String {
        // Only a zero has no quotes, and it is let through.
        Quoter::new().allow_nul(true).join(words.iter().copied()).unwrap_or_default()
    }

    /// A path as a program is to be given it: with `./` before one it would take for a flag, or for a server
    /// because of its colon.
    #[must_use]
    pub fn path(path: &str) -> Cow<'_, str> {
        let colon = path.find(':').is_some_and(|colon| path.find('/').is_none_or(|slash| colon < slash));
        if path.starts_with('-') || colon { format!("./{path}").into() } else { path.into() }
    }
}

#[cfg(test)]
mod tests {
    use super::Quoted;

    #[test]
    fn a_folder_is_read_as_one_whatever_its_name() {
        for (folder, typed) in [
            ("notes", "notes"),
            ("-dash", "./-dash"),
            ("a:b", "./a:b"),
            ("/srv/a:b", "/srv/a:b"),
            ("my blog", "my blog"),
        ] {
            assert_eq!(Quoted::path(folder), typed);
        }
        assert_eq!(Quoted::line(&["ink", "serve", "my blog"]), "ink serve 'my blog'");
        assert_eq!(Quoted::line(&["ink", "serve", "it's"]), r#"ink serve "it's""#);
    }
}
