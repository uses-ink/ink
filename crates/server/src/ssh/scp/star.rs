use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use disk::Inbox;
use model::Place;

/// A name with stars in it, each of which stands for any text, as the shell reads it that an old scp counts on.
#[derive(Debug, Clone)]
pub struct Star<'a> {
    start: &'a str,
    /// What is between the stars, without the nothing between two that touch.
    between: Vec<&'a str>,
    end: &'a str,
    /// How long a name is at least that has all this text in it.
    least: usize,
}

impl<'a> Star<'a> {
    /// The stars of a name; `None` when it has none.
    pub fn of(name: &'a str) -> Option<Self> {
        let mut parts = name.split('*');
        let (Some(start), Some(end)) = (parts.next(), parts.next_back()) else { return None };
        let between: Vec<_> = parts.filter(|part| !part.is_empty()).collect();
        let least = start.len() + between.iter().map(|part| part.len()).sum::<usize>() + end.len();
        Some(Self { start, between, end, least })
    }

    /// Whether a name fits. One that is hidden does only when its dot was typed.
    pub fn fits(&self, name: &str) -> bool {
        // First, for a pattern may be far longer than any name.
        if name.len() < self.least || (name.starts_with('.') && !self.start.starts_with('.')) {
            return false;
        }
        let left = name.strip_prefix(self.start).and_then(|left| left.strip_suffix(self.end));
        let fits = |left| {
            let mut parts = self.between.iter();
            parts.try_fold(left, |left: &str, part| left.split_once(*part).map(|(_, left)| left)).is_some()
        };
        left.is_some_and(fits)
    }
}

/// Where the stars of one command are looked up: the names in each folder that has one, read once.
#[derive(Debug, Default)]
pub struct Stars(BTreeMap<Place, Vec<String>>);

impl Stars {
    /// What a client means by a place. A star is looked up in the one folder it is in: this scp leaves that to the shell
    /// at the other end, and there is none. What fits nothing stays, to be missed by its name.
    pub fn meant(&mut self, inbox: &Inbox, place: Place) -> Vec<Place> {
        let Place::At(path) = &place else { return vec![place] };
        let Some(star) = Star::of(path.name()) else { return vec![place] };
        // One that is called so is the one that is meant.
        if inbox.find(&place).is_ok() {
            return vec![place];
        }
        let folder = path.parent().map_or(Place::Root, Place::At);
        let names = match self.0.entry(folder.clone()) {
            Entry::Occupied(names) => names.into_mut(),
            Entry::Vacant(none) => {
                let Ok(there) = inbox.list(&folder) else { return vec![place] };
                none.insert(there.into_iter().map(|(name, _)| name).collect())
            }
        };
        let fit = names.iter().filter(|name| star.fits(name)).filter_map(|name| folder.inside(name).ok());
        let fit: Vec<Place> = fit.map(Place::At).collect();
        if fit.is_empty() { vec![place] } else { fit }
    }
}

#[cfg(test)]
mod tests {
    use super::Star;

    fn fits(pattern: &str, name: &str) -> bool {
        Star::of(pattern).unwrap().fits(name)
    }

    #[test]
    fn a_star_stands_for_any_text() {
        for (pattern, name) in [
            ("*", "a.md"),
            ("*.md", "a.md"),
            ("a*", "a"),
            ("a*a", "aa"),
            ("ab*bc", "abbc"),
            ("a**d", "a.md"),
            ("*b*b*", "abcb"),
            ("é*è", "éè"),
            (".*", ".git"),
            ("*a*b*c", "xaybzc"),
        ] {
            assert!(fits(pattern, name), "{pattern} {name}");
        }
        for (pattern, name) in
            [("*.md", "a.mdx"), ("a*a", "a"), ("*b*b*", "abc"), ("*", ".git"), ("*git", ".git"), ("a*b*b", "ab")]
        {
            assert!(!fits(pattern, name), "{pattern} {name}");
        }
        assert!(Star::of("a.md").is_none());
    }

    #[test]
    fn a_pattern_costs_by_the_name_and_not_by_its_own_length() {
        let stars = Star::of(&"*".repeat(100_000)).unwrap().between.len();
        assert_eq!(stars, 0, "stars that touch are one");
        // A hundred thousand names: far beyond the time of a test if each part were looked at.
        for long in ["*a".repeat(50_000), format!("*{}*", "ab".repeat(50_000))] {
            let star = Star::of(&long).unwrap();
            assert!((0..100_000).all(|_| !star.fits("aaaaaaaa")));
        }
        // The most parts that a name has room for, all of them there but the last.
        let (most, name) = (format!("{}*b*", "*a".repeat(254)), "a".repeat(255));
        assert!(!Star::of(&most).unwrap().fits(&name));
    }
}
