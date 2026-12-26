use std::collections::BTreeMap;
use std::time::Duration;

use model::Handle;

/// Which site has the next search: of those that had one, the one that had the least time. One that had none yet goes before
/// them, but each second turn at most: else whoever goes from one new site to the next would keep the others out.
#[derive(Debug, Default)]
pub(super) struct Turns {
    /// What each site that searched had since nobody waited, counted from where it started.
    had: BTreeMap<Handle, Duration>,
    /// What the last of them had when its turn came: no other had less.
    reached: Duration,
    /// Whether the last turn went to a new site, and one of the others waited.
    ahead: bool,
}

impl Turns {
    /// Has a site that comes back start where the others are, as if it had been there all the time.
    pub fn join(&mut self, site: &Handle) {
        if let Some(had) = self.had.get_mut(site) {
            *had = self.reached.max(*had);
        }
    }

    /// The next of those who wait, each with its number, in the order they came.
    pub fn next<'a>(&mut self, waiting: impl Iterator<Item = (u64, &'a Handle)> + Clone) -> Option<u64> {
        let had = |(number, site): (u64, &'a Handle)| Some((*self.had.get(site)?, number, site));
        let known = waiting.clone().filter_map(had).min();
        let new = { waiting }.find(|(_, site)| !self.had.contains_key(site));
        let (number, site) = match (known, new) {
            (Some((_, number, site)), new) if self.ahead || new.is_none() => {
                self.ahead = false;
                (number, site)
            }
            (known, new) => {
                self.ahead = known.is_some();
                new?
            }
        };
        self.reached = *self.had.entry(site.clone()).or_insert(self.reached);
        Some(number)
    }

    /// Adds what a search of a site took.
    pub fn took(&mut self, site: &Handle, took: Duration) {
        *self.had.entry(site.clone()).or_default() += took;
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::Turns;

    /// The sites that get so many turns, of those who wait, each of which takes so long. Whoever `stays` asks again at once.
    fn went(
        turns: &mut Turns,
        waiting: &mut Vec<(u64, &'static str)>,
        stays: &[&str],
        count: usize,
    ) -> Vec<&'static str> {
        let mut went = Vec::new();
        for _ in 0..count {
            let handles: Vec<_> = waiting.iter().map(|(number, site)| (*number, site.parse().unwrap())).collect();
            let number = turns.next(handles.iter().map(|(number, site)| (*number, site))).unwrap();
            let at = waiting.iter().position(|(other, _)| *other == number).unwrap();
            let (_, site) = waiting.remove(at);
            turns.took(&site.parse().unwrap(), Duration::from_millis(400));
            if stays.contains(&site) {
                come(turns, waiting, site);
            }
            went.push(site);
        }
        went
    }

    fn come(turns: &mut Turns, waiting: &mut Vec<(u64, &'static str)>, site: &'static str) {
        turns.join(&site.parse().unwrap());
        waiting.push((waiting.last().map_or(0, |(number, _)| *number) + 1, site));
    }

    #[test]
    fn a_quiet_site_has_its_turn_after_two_searches_at_most_while_others_never_stop() {
        let (mut turns, mut waiting) = (Turns::default(), Vec::new());
        let busy = ["ada", "bob", "cid"];
        for site in busy {
            come(&mut turns, &mut waiting, site);
        }
        went(&mut turns, &mut waiting, &busy, 7);
        for site in ["d0", "d1", "d2", "d3", "d4", "d5"] {
            come(&mut turns, &mut waiting, site);
            let next = went(&mut turns, &mut waiting, &busy, 2);
            assert!(next.iter().any(|site| site.starts_with('d')), "{next:?}");
        }
    }

    #[test]
    fn a_site_that_comes_back_is_not_behind_those_who_never_stop() {
        let (mut turns, mut waiting) = (Turns::default(), Vec::new());
        let busy = ["ada", "bob", "cid"];
        for site in busy {
            come(&mut turns, &mut waiting, site);
        }
        come(&mut turns, &mut waiting, "dora");
        went(&mut turns, &mut waiting, &busy, 40);
        for _ in 0..5 {
            come(&mut turns, &mut waiting, "dora");
            let next = went(&mut turns, &mut waiting, &busy, 4);
            assert_eq!(next.iter().filter(|site| **site == "dora").count(), 1, "{next:?}");
        }
    }

    #[test]
    fn who_goes_on_to_new_sites_has_every_second_turn_and_no_more() {
        let (mut turns, mut waiting) = (Turns::default(), Vec::new());
        come(&mut turns, &mut waiting, "wren");
        let new = ["n0", "n1", "n2", "n3", "n4", "n5", "n6", "n7"];
        went(&mut turns, &mut waiting, &["wren"], 1);
        for site in new {
            come(&mut turns, &mut waiting, site);
        }
        let went = went(&mut turns, &mut waiting, &["wren"], 8);
        assert_eq!(went, ["n0", "wren", "n1", "wren", "n2", "wren", "n3", "wren"]);
    }
}
