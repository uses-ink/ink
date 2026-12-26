use std::fmt;
use std::marker::PhantomData;

use serde::de::{Deserialize, Deserializer, MapAccess, Visitor};

use super::raw::{Placed, Raw};
use super::syntax::Syntax;

pub(super) type Entry<S> = (Placed<S, String>, Placed<S, Raw<S>>);

/// Every key and value of a table, in the order the parser gives them.
pub(super) struct Entries<S>(pub(super) Vec<Entry<S>>);

impl<S> Default for Entries<S> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<'de, S: Syntax> Deserialize<'de> for Entries<S> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(Collect(PhantomData))
    }
}

struct Collect<S>(PhantomData<S>);

impl<'de, S: Syntax> Visitor<'de> for Collect<S> {
    type Value = Entries<S>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("keys with values")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut entries = Vec::new();
        while let Some(entry) = map.next_entry()? {
            entries.push(entry);
        }
        Ok(Entries(entries))
    }
}
