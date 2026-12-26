use std::fmt;

/// What came of an upload, in notes of a kind each way in has for itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tally<N> {
    /// Whether the folder is not as it was.
    pub changed: bool,
    /// Whether something that was sent is not here.
    pub short: bool,
    /// What there is to say, no more than was asked for.
    pub notes: Vec<N>,
    /// How many more there are, those that would have said again what one says among them.
    pub more: usize,
    most: usize,
}

impl<N: PartialEq> Tally<N> {
    /// Nothing yet. Of what there will be to say, only the first `most` notes are kept: a client could go on for
    /// ever.
    #[must_use]
    pub fn new(most: usize) -> Self {
        Self { changed: false, short: false, notes: Vec::new(), more: 0, most }
    }

    /// Says something about what was sent.
    pub fn note(&mut self, note: impl Into<N>) {
        let note = note.into();
        // A full disk refuses each file in the same words.
        if self.notes.len() < self.most && !self.notes.contains(&note) {
            self.notes.push(note);
        } else {
            self.more += 1;
        }
    }

    /// It without the first `told` notes, which were said before.
    #[must_use]
    pub fn rest(mut self, told: usize) -> Self {
        self.notes.drain(..told.min(self.notes.len()));
        self
    }

    /// Says why something that was sent is not here.
    pub fn refuse(&mut self, why: impl Into<N>) {
        self.short = true;
        self.note(why);
    }
}

/// A line for each note, and one for those that were not kept.
impl<N: fmt::Display> fmt::Display for Tally<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.notes.iter().try_for_each(|note| writeln!(f, "{note}"))?;
        if self.more > 0 { writeln!(f, "and {} more like that", self.more) } else { Ok(()) }
    }
}

#[cfg(test)]
mod tests {
    use super::Tally;

    #[test]
    fn notes_past_the_most_kept_are_counted() {
        let mut tally = Tally::<u32>::new(2);
        (1..=4_u32).for_each(|note| tally.refuse(note));
        assert_eq!(tally.to_string(), "1\n2\nand 2 more like that\n");
        assert!(tally.short && !tally.changed);
    }

    #[test]
    fn what_was_told_before_is_not_told_at_the_end() {
        let mut tally = Tally::<u32>::new(2);
        (1..=4_u32).for_each(|note| tally.refuse(note));
        assert_eq!(tally.clone().rest(1).to_string(), "2\nand 2 more like that\n");
        assert_eq!(tally.rest(9).to_string(), "and 2 more like that\n");
    }

    #[test]
    fn what_is_said_already_is_counted_and_not_said_again() {
        let mut tally = Tally::<i32>::new(9);
        for note in [7, 7, 7, 8] {
            tally.refuse(note);
        }
        assert_eq!(tally.to_string(), "7\n8\nand 2 more like that\n");
    }
}
