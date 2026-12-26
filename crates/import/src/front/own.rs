use model::Key;
use serde::ser::{Serialize, SerializeMap as _, Serializer};
use site::Cut;

use crate::table::Value;

/// Front matter or settings of ink's, in the order they are written.
#[derive(Debug, Clone, Default)]
pub struct Own(Vec<(Key, Value)>);

impl Own {
    /// That it is a draft.
    pub fn draft() -> Self {
        Self(vec![(Key::Draft, Value::Flag(true))])
    }

    /// Adds a key, if there is something to say.
    pub fn say(&mut self, key: Key, value: Option<Value>) {
        self.0.extend(value.map(|value| (key, value)));
    }

    /// Adds a key that is not there yet.
    pub fn or(&mut self, key: Key, value: Option<Value>) {
        if self.0.iter().all(|(there, _)| *there != key) {
            self.say(key, value);
        }
    }

    /// Adds a key with a list, if there is something in it.
    pub fn list(&mut self, key: Key, words: Vec<String>) {
        let items: Vec<Value> = words.into_iter().map(Value::Text).collect();
        self.say(key, (!items.is_empty()).then_some(Value::List(items)));
    }

    /// A file with these above its text.
    pub fn around(&self, body: &str) -> String {
        // It cannot fail: every key is a word, and no value holds a type YAML has not.
        match serde_saphyr::to_string(self) {
            Ok(text) if !self.is_empty() => {
                format!("---\n{}\n---\n\n{}", text.trim_end(), body.trim_start_matches(['\r', '\n']))
            }
            // A rule that was below the front matter would be the start of one: a line above keeps it a rule.
            _ if matches!(Cut::of(body), Some(Ok(_))) => format!("\n{body}"),
            _ => body.to_owned(),
        }
    }

    /// Only the keys that mean something in this kind of file.
    pub fn only(mut self, used: &[Key]) -> Self {
        self.0.retain(|(key, _)| used.contains(key));
        self
    }

    /// Whether nothing is said.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl Serialize for Own {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (key, value) in &self.0 {
            map.serialize_entry(&key.to_string(), value)?;
        }
        map.end()
    }
}
