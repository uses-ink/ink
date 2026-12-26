use super::Rule;
use super::sheet::Sheet;
use crate::repo::Repo;

/// A sheet says `text-decoration` with the line alone, and its colour and style by their own names. Safari before 26.2
/// does not read the others there: with a `var()` among them it draws no line at all.
pub struct Longhand;

impl Longhand {
    const LINES: [&str; 5] = ["none", "underline", "overline", "line-through", "inherit"];
}

impl Rule for Longhand {
    const NAME: &'static str = "longhand";

    fn breaches(repo: &Repo) -> Vec<(String, String)> {
        let read = |(name, source): (&str, &syn::Result<syn::File>)| {
            // A file that does not parse is for `names` to tell.
            let sheet = source.as_ref().map(Sheet::of).unwrap_or_default();
            let mut found = Vec::new();
            for declaration in sheet.0.into_iter().filter(|declaration| declaration.name == "text-decoration") {
                let line = declaration.value.clone().into_iter().next().map_or(0, |token| token.span().start().line);
                let value: String = declaration.value.into_iter().map(|token| token.to_string()).collect();
                if !Self::LINES.contains(&value.as_str()) {
                    let says = "text-decoration takes the line alone: give text-decoration-color or -style by name";
                    found.push((format!("{name}:{line}"), says.to_owned()));
                }
            }
            found
        };
        repo.sources().filter(|(name, _)| name.starts_with("crates/")).flat_map(read).collect()
    }
}
