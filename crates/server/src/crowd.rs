use std::collections::BTreeMap;
use std::net::{IpAddr, Ipv6Addr};
use std::num::NonZeroU32;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use governor::{DefaultKeyedRateLimiter, Quota, RateLimiter};

/// Who is connected, counted by where they come from, so that no one place takes every seat.
#[derive(Debug)]
pub struct Crowd {
    /// The most connections at once.
    most: usize,
    /// The most from one place.
    each: usize,
    here: Mutex<BTreeMap<Place, usize>>,
    /// How often someone may come from one place.
    pace: DefaultKeyedRateLimiter<Place>,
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

/// A connection's place among those there; given back when dropped.
#[derive(Debug)]
pub struct Seat {
    crowd: Arc<Crowd>,
    from: Place,
}

impl Crowd {
    /// Room for `most`, of them `each` from one place, where no more than `arrivals` come from in a minute.
    pub fn new(most: usize, each: usize, arrivals: NonZeroU32) -> Arc<Self> {
        let pace = RateLimiter::keyed(Quota::per_minute(arrivals));
        Arc::new(Self { most, each, here: Mutex::default(), pace })
    }

    /// A seat for someone from there; `None` when all are taken, or all theirs, or they come too
    /// often.
    pub fn seat(self: &Arc<Self>, from: Place) -> Option<Seat> {
        let often = self.pace.check_key(&from).is_err();
        self.pace.retain_recent();
        let mut here = self.here();
        let theirs = here.get(&from).copied().unwrap_or(0);
        if often || theirs >= self.each || here.values().sum::<usize>() >= self.most {
            return None;
        }
        here.insert(from, theirs + 1);
        Some(Seat { crowd: Arc::clone(self), from })
    }

    /// Whether every seat is taken.
    pub fn full(&self) -> bool {
        self.here().values().sum::<usize>() >= self.most
    }

    fn here(&self) -> MutexGuard<'_, BTreeMap<Place, usize>> {
        self.here.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Drop for Seat {
    fn drop(&mut self) {
        let mut here = self.crowd.here();
        match here.get_mut(&self.from) {
            Some(theirs) if *theirs > 1 => *theirs -= 1,
            _ => drop(here.remove(&self.from)),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::net::IpAddr;
    use std::num::NonZeroU32;

    use super::Crowd;

    #[test]
    fn no_place_takes_every_seat() {
        let crowd = Crowd::new(3, 2, NonZeroU32::new(9).unwrap());
        let seat = |from: &str| crowd.seat(from.parse::<IpAddr>().unwrap().into());
        let home = [seat("2001:db8::1"), seat("2001:db8::2")];
        assert!(home.iter().all(Option::is_some));
        assert!(seat("2001:db8::3").is_none() && !crowd.full(), "the same /64");
        let other = seat("::ffff:192.0.2.1");
        assert!(other.is_some() && seat("192.0.2.9").is_none(), "the house is full");
        drop(home);
        let more = seat("192.0.2.1");
        assert!(more.is_some() && seat("192.0.2.1").is_none(), "one address, written in two ways");
        drop((other, more));
        assert!(crowd.here().is_empty());
    }

    #[test]
    fn whoever_comes_too_often_is_turned_away_alone() {
        let crowd = Crowd::new(9, 9, NonZeroU32::new(2).unwrap());
        let seat = |from: &str| crowd.seat(from.parse::<IpAddr>().unwrap().into()).is_some();
        assert_eq!([(); 3].map(|()| seat("192.0.2.1")), [true, true, false]);
        assert!(seat("192.0.2.2"));
    }
}
