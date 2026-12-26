mod part;
mod seldom;

use std::collections::BTreeMap;
use std::net::{IpAddr, Ipv6Addr};
use std::num::NonZeroU32;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use governor::{DefaultKeyedRateLimiter, Quota, RateLimiter};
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
    /// Every seat, by its place and then its age, and what ends the connection on it; none for one that nobody may take.
    open: BTreeMap<(Place, u64), Option<CancellationToken>>,
    short: Seldom,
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
    /// All are taken, and where they come from is as crowded as anywhere else.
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
    /// [where it is most crowded](Place::yields), and its `end` is called.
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
        if here.open.len() >= self.most && !here.room(from) {
            return Err(Taken::All);
        }
        here.came += 1;
        let id = here.came;
        here.open.insert((from, id), Some(end.clone()));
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
        let loose = self.open.iter().filter(|(_, end)| end.is_some());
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
        let Some(oldest) = theirs.find(|(_, end)| end.is_some()).map(|(seat, _)| *seat) else { return false };
        if let Some(end) = self.open.remove(&oldest).flatten() {
            end.cancel();
        }
        true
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
        if let Some(end) = self.crowd.here().open.get_mut(&(self.from, self.id)) {
            *end = None;
        }
    }
}

impl Drop for Seat {
    fn drop(&mut self) {
        self.crowd.here().open.remove(&(self.from, self.id));
    }
}

#[cfg(test)]
mod tests {
    use std::net::IpAddr;
    use std::num::NonZeroU32;

    use tokio_util::sync::CancellationToken;

    use super::{Crowd, Place, Seat, Taken};

    fn at(from: &str) -> Place {
        from.parse::<IpAddr>().unwrap().into()
    }

    #[test]
    fn no_place_takes_every_seat() {
        let crowd = Crowd::new(3, 2, NonZeroU32::new(9).unwrap());
        let seat = |from: &str| crowd.seat(at(from), CancellationToken::new());
        let home = [seat("2001:db8::1"), seat("2001:db8::2")];
        assert!(home.iter().all(Result::is_ok));
        assert_eq!(seat("2001:db8::3").unwrap_err(), Taken::Theirs, "the same /64");
        let other = seat("::ffff:192.0.2.1");
        assert!(other.is_ok());
        drop(home);
        let more = seat("192.0.2.1");
        assert!(more.is_ok() && seat("192.0.2.1").is_err(), "one address, written in two ways");
        drop((other, more));
        assert!(crowd.here().open.is_empty());
    }

    #[test]
    fn whoever_comes_too_often_is_turned_away_alone() {
        let crowd = Crowd::new(9, 9, NonZeroU32::new(2).unwrap());
        let seat = |from: &str| crowd.seat(at(from), CancellationToken::new()).is_ok();
        assert_eq!([(); 3].map(|()| seat("192.0.2.1")), [true, true, false]);
        assert!(seat("192.0.2.2"));
    }

    #[test]
    fn a_line_with_many_networks_makes_room_and_who_is_known_stays() {
        let crowd = Crowd::new(4, 2, NonZeroU32::new(9).unwrap());
        let ends = [(); 5].map(|()| CancellationToken::new());
        let mut froms = ["2001:db8:0:1::1", "2001:db8:0:1::1", "2001:db8:0:2::1", "2001:db8:0:3::1"].iter().zip(&ends);
        let line: Vec<Seat> = froms.by_ref().map(|(from, end)| crowd.seat(at(from), end.clone()).unwrap()).collect();
        let few = Crowd::new(1, 2, NonZeroU32::new(9).unwrap());
        let _one = few.seat(at("192.0.2.1"), CancellationToken::new()).unwrap();
        let more = few.seat(at("192.0.2.1"), CancellationToken::new());
        assert_eq!(more.unwrap_err(), Taken::All, "one more from where all are");
        line.first().unwrap().stay();
        let gone = || ends.each_ref().map(CancellationToken::is_cancelled);
        let one = crowd.seat(at("192.0.2.1"), ends.last().unwrap().clone()).unwrap();
        assert_eq!(gone(), [false, false, true, false, false], "one where it is most crowded");
        one.stay();
        let two = crowd.seat(at("198.51.100.1"), CancellationToken::new()).unwrap();
        assert_eq!(gone(), [false, true, true, false, false], "one of the line again, but not who is known");
        line.iter().for_each(Seat::stay);
        two.stay();
        assert!(crowd.seat(at("203.0.113.1"), CancellationToken::new()).is_err(), "all are known");
    }
}
