use std::fmt;
use std::marker::PhantomData;
use std::ops::Range;

use serde::de::value::MapAccessDeserializer;
use serde::de::{Deserialize, Deserializer, Error, IgnoredAny, MapAccess, SeqAccess, Visitor};
use toml::value::Datetime;

use super::Syntax;
use super::syntax::Spread;

/// A value and the bytes of the text it was typed in.
pub struct Placed<S, T> {
    /// The value.
    pub value: T,
    /// The bytes it covers.
    pub at: Range<usize>,
    /// The bytes it was typed in, elsewhere when it is an alias.
    pub typed: Range<usize>,
    syntax: PhantomData<S>,
}

/// A value of the kinds YAML and TOML both have.
pub enum Raw<S> {
    /// Nothing after the key, or a text of nothing but space.
    Empty,
    /// Text.
    Text(String),
    /// True or false.
    Flag(bool),
    /// A number; what it was typed as is in the text.
    Number,
    /// A date, a time or both, which only TOML tells from text.
    Stamp(Datetime),
    /// A list.
    List(Vec<Placed<S, Self>>),
    /// A table, which no key of ink's takes.
    Table,
}

impl<'de, S: Syntax, T: Deserialize<'de>> Deserialize<'de> for Placed<S, T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (value, Spread { stands, typed }) = S::place(deserializer)?;
        Ok(Self { value, at: stands, typed, syntax: PhantomData })
    }
}

impl<'de, S: Syntax> Deserialize<'de> for Raw<S> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(Any(PhantomData))
    }
}

struct Any<S>(PhantomData<S>);

/// What TOML hands over as a map: a date, or a table.
#[derive(serde::Deserialize)]
#[serde(untagged)]
enum Map {
    Stamp(Datetime),
    Table(IgnoredAny),
}

impl<'de, S: Syntax> Visitor<'de> for Any<S> {
    type Value = Raw<S>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a value")
    }

    fn visit_unit<E: Error>(self) -> Result<Self::Value, E> {
        Ok(Raw::Empty)
    }

    fn visit_none<E: Error>(self) -> Result<Self::Value, E> {
        Ok(Raw::Empty)
    }

    fn visit_some<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        Raw::deserialize(deserializer)
    }

    fn visit_str<E: Error>(self, text: &str) -> Result<Self::Value, E> {
        Ok(if text.trim().is_empty() { Raw::Empty } else { Raw::Text(text.to_owned()) })
    }

    fn visit_string<E: Error>(self, text: String) -> Result<Self::Value, E> {
        self.visit_str(&text)
    }

    fn visit_bool<E: Error>(self, flag: bool) -> Result<Self::Value, E> {
        Ok(Raw::Flag(flag))
    }

    fn visit_i64<E: Error>(self, _: i64) -> Result<Self::Value, E> {
        Ok(Raw::Number)
    }

    fn visit_u64<E: Error>(self, _: u64) -> Result<Self::Value, E> {
        Ok(Raw::Number)
    }

    fn visit_i128<E: Error>(self, _: i128) -> Result<Self::Value, E> {
        Ok(Raw::Number)
    }

    fn visit_u128<E: Error>(self, _: u128) -> Result<Self::Value, E> {
        Ok(Raw::Number)
    }

    fn visit_f64<E: Error>(self, _: f64) -> Result<Self::Value, E> {
        Ok(Raw::Number)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        let mut items = Vec::new();
        while let Some(item) = seq.next_element()? {
            items.push(item);
        }
        Ok(Raw::List(items))
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
        Ok(match Map::deserialize(MapAccessDeserializer::new(map))? {
            Map::Stamp(stamp) => Raw::Stamp(stamp),
            Map::Table(IgnoredAny) => Raw::Table,
        })
    }
}
