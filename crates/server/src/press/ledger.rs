use std::sync::Arc;

use tokio::sync::{OwnedSemaphorePermit, Semaphore};

/// The memory of everything that reads what writers send, lent by the mebibyte.
///
/// What needs much of it, a large folder or pictures that are shrunk, never has more than two thirds together: what a small
/// edit needs is always there soon.
#[derive(Debug)]
pub struct Ledger {
    all: Arc<Semaphore>,
    long: Arc<Semaphore>,
    /// The most that counts as little.
    light: u32,
    /// The most one may have.
    most: u32,
}

/// The right to so much memory, until dropped.
#[derive(Debug)]
pub struct Lease {
    all: OwnedSemaphorePermit,
    /// As much of what is there for those who need much; `None` for one that needs little.
    long: Option<OwnedSemaphorePermit>,
}

impl Ledger {
    /// What is lent at least.
    const UNIT: u64 = 1 << 20;

    /// The most of `all` that one may ever have.
    pub const fn long(all: u64) -> u64 {
        all - all / 3
    }

    pub fn new(all: u64) -> Self {
        let units = |bytes: u64| u32::try_from(bytes / Self::UNIT).unwrap_or(u32::MAX).max(1);
        let (most, all) = (units(Self::long(all)), units(all));
        let lot = |units: u32| Arc::new(Semaphore::new(units as usize));
        Self { all: lot(all), long: lot(most), light: all - most, most }
    }

    /// So many bytes in units, but no more than one may have, or it would wait forever.
    fn units(&self, bytes: u64) -> u32 {
        u32::try_from(bytes.div_ceil(Self::UNIT)).unwrap_or(u32::MAX).clamp(1, self.most)
    }

    /// So much memory when it is there now, and nobody waits for it.
    pub fn try_lend(&self, bytes: u64) -> Option<Lease> {
        let units = self.units(bytes);
        let long = if units > self.light { Some(Self::now(&self.long, units)?) } else { None };
        Some(Lease { all: Self::now(&self.all, units)?, long })
    }

    /// So much memory, once it is there. Whoever asked first has it first.
    pub async fn lend(&self, bytes: u64) -> Option<Lease> {
        let units = self.units(bytes);
        // Always in this order, so that no two wait for each other. Neither is ever closed, so both come some time.
        let long =
            if units > self.light { Some(Arc::clone(&self.long).acquire_many_owned(units).await.ok()?) } else { None };
        Some(Lease { all: Arc::clone(&self.all).acquire_many_owned(units).await.ok()?, long })
    }

    /// Makes a lease one of so much memory. Whether it did: one that is to grow does not wait, for it holds some already.
    pub fn resize(&self, lease: &mut Lease, bytes: u64) -> bool {
        let units = self.units(bytes);
        let held = lease.long.as_ref().map_or(0, Lease::units);
        let wanted = if units > self.light { units } else { 0 };
        let Some(long) = Self::more(&self.long, wanted, held) else { return false };
        let Some(all) = Self::more(&self.all, units, Lease::units(&lease.all)) else { return false };
        if let Some(all) = all {
            lease.all.merge(all);
        }
        match (&mut lease.long, long) {
            (Some(held), Some(more)) => held.merge(more),
            (held @ None, more) => *held = more,
            (Some(_), None) => {}
        }
        Lease::cut(&mut lease.all, units);
        if let Some(long) = &mut lease.long {
            Lease::cut(long, wanted);
        }
        lease.long.take_if(|_| wanted == 0);
        true
    }

    /// What is missing to have so many, if any is; `None` when that is not there.
    #[expect(clippy::option_option, reason = "nothing missing is not the same as nothing there")]
    fn more(from: &Arc<Semaphore>, wanted: u32, held: u32) -> Option<Option<OwnedSemaphorePermit>> {
        match wanted.saturating_sub(held) {
            0 => Some(None),
            missing => Self::now(from, missing).map(Some),
        }
    }

    fn now(from: &Arc<Semaphore>, units: u32) -> Option<OwnedSemaphorePermit> {
        Arc::clone(from).try_acquire_many_owned(units).ok()
    }
}

impl Lease {
    /// How much it is, in bytes.
    pub fn bytes(&self) -> u64 {
        self.all.num_permits() as u64 * Ledger::UNIT
    }

    fn units(permit: &OwnedSemaphorePermit) -> u32 {
        u32::try_from(permit.num_permits()).unwrap_or(u32::MAX)
    }

    /// Gives back what is above so many.
    fn cut(permit: &mut OwnedSemaphorePermit, units: u32) {
        drop(permit.split(permit.num_permits().saturating_sub(units as usize)));
    }
}

#[cfg(test)]
mod tests {
    use super::Ledger;

    const MIB: u64 = 1 << 20;

    #[test]
    fn those_who_need_much_leave_a_third_to_the_rest() {
        let ledger = Ledger::new(90 * MIB);
        let long = ledger.try_lend(60 * MIB).unwrap();
        assert!(ledger.try_lend(31 * MIB).is_none(), "more than a third is much");
        let light = ledger.try_lend(30 * MIB).unwrap();
        assert!(ledger.try_lend(1).is_none());
        drop((long, light));
        assert_eq!(ledger.try_lend(u64::MAX).unwrap().bytes(), 60 * MIB, "nobody may have all of it");
    }

    #[test]
    fn a_lease_grows_when_there_is_more_and_gives_back_what_it_is_cut_by() {
        let ledger = Ledger::new(90 * MIB);
        let mut lease = ledger.try_lend(20 * MIB).unwrap();
        assert!(ledger.resize(&mut lease, 50 * MIB));
        assert!(ledger.try_lend(31 * MIB).is_none(), "it counts as one that needs much now");
        assert!(ledger.resize(&mut lease, 10 * MIB));
        assert_eq!(lease.bytes(), 10 * MIB);
        let other = ledger.try_lend(60 * MIB).unwrap();
        assert!(!ledger.resize(&mut lease, 50 * MIB));
        assert_eq!(lease.bytes(), 10 * MIB, "one that cannot grow is as it was");
        drop((lease, other));
        assert!(ledger.try_lend(60 * MIB).is_some() && ledger.try_lend(90 * MIB).is_some());
    }

    #[tokio::test]
    async fn one_who_waits_gets_it_once_it_is_given_back() {
        let ledger = Ledger::new(9 * MIB);
        let held = ledger.try_lend(6 * MIB).unwrap();
        let (lent, ()) = tokio::join!(ledger.lend(6 * MIB), async { drop(held) });
        assert_eq!(lent.unwrap().bytes(), 6 * MIB);
    }

    #[test]
    fn what_is_lent_at_least_is_there_on_the_smallest_machine() {
        assert_eq!(Ledger::new(1).try_lend(1).unwrap().bytes(), MIB);
    }
}
