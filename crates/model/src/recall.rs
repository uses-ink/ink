use std::sync::{Mutex, PoisonError};

/// The last thing worked out, and what it was worked out from: the same again is not worked out twice.
#[derive(Debug)]
pub struct Recall<K, V>(Mutex<Option<(K, V)>>);

impl<K, V> Default for Recall<K, V> {
    fn default() -> Self {
        Self(Mutex::new(None))
    }
}

impl<K: PartialEq, V: Clone> Recall<K, V> {
    /// What comes of `from`: what came of it before, or what `work` makes of it now, in the place of what was there.
    pub fn of(&self, from: K, work: impl FnOnce(&K) -> V) -> V {
        let mut last = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((_, made)) = last.as_ref().filter(|(known, _)| *known == from) {
            return made.clone();
        }
        let made = work(&from);
        *last = Some((from, made.clone()));
        made
    }
}

#[cfg(test)]
mod tests {
    use super::Recall;

    #[test]
    fn the_same_is_worked_out_once_and_something_else_again() {
        let (recall, made) = (Recall::default(), std::cell::Cell::new(0));
        let double = |n: i32| {
            recall.of(n, |n| {
                made.set(made.get() + 1);
                n * 2
            })
        };
        assert_eq!((double(2), double(2), made.get()), (4, 4, 1));
        assert_eq!((double(3), made.get()), (6, 2));
        assert_eq!((double(2), made.get()), (4, 3), "only the last is kept");
    }
}
