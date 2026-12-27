use std::sync::{Mutex, MutexGuard, PoisonError};

use disk::Held;

use super::bench::Rank;

/// How much memory the next build of a writer's folder needs, and when it is its turn, going by the last one. It need not be
/// right: one that needs more is run again with all it may have.
#[derive(Debug, Default)]
pub struct Need(Mutex<Seen>);

#[derive(Debug, Default)]
struct Seen {
    took: Option<Took>,
    short: Option<Short>,
    /// Whether the last build used up all its time.
    late: bool,
}

/// What a build took.
#[derive(Debug, Clone, Copy)]
struct Took {
    /// The most memory it had at once.
    peak: u64,
    /// What the folder held.
    held: Held,
}

/// The largest lease a build of the folder died with.
#[derive(Debug, Clone, Copy)]
struct Short {
    lease: u64,
    held: Held,
    /// Whether it was one that stays for the next build, which takes more.
    lasting: bool,
}

impl Short {
    /// Whether a folder that holds so much is still the one that was too large for it: not one that lost most of itself.
    fn covers(&self, held: Held) -> bool {
        held.bytes >= self.held.bytes / 2 && held.files >= self.held.files / 2
    }
}

impl Need {
    /// What a small folder needs.
    const LEAST: u64 = 48 << 20;
    /// How much each byte of a folder needs: long posts take the most, eight times what they are.
    const EACH: u64 = 8;
    /// What each file and folder needs beside its bytes: short posts take the most, for each is a page.
    const FILE: u64 = 24 << 10;

    fn seen(&self) -> MutexGuard<'_, Seen> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// What a folder that holds so much needs.
    pub fn of(&self, held: Held) -> u64 {
        let seen = self.seen();
        let (known, new) = seen.took.map_or((Self::LEAST, held), |took| {
            let new = Held {
                files: held.files.saturating_sub(took.held.files),
                bytes: held.bytes.saturating_sub(took.held.bytes),
            };
            (took.peak + took.peak / 4, new)
        });
        let files = u64::try_from(new.files).unwrap_or(u64::MAX);
        let new = new.bytes.saturating_mul(Self::EACH).saturating_add(files.saturating_mul(Self::FILE));
        // Never one that was too little for this folder again, nor hardly more.
        let failed = seen.short.filter(|short| short.covers(held));
        let floor = failed.map_or(Self::LEAST, |short| short.lease.saturating_add(short.lease / 2).max(Self::LEAST));
        known.saturating_add(new).max(floor)
    }

    /// Whether a builder that stays can do with `most`: not when one that had all of it died.
    pub fn lasts(&self, held: Held, most: u64) -> bool {
        !self.seen().short.is_some_and(|short| short.lasting && short.lease >= most && short.covers(held))
    }

    /// Whose turn the next build waits for: one that takes all the time there is, again and again, holds up no more than those
    /// that nobody waits for.
    pub fn rank(&self) -> Rank {
        if self.seen().late { Rank::Behind } else { Rank::First }
    }

    /// Keeps whether a build used up all its time.
    pub fn late(&self, late: bool) {
        self.seen().late = late;
    }

    /// Keeps what a build of a folder that held so much took.
    pub fn learn(&self, peak: u64, held: Held) {
        self.seen().took = Some(Took { peak, held });
    }

    /// Keeps that a build of a folder that held so much died with a lease of so many bytes.
    pub fn short(&self, lease: u64, held: Held, lasting: bool) {
        let mut seen = self.seen();
        let larger = seen.short.is_none_or(|short| !short.covers(held) || lease >= short.lease);
        if larger {
            seen.short = Some(Short { lease, held, lasting });
        }
    }
}

#[cfg(test)]
mod tests {
    use disk::Held;

    use super::Need;

    const MIB: u64 = 1 << 20;

    fn held(files: usize, bytes: u64) -> Held {
        Held { files, bytes }
    }

    #[test]
    fn a_build_needs_what_the_last_one_took_and_more_for_what_is_new() {
        let need = Need::default();
        assert_eq!((need.of(held(0, 0)), need.of(held(0, MIB))), (48 * MIB, 56 * MIB));
        need.learn(400 * MIB, held(0, 100 * MIB));
        assert_eq!(need.of(held(0, 100 * MIB)), 500 * MIB);
        assert_eq!(need.of(held(0, 101 * MIB)), 508 * MIB);
        assert_eq!(need.of(held(0, 0)), 500 * MIB, "a build that forgets nothing yet");
        need.learn(MIB, held(1, MIB));
        assert_eq!(need.of(held(1, MIB)), 48 * MIB);
    }

    #[test]
    fn many_short_files_need_more_than_their_bytes_say() {
        let need = Need::default();
        // A builder of 5000 posts of 1.7 KB each was seen to take 168 MiB.
        assert!(need.of(held(5000, 8_600_000)) > 200 * MIB);
        assert!(need.of(held(5000, 2 * MIB)) > 160 * MIB);
    }

    #[test]
    fn a_folder_never_gets_a_lease_again_that_was_too_little_for_it() {
        let need = Need::default();
        need.short(143 * MIB, held(10, 40 * MIB), true);
        need.learn(114 * MIB, held(10, 40 * MIB));
        assert!(need.of(held(10, 40 * MIB)) >= 214 * MIB);
        need.short(60 * MIB, held(10, 40 * MIB), true);
        assert!(need.of(held(10, 40 * MIB)) >= 214 * MIB, "the largest is kept");
        assert_eq!(need.of(held(2, MIB)), 142 * MIB + MIB / 2, "another folder by now goes by what it took");
        assert!(need.lasts(held(10, 40 * MIB), 1 << 30) && !need.lasts(held(10, 40 * MIB), 143 * MIB));
    }
}
