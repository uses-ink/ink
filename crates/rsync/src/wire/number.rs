/// Numbers of a length of their own: the first byte says by its leading ones how many more bytes there are than the
/// least, and holds the topmost bits.
pub struct Number;

impl Number {
    /// How many bytes come beyond the least, which the first byte says.
    pub fn more(first: u8) -> usize {
        first.leading_ones().min(6) as usize
    }

    /// The number of a first byte and `rest`, lowest byte first; `None` when it has more than 64 bits.
    pub fn join(first: u8, rest: &[u8]) -> Option<u64> {
        let mut bytes = [0; 9];
        let (low, top) = bytes.split_at_mut_checked(rest.len())?;
        low.copy_from_slice(rest);
        *top.first_mut()? = first & Self::room(Self::more(first));
        let [number @ .., over] = bytes;
        (over == 0).then_some(u64::from_le_bytes(number))
    }

    /// The bytes of a number, `least` of them or more.
    pub fn split(number: u64, least: usize) -> Vec<u8> {
        let mut rest = number.to_le_bytes().to_vec();
        while rest.len() > least && rest.last() == Some(&0) {
            rest.pop();
        }
        let more = rest.len() - least;
        let top = rest.pop().unwrap_or_default();
        // The top byte goes in the first, beside the ones that say how many follow, when there is room for it.
        if top <= Self::room(more) >> 1 {
            return [vec![!Self::room(more) | top], rest].concat();
        }
        [vec![!Self::room(more + 1)], rest, vec![top]].concat()
    }

    /// What is left of a first byte that says so many more come.
    fn room(more: usize) -> u8 {
        u32::try_from(more).ok().and_then(|more| 0xff_u8.checked_shr(more)).unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::Number;

    #[test]
    fn known_numbers_are_as_rsync_writes_them() {
        let known: [(u64, usize, &[u8]); 7] = [
            (0, 1, &[0]),
            (127, 1, &[127]),
            (128, 1, &[0x80, 128]),
            (0x1ff, 1, &[0x81, 0xff]),
            (0xffff_ffff, 1, &[0xf0, 0xff, 0xff, 0xff, 0xff]),
            (5, 3, &[0, 5, 0]),
            (0x0100_0000, 3, &[0x81, 0, 0, 0]),
        ];
        for (number, least, bytes) in known {
            assert_eq!(Number::split(number, least), bytes, "{number:#x} in {least}");
        }
    }

    proptest! {
        #[test]
        fn a_number_comes_back((number, least) in (1_usize..5).prop_flat_map(|least| {
            // Under three bytes at least, rsync sends nothing wider than four.
            (0_u64..1 << if least > 2 { 56 } else { 32 }, Just(least))
        })) {
            let bytes = Number::split(number, least);
            let (first, rest) = bytes.split_first().unwrap();
            prop_assert_eq!(rest.len(), least - 1 + Number::more(*first));
            prop_assert_eq!(Number::join(*first, rest), Some(number));
        }
    }
}
