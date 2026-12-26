use std::collections::BTreeMap;
use std::net::IpAddr;

use super::Place;

impl Place {
    /// How many bits of an address tell one place from another.
    const BITS: u64 = 64;

    /// Whose seat goes to someone from here, when `held` says how many each has and there is no more: one from where it is
    /// most crowded, or none when that is here.
    ///
    /// How crowded it is at a place is how many are in each network it is in, and a network counts by the length of its
    /// prefix. So many from one address weigh most, then many from one line or hoster, however many addresses those have,
    /// and people from all over the world weigh next to nothing, however many they are. Nobody has to say how large a line
    /// is. The one who comes counts as if they were in, or two places would take one seat from each other for ever.
    pub fn yields(self, held: &BTreeMap<Self, usize>) -> Option<Self> {
        let mut places: Vec<_> = held.iter().map(|(place, count)| (*place, *count)).collect();
        if let Some((_, count)) = places.iter_mut().find(|(place, _)| *place == self) {
            *count += 1;
        } else {
            places.insert(places.partition_point(|(place, _)| *place < self), (self, 1));
        }
        let (mut own, mut most) = (0, (0, self));
        Self::crowds(&places, 0, 0, &mut |place, crowd| {
            if place == self {
                own = crowd;
            } else if crowd > most.0 {
                most = (crowd, place);
            }
        });
        (most.0 > own).then_some(most.1)
    }

    /// Tells how crowded it is at each of these, which are sorted and all in one network with a prefix of `within` bits.
    /// `sum` is what that one and those around it come to.
    fn crowds(places: &[(Self, usize)], within: u64, sum: u64, tell: &mut impl FnMut(Self, u64)) {
        let ([(first, _), ..], [.., (last, _)]) = (places, places) else { return };
        let count: usize = places.iter().map(|(_, count)| count).sum();
        let alike = first.alike(*last);
        // All of them are in every network from there to where they part, and lengths up to one add up to its square.
        let sum = sum + count as u64 * (alike * alike - within * within);
        if first == last {
            tell(*first, sum);
            return;
        }
        let (near, far) = places.split_at(places.partition_point(|(place, _)| first.alike(*place) > alike));
        Self::crowds(near, alike, sum, tell);
        Self::crowds(far, alike, sum, tell);
    }

    /// How many bits this and another begin with alike. IPv4 has half as many, for as many places, so each counts twice.
    fn alike(self, other: Self) -> u64 {
        match (self.0, other.0) {
            (IpAddr::V4(one), IpAddr::V4(two)) => 2 * u64::from((one.to_bits() ^ two.to_bits()).leading_zeros()),
            (IpAddr::V6(one), IpAddr::V6(two)) => {
                u64::from((one.to_bits() ^ two.to_bits()).leading_zeros()).min(Self::BITS)
            }
            _ => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::net::{IpAddr, Ipv4Addr};

    use super::Place;

    fn at(address: &str) -> Place {
        address.parse::<IpAddr>().unwrap().into()
    }

    fn yields(comes: &str, held: &[(&str, usize)]) -> Option<Place> {
        at(comes).yields(&held.iter().map(|(place, count)| (at(place), *count)).collect())
    }

    /// So many readers, one here and one there in all of IPv4, the same each time.
    fn world(count: u32) -> impl Iterator<Item = Place> {
        (0..count).map(|reader| IpAddr::V4(Ipv4Addr::from_bits(reader.wrapping_mul(0x9e37_79b9))).into())
    }

    #[test]
    fn who_has_most_gives_way_to_who_has_none() {
        let held = [("192.0.2.1", 7), ("198.51.100.1", 1), ("2001:db8::1", 1)];
        assert_eq!(yields("203.0.113.1", &held), Some(at("192.0.2.1")));
        assert_eq!(yields("192.0.2.1", &held), None, "and not to one more of its own");
    }

    #[test]
    fn many_networks_of_one_line_are_one_line() {
        let line: Vec<_> = (0..200).map(|net| (at(&format!("2001:db8:0:{net:x}::1")), 1)).collect();
        // Three readers from elsewhere, each alone as those are.
        let readers = ["2001:db8:7700::1", "2a00:1450::1", "192.0.2.1"].map(at);
        let mut held: BTreeMap<_, _> = line.iter().copied().chain(readers.map(|reader| (reader, 1))).collect();
        for comes in ["2a02:2f0::1", "198.51.100.9", "2001:db8:9900::1"] {
            for _ in 0..150 {
                let gone = at(comes).yields(&held).unwrap();
                assert!(!readers.contains(&gone), "{gone:?}");
                held.remove(&gone);
            }
            held.extend(line.iter().copied());
        }
        let own = at("2001:db8:0:ff::1").yields(&held);
        assert!(own.is_none_or(|own| !readers.contains(&own)), "one more network of the line takes from no reader");
    }

    #[test]
    fn one_address_gives_way_before_a_world_of_readers_who_have_far_more() {
        let crowd = at("2001:db8::1");
        let mut held: BTreeMap<_, _> = world(900).map(|reader| (reader, 1)).chain([(crowd, 100)]).collect();
        for comes in world(970).skip(900) {
            assert_eq!(comes.yields(&held), Some(crowd));
            *held.get_mut(&crowd).unwrap() -= 1;
            held.insert(comes, 1);
        }
    }

    #[test]
    fn two_who_have_as_much_take_nothing_from_each_other() {
        assert_eq!(yields("192.0.2.1", &[("192.0.2.1", 4), ("2001:db8::1", 5)]), None);
        assert_eq!(yields("192.0.2.1", &[("192.0.2.1", 3), ("2001:db8::1", 5)]), Some(at("2001:db8::1")));
        assert_eq!(yields("192.0.2.1", &[]), None);
    }
}
