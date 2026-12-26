use super::{Context, Outcome};
use crate::law::Law;

impl<L: Law> Outcome<L> {
    /// Snapshots the report under the case's name.
    pub fn snapshot_report(&self) {
        self.snapshot("report", &self.report());
    }

    /// Snapshots the list of routes under the case's name.
    pub fn snapshot_routes(&self) {
        self.snapshot("routes", &self.routes().join("\n"));
    }

    /// Snapshots any file of the site as text under the case's name.
    ///
    /// # Panics
    /// When the site holds nothing there.
    #[track_caller]
    pub fn snapshot_text(&self, route: &str) {
        self.snapshot_at("file", route, &String::from_utf8_lossy(&self.served(route).bytes));
    }

    /// Snapshots a page, one tag per line, under the case's name.
    #[track_caller]
    pub fn snapshot_page(&self, route: &str) {
        self.snapshot_at("page", route, self.page(route).source());
    }

    fn snapshot_at(&self, what: &str, route: &str, markup: &str) {
        let slug: String = route.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
        self.snapshot(&format!("{what}{}", slug.trim_end_matches('-')), &Context::lines(markup));
    }

    fn snapshot(&self, what: &str, value: &str) {
        let mut settings = insta::Settings::clone_current();
        settings.set_snapshot_path(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("snapshots"));
        settings.set_prepend_module_to_snapshot(false);
        settings.set_omit_expression(true);
        let name = format!("{}-{what}", self.case.name().replace('/', "-"));
        settings.bind(|| insta::assert_snapshot!(name, value));
    }
}
