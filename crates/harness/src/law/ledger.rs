use std::collections::BTreeSet;

use model::Fate;

use super::{Breach, Law, View};

/// The report has one line per file, and every route it promises is on the site.
#[derive(Debug, Clone, Copy, Default)]
pub struct Ledger;

impl Law for Ledger {
    const NAME: &'static str = "ledger";

    fn breaches(&self, view: &View<'_>) -> Vec<Breach> {
        let mut breaches = Vec::new();
        let mut seen = BTreeSet::new();
        for file in view.report.files() {
            if !seen.insert(file.name.as_str()) {
                breaches.push(Breach::of::<Self>(file.name.as_str(), "two report lines"));
            }
            if let Fate::Published(_, route) = &file.fate
                && view.artifacts.get(route).is_none()
            {
                breaches.push(Breach::of::<Self>(
                    file.name.as_str(),
                    format!("the report promises {route}, the site does not hold it"),
                ));
            }
        }
        breaches
    }
}
