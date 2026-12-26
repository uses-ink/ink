use scraper::{ElementRef, Html, Selector};

use super::Context;

/// A page of the site, parsed, to check by CSS selector.
#[derive(Debug)]
pub struct PageCheck<'a> {
    cx: Context<'a>,
    route: String,
    source: String,
    html: Html,
}

/// The elements a selector found on a page, to check further.
#[derive(Debug)]
pub struct Found<'p> {
    page: &'p PageCheck<'p>,
    selector: String,
    elements: Vec<ElementRef<'p>>,
}

impl<'a> PageCheck<'a> {
    pub(super) fn new(cx: Context<'a>, route: &str, bytes: &[u8]) -> Self {
        let source = String::from_utf8_lossy(bytes).into_owned();
        let html = Html::parse_document(&source);
        Self { cx, route: route.to_owned(), source, html }
    }

    /// The page as served.
    #[must_use]
    pub fn source(&self) -> &str {
        &self.source
    }

    /// The parsed page.
    #[must_use]
    pub fn html(&self) -> &Html {
        &self.html
    }

    /// Asserts a selector finds at least one element, and returns them.
    ///
    /// # Panics
    /// When it finds none, or is no selector.
    #[must_use]
    #[track_caller]
    pub fn has(&self, selector: &str) -> Found<'_> {
        let found = self.select(selector);
        if found.elements.is_empty() {
            self.fail(&format!("expected `{selector}` to find something"));
        }
        found
    }

    /// Asserts a selector finds nothing.
    ///
    /// # Panics
    /// When it finds something.
    #[track_caller]
    pub fn lacks(&self, selector: &str) -> &Self {
        let found = self.select(selector);
        if let Some(first) = found.elements.first() {
            self.fail(&format!("expected `{selector}` to find nothing, found {}", first.html()));
        }
        self
    }

    /// Asserts the page's source holds this text.
    ///
    /// # Panics
    /// When it does not.
    #[track_caller]
    pub fn contains(&self, text: &str) -> &Self {
        if !self.source.contains(text) {
            self.fail(&format!("expected the source to hold {text:?}"));
        }
        self
    }

    /// Asserts the page's source does not hold this text.
    ///
    /// # Panics
    /// When it does.
    #[track_caller]
    pub fn omits(&self, text: &str) -> &Self {
        if self.source.contains(text) {
            self.fail(&format!("expected the source not to hold {text:?}"));
        }
        self
    }

    /// The text directly inside every element a selector finds, without its child elements' text.
    #[must_use]
    #[track_caller]
    pub fn own(&self, selector: &str) -> Vec<String> {
        let direct = |e: &ElementRef<'_>| -> String {
            e.children().filter_map(|node| node.value().as_text().map(|text| text.to_string())).collect()
        };
        self.select(selector)
            .elements
            .iter()
            .map(|e| direct(e).split_whitespace().collect::<Vec<_>>().join(" "))
            .collect()
    }

    /// The value of an attribute on every element a selector finds that has it.
    #[must_use]
    #[track_caller]
    pub fn attrs(&self, selector: &str, name: &str) -> Vec<String> {
        self.select(selector).elements.iter().filter_map(|e| e.attr(name)).map(str::to_owned).collect()
    }

    /// Asserts `found` equals `wanted`, showing both as a diff and the page beside them.
    ///
    /// # Panics
    /// When they differ.
    #[track_caller]
    pub fn expect<T: std::fmt::Debug + PartialEq>(&self, what: &str, found: &T, wanted: &T) -> &Self {
        if let Some(diff) = Context::differ(found, wanted) {
            self.fail(&format!("{what}\n{diff}"));
        }
        self
    }

    /// The text of every element a selector finds, trimmed.
    #[must_use]
    #[track_caller]
    pub fn all(&self, selector: &str) -> Vec<String> {
        self.select(selector).texts()
    }

    #[track_caller]
    fn select(&self, selector: &str) -> Found<'_> {
        let parsed = Selector::parse(selector).unwrap_or_else(|e| panic!("`{selector}` is no CSS selector: {e}"));
        Found { page: self, selector: selector.to_owned(), elements: self.html.select(&parsed).collect() }
    }

    #[track_caller]
    fn fail(&self, what: &str) -> ! {
        panic!("case {}: page {}: {what}\n\n{}", self.cx.name, self.route, Context::lines(&self.source));
    }
}

impl Found<'_> {
    /// The text of each element, whitespace collapsed.
    #[must_use]
    pub fn texts(&self) -> Vec<String> {
        self.elements
            .iter()
            .map(|e| e.text().collect::<Vec<_>>().join("").split_whitespace().collect::<Vec<_>>().join(" "))
            .collect()
    }

    /// Asserts one of the elements holds this text.
    ///
    /// # Panics
    /// When none does.
    #[track_caller]
    pub fn text(self, text: &str) -> Self {
        let texts = self.texts();
        if !texts.iter().any(|t| t.contains(text)) {
            self.page.fail(&format!("expected `{}` to hold {text:?}, it holds {texts:?}", self.selector));
        }
        self
    }

    /// Asserts how many elements it found.
    ///
    /// # Panics
    /// When the count differs.
    #[track_caller]
    pub fn count(self, n: usize) -> Self {
        if self.elements.len() != n {
            self.page.fail(&format!("expected `{}` to find {n}, it found {}", self.selector, self.elements.len()));
        }
        self
    }

    /// Asserts one of the elements has this attribute with this value.
    ///
    /// # Panics
    /// When none has.
    #[track_caller]
    pub fn attr(self, name: &str, value: &str) -> Self {
        let values: Vec<&str> = self.elements.iter().filter_map(|e| e.attr(name)).collect();
        if !values.contains(&value) {
            self.page.fail(&format!("expected `{}` with {name}={value:?}, found {values:?}", self.selector));
        }
        self
    }
}
