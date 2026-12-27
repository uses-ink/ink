mod part;
mod seldom;

use std::collections::BTreeMap;
use std::net::{IpAddr, Ipv6Addr};
use std::num::NonZeroU32;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use governor::{DefaultKeyedRateLimiter, Quota, RateLimiter};
use model::Handle;
use tokio_util::sync::CancellationToken;

pub use seldom::Seldom;

/// Who is connected, counted by where they come from, so that no one place takes every seat.
#[derive(Debug)]
pub struct Crowd {
    /// The most connections at once.
    most: usize,
    /// The most from one place.
    each: usize,
    here: Mutex<Here>,
    /// How often someone may come from one place.
    pace: DefaultKeyedRateLimiter<Place>,
}

#[derive(Debug, Default)]
struct Here {
    /// How many came so far.
    came: u64,
    /// Every seat, by its place and then its age.
    open: BTreeMap<(Place, u64), Held>,
    short: Seldom,
}

/// Whose a seat is, and what ends the connection on it.
#[derive(Debug)]
enum Held {
    /// Of one who is not known.
    Loose(CancellationToken),
    /// Of a writer.
    Writer(Handle, CancellationToken),
    /// Of one who keeps it.
    Kept,
}

/// Where someone comes from: one household has one IPv4 address, or a whole /64 of IPv6 to pick from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Place(IpAddr);

impl From<IpAddr> for Place {
    fn from(address: IpAddr) -> Self {
        Self(match address.to_canonical() {
            IpAddr::V6(six) => Ipv6Addr::from_bits(six.to_bits() & !u128::from(u64::MAX)).into(),
            four @ IpAddr::V4(_) => four,
        })
    }
}

/// Why there is no seat for someone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Taken {
    /// Where they come from has all it may have, or comes too often.
    Theirs,
    /// All are taken, where they come from is as crowded as anywhere else, and no writer has many.
    All,
}

/// A connection's place among those there; given back when dropped.
#[derive(Debug)]
pub struct Seat {
    crowd: Arc<Crowd>,
    from: Place,
    id: u64,
    end: CancellationToken,
}

impl Crowd {
    /// Room for `most`, of them `each` from one place, where no more than `arrivals` come from in a minute.
    pub fn new(most: usize, each: usize, arrivals: NonZeroU32) -> Arc<Self> {
        let pace = RateLimiter::keyed(Quota::per_minute(arrivals));
        Arc::new(Self { most, each, here: Mutex::default(), pace })
    }

    /// A seat for someone from there; when all are taken, one that nobody [stays](Seat::stay) on is taken from
    /// [where it is most crowded](Place::yields), or from the writer with most, and its `end` is called.
    ///
    /// # Errors
    /// When there is none for them.
    pub fn seat(self: &Arc<Self>, from: Place, end: CancellationToken) -> Result<Seat, Taken> {
        let often = self.pace.check_key(&from).is_err();
        self.pace.retain_recent();
        let mut here = self.here();
        let theirs = here.open.range((from, 0)..=(from, u64::MAX)).count();
        if often || theirs >= self.each {
            return Err(Taken::Theirs);
        }
        if here.open.len() >= self.most && !(here.room(from) || here.spare()) {
            return Err(Taken::All);
        }
        here.came += 1;
        let id = here.came;
        here.open.insert((from, id), Held::Loose(end.clone()));
        Ok(Seat { crowd: Arc::clone(self), from, id, end })
    }

    fn here(&self) -> MutexGuard<'_, Here> {
        self.here.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Here {
    /// Makes room for someone from there, if there is a fair way.
    fn room(&mut self, from: Place) -> bool {
        let mut held = BTreeMap::<_, usize>::new();
        let loose = self.open.iter().filter(|(_, held)| matches!(held, Held::Loose(_)));
        loose.for_each(|((place, _), _)| *held.entry(*place).or_default() += 1);
        if self.short.due() {
            tracing::warn!(
                taken = self.open.len(),
                places = held.len(),
                "all seats for connections are taken: who comes gets one from where it is most crowded"
            );
        }
        let Some(place) = from.yields(&held) else { return false };
        let mut theirs = self.open.range((place, 0)..=(place, u64::MAX));
        let oldest = theirs.find(|(_, held)| matches!(held, Held::Loose(_))).map(|(seat, _)| *seat);
        self.take(oldest)
    }

    /// Makes room by the newest connection of the writer who has most. All who are not known count as one writer here: so a
    /// writer who takes every seat gives some back, and strangers, however many come, leave writers as many as they have.
    fn spare(&mut self) -> bool {
        let (mut loose, mut held) = (0, BTreeMap::<_, (usize, _)>::new());
        for (seat, whose) in &self.open {
            match whose {
                Held::Loose(_) => loose += 1,
                Held::Writer(handle, _) => {
                    let (count, newest) = held.entry(handle).or_insert((0, *seat));
                    *count += 1;
                    if seat.1 > newest.1 {
                        *newest = *seat;
                    }
                }
                Held::Kept => {}
            }
        }
        let most = held.into_values().max_by_key(|(count, _)| *count);
        // The one who comes counts as a stranger too. So nobody gives up their only one.
        let seat = most.filter(|(count, _)| *count > loose + 1).map(|(_, newest)| newest);
        self.take(seat)
    }

    /// Ends the connection on a seat, if there is one to take.
    fn take(&mut self, seat: Option<(Place, u64)>) -> bool {
        match seat.and_then(|seat| self.open.remove(&seat)) {
            Some(Held::Loose(end) | Held::Writer(_, end)) => {
                end.cancel();
                true
            }
            Some(Held::Kept) | None => false,
        }
    }
}

impl Seat {
    /// Where whoever has it comes from.
    pub const fn from(&self) -> Place {
        self.from
    }

    /// Is called when it goes to somebody else.
    pub const fn end(&self) -> &CancellationToken {
        &self.end
    }

    /// Nobody else gets this one while it is held.
    pub fn stay(&self) {
        self.now(Held::Kept);
    }

    /// It is a writer's, who gives it up only when they have most of all.
    pub fn seats(&self, handle: &Handle) {
        self.now(Held::Writer(handle.clone(), self.end.clone()));
    }

    /// Gives it back before the connection ends.
    pub fn leave(&self) {
        self.crowd.here().open.remove(&(self.from, self.id));
    }

    fn now(&self, whose: Held) {
        // One that was taken stays so.
        if let Some(held) = self.crowd.here().open.get_mut(&(self.from, self.id)) {
            *held = whose;
        }
    }
}

impl Drop for Seat {
    fn drop(&mut self) {
        self.leave();
    }
}

#[cfg(test)]
mod tests;
