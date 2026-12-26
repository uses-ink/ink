use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use jiff::civil::{Date, DateTime};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::{DeserializeAs, InspectError, Same, VecSkipError};

use super::run::{Day, Step as _};

/// What is counted for each of several things.
pub trait Weigh: Default + Clone {
    /// How much it is worth keeping, the least going first: how much there was lately, then in all.
    fn weight(&self, now: DateTime) -> (u64, u64);

    /// The last day up to this one that anything was counted on and that is still told apart.
    fn last(&self, by: Day) -> Option<Day>;

    /// Adds what another counted later.
    fn merge(&mut self, other: &Self);

    /// Lets go of what is over by now.
    fn trim(&mut self, now: DateTime);
}

/// A count for each of at most `MOST` things. A stranger can make up names without end, so none of what is counted by name
/// is held in anything else.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(into = "Vec<(K, V)>")]
#[serde(bound(serialize = "K: Ord + Clone + Serialize, V: Weigh + Serialize"))]
pub struct Few<K: Ord, V, const MOST: usize>(BTreeMap<K, V>);

impl<K: Ord, V, const MOST: usize> Default for Few<K, V, MOST> {
    fn default() -> Self {
        Self(BTreeMap::new())
    }
}

/// One that cannot be read is left out, and costs none of the others.
impl<'de, K, V, const MOST: usize> Deserialize<'de> for Few<K, V, MOST>
where
    K: Ord + Deserialize<'de>,
    V: Weigh + Deserialize<'de>,
{
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let all: Vec<(K, V)> = VecSkipError::<Same, Unread>::deserialize_as(from)?;
        let mut few = Self::default();
        for (key, count) in all {
            // Two that are one are added up.
            match few.0.entry(key) {
                Entry::Vacant(place) => drop(place.insert(count)),
                Entry::Occupied(mut place) => place.get_mut().merge(&count),
            }
        }
        Ok(few)
    }
}

/// Says that one was left out, but not which: it was a stranger's word.
struct Unread;

impl InspectError for Unread {
    fn inspect_error(_: impl serde::de::Error) {
        tracing::error!("one of the names reads are counted by cannot be read, and is left out");
    }
}

impl<K: Ord, V, const MOST: usize> From<Few<K, V, MOST>> for Vec<(K, V)> {
    fn from(few: Few<K, V, MOST>) -> Self {
        few.0.into_iter().collect()
    }
}

impl<K: Ord, V, const MOST: usize> Few<K, V, MOST> {
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.0.iter()
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        self.0.get(key)
    }

    /// The one like this that is held, to hold it elsewhere without a copy.
    pub fn held<Q: Ord + ?Sized>(&self, key: &Q) -> Option<&K>
    where
        K: std::borrow::Borrow<Q>,
    {
        self.0.get_key_value(key).map(|(key, _)| key)
    }

    pub fn keep(&mut self, of: impl Fn(&K) -> bool) {
        self.0.retain(|key, _| of(key));
    }

    /// The same by other keys; those that become one are added up.
    pub fn by(self, other: impl Fn(K) -> K) -> Self
    where
        V: Weigh,
    {
        let mut few = Self::default();
        self.0.into_iter().for_each(|(key, count)| few.0.entry(other(key)).or_default().merge(&count));
        few
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }
}

impl<K: Ord + Clone, V: Weigh, const MOST: usize> Few<K, V, MOST> {
    /// Which part of the room is for the newest: a tenth. With 420 days of the log of a real site, more than that lost hosts that
    /// had come for long, and none at all would let nobody in after a flood.
    const NEW: usize = 10;

    /// The count of this one; `None` when it is new and there is no room, so that whoever makes up names pushes no real one
    /// out before all are weighed.
    pub fn at(&mut self, key: K) -> Option<&mut V> {
        (self.0.len() < MOST || self.0.contains_key(&key)).then(|| self.0.entry(key).or_default())
    }

    /// Adds what others counted later. Of more than there is room for those with least go: the count of all of them comes back.
    pub fn add(&mut self, later: &Self, now: DateTime) -> V {
        for (key, count) in &later.0 {
            self.0.entry(key.clone()).or_default().merge(count);
        }
        let mut gone = V::default();
        if self.0.len() > MOST {
            let mut all: Vec<_> = std::mem::take(&mut self.0).into_iter().collect();
            all.sort_by_key(|(_, count)| Reverse(count.weight(now)));
            // A part of the room is for the newest, so that one can gather weight however full it is.
            let mut rest = all.split_off(MOST - MOST / Self::NEW);
            // What was counted while the clock was ahead of its time is not new.
            rest.sort_by_key(|(key, count)| Reverse((count.last(Day::of(now)), later.0.contains_key(key))));
            rest.drain(MOST / Self::NEW..).for_each(|(_, count)| gone.merge(&count));
            self.0 = all.into_iter().chain(rest).collect();
        }
        gone
    }

    /// Lets go of what is over by now.
    pub fn trim(&mut self, now: DateTime) {
        self.0.values_mut().for_each(|count| count.trim(now));
    }

    /// The same, and of those that nothing was counted of in all the days that are told apart: their count comes back.
    pub fn age(&mut self, now: DateTime) -> V {
        self.trim(now);
        let mut gone = V::default();
        self.0.retain(|_, count| {
            let stays = count.last(Day(Date::MAX)).is_some();
            if !stays {
                gone.merge(count);
            }
            stays
        });
        gone
    }
}
