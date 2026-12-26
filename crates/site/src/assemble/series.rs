use std::collections::BTreeMap;

use model::{Series, Writing, WritingId};

use super::tag::Tags;

/// The series each writing says it is a part of.
pub struct Named(pub Vec<Option<String>>);

impl Named {
    /// Each with its parts in the order they are read: by date, then by name. Capitals make no other series, as they make
    /// no other tag. A part alone is no series yet.
    pub fn all(self, writings: &[Writing]) -> Vec<Series> {
        let mut found: BTreeMap<String, Vec<(WritingId, &Writing, String)>> = BTreeMap::new();
        for (n, (name, writing)) in self.0.into_iter().zip(writings).enumerate() {
            let Some(name) = name.map(|name| name.trim().to_owned()).filter(|name| !name.is_empty()) else { continue };
            found.entry(Tags::folded(&name)).or_default().push((WritingId(n), writing, name));
        }
        let ordered = found.into_values().filter(|parts| parts.len() > 1).filter_map(|mut parts| {
            parts.sort_by_key(|(_, writing, _)| (writing.date().is_none(), writing.date(), &writing.source));
            let name = parts.first()?.2.clone();
            Some(Series { name, parts: parts.into_iter().map(|(id, ..)| id).collect() })
        });
        ordered.collect()
    }
}
