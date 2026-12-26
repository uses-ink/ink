use model::{Artifacts, Emit, Failed, Media, Report, Route, Site};

/// The speculation rules a page's `Speculation-Rules` header names: a page a reader hovers is loaded
/// before the click, with no script on the page.
#[derive(Debug, Clone, Copy, Default)]
pub struct Speculation;

/// Where the rules live, from the site's root.
macro_rules! path {
    () => {
        "ink/rules.json"
    };
}

impl Speculation {
    /// The `Speculation-Rules` header naming them: a quoted URL.
    pub const HEADER: &'static str = concat!("\"/", path!(), "\"");

    /// Where the rules live.
    #[must_use]
    pub fn route() -> Route {
        Route::file(path!())
    }
}

impl Emit for Speculation {
    fn emit(&self, _site: &Site, out: &mut Artifacts, _report: &mut Report) -> exn::Result<(), Failed> {
        let rules = r#"{"prerender":[{"where":{"href_matches":"/*"},"eagerness":"moderate"}]}"#;
        out.put(Self::route(), Media::Rules, rules.as_bytes())?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Speculation;

    #[test]
    fn the_header_names_the_route_the_rules_are_written_to() {
        assert_eq!(Speculation::HEADER, format!("\"{}\"", Speculation::route().href()));
    }
}
