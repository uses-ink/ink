/// What names mean, in a table made when ink is compiled: a name is hashed from its length and its two ends, and is
/// compared with one or two others.
pub struct Names<V: 'static, const SLOTS: usize> {
    entries: &'static [(&'static str, V)],
    /// The place of an entry, one more than it is, and none where nothing is; after the hash or right behind.
    slots: [u16; SLOTS],
}

/// How many slots a table of so many names has: a power of two, at least half of them empty.
pub const fn slots(names: usize) -> usize {
    (names * 2).next_power_of_two()
}

const fn mix(first: u64, last: u64, length: usize) -> usize {
    let mixed = (first ^ length as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ last.wrapping_mul(0xc2b2_ae3d_27d4_eb4f);
    let [.., low, high] = (mixed ^ (mixed >> 32)).wrapping_mul(0x9e37_79b9_7f4a_7c15).to_le_bytes();
    u16::from_le_bytes([low, high]) as usize
}

const fn hash(name: &[u8]) -> usize {
    if let (Some(first), Some(last)) = (name.first_chunk(), name.last_chunk()) {
        return mix(u64::from_le_bytes(*first), u64::from_le_bytes(*last), name.len());
    }
    if let (Some(first), Some(last)) = (name.first_chunk(), name.last_chunk()) {
        return mix(u32::from_le_bytes(*first) as u64, u32::from_le_bytes(*last) as u64, name.len());
    }
    let (first, last) = match name {
        [one] => (*one, 0),
        [one, two] => (*one, *two),
        [one, two, three] => (*one ^ two.rotate_left(4), *three),
        _ => (0, 0),
    };
    mix(first as u64, last as u64, name.len())
}

impl<V: Copy, const SLOTS: usize> Names<V, SLOTS> {
    /// # Panics
    /// When there are too many names for the slots, which is while ink is compiled.
    pub const fn new(entries: &'static [(&'static str, V)]) -> Self {
        assert!(entries.len() * 2 <= SLOTS && SLOTS.is_power_of_two() && SLOTS <= 1 << 15, "a table of names is full");
        let mut slots = [0; SLOTS];
        let (mut left, mut count) = (entries, 0);
        while let [(name, _), rest @ ..] = left {
            count += 1;
            left = rest;
            let mut at = hash(name.as_bytes()) % SLOTS;
            while let Some((_, [slot, ..])) = slots.split_at_mut_checked(at) {
                if *slot == 0 {
                    *slot = count;
                    break;
                }
                at = (at + 1) % SLOTS;
            }
        }
        Self { entries, slots }
    }

    pub fn get(&self, name: &str) -> Option<V> {
        let mut at = hash(name.as_bytes()) % SLOTS;
        loop {
            let entry = usize::from(*self.slots.get(at)?).checked_sub(1)?;
            let (known, value) = self.entries.get(entry)?;
            if *known == name {
                return Some(*value);
            }
            at = (at + 1) % SLOTS;
        }
    }

    #[cfg(test)]
    pub fn all(&self) -> impl Iterator<Item = &'static str> + use<V, SLOTS> {
        self.entries.iter().map(|(name, _)| *name)
    }
}

/// A table of names, written as `"name" => value`.
macro_rules! names {
    ($(#[$doc:meta])* $sight:vis static $table:ident: $value:ty = { $($name:literal => $means:expr),* $(,)? }) => {
        $(#[$doc])*
        $sight static $table: $crate::names::Names<$value, { $crate::names::slots([$($name),*].len()) }> =
            $crate::names::Names::new(&[$(($name, $means)),*]);
    };
}
pub(crate) use names;

#[cfg(test)]
mod tests {

    #[test]
    fn a_name_is_found_beside_others_of_its_hash_and_an_unknown_one_is_not() {
        names! { static LONG: u8 = { "abcdefgh-1-abcdefgh" => 1, "abcdefgh-2-abcdefgh" => 2, "" => 3, "a" => 4, "ab" => 5, "abc" => 6 } }
        let found = LONG.all().map(|name| LONG.get(name)).collect::<Vec<_>>();
        assert_eq!(found, [1, 2, 3, 4, 5, 6].map(Some));
        assert_eq!(["abcdefgh-3-abcdefgh", "b", "ba", "acb", "abcd"].map(|name| LONG.get(name)), [None; 5]);
    }
}
