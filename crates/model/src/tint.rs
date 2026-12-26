use strum::VariantArray;

/// The colour of the box a picture is waited for in: the nearest of a few, since the page mixes it into its own
/// ground and nobody sees it for long.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, strum::Display, strum::EnumString, VariantArray)]
#[strum(serialize_all = "lowercase")]
pub enum Tint {
    /// Night, ink.
    Black,
    /// Stone, fog.
    Grey,
    /// Snow, paper.
    White,
    /// Brick, blood.
    Red,
    /// Rust, skin, sunset.
    Orange,
    /// Sand, straw.
    Yellow,
    /// Leaves, grass.
    Green,
    /// Shallow water.
    Teal,
    /// Sky, sea.
    Blue,
    /// Dusk.
    Purple,
    /// Blossom.
    Pink,
}

impl Tint {
    /// Its red, green and blue.
    #[must_use]
    pub const fn rgb(self) -> [u8; 3] {
        match self {
            Self::Black => [0x1c, 0x1c, 0x1e],
            Self::Grey => [0x80, 0x80, 0x80],
            Self::White => [0xe8, 0xe8, 0xe6],
            Self::Red => [0xa0, 0x38, 0x30],
            Self::Orange => [0xc0, 0x80, 0x50],
            Self::Yellow => [0xd0, 0xb8, 0x68],
            Self::Green => [0x58, 0x80, 0x48],
            Self::Teal => [0x40, 0x88, 0x88],
            Self::Blue => [0x48, 0x78, 0xb0],
            Self::Purple => [0x70, 0x50, 0x90],
            Self::Pink => [0xd0, 0x88, 0xa8],
        }
    }

    /// The one nearest to a colour.
    #[must_use]
    pub fn nearest(colour: [u8; 3]) -> Self {
        let far =
            |tint: &&Self| -> u32 { tint.rgb().iter().zip(colour).map(|(a, b)| u32::from(a.abs_diff(b)).pow(2)).sum() };
        Self::VARIANTS.iter().min_by_key(far).copied().unwrap_or(Self::Grey)
    }
}

#[cfg(test)]
mod tests {
    use strum::VariantArray;

    use super::Tint;

    #[test]
    fn a_colour_goes_to_the_tint_beside_it() {
        for tint in Tint::VARIANTS {
            assert_eq!(Tint::nearest(tint.rgb()), *tint);
        }
        assert_eq!(Tint::nearest([0, 0, 0]), Tint::Black);
        assert_eq!(Tint::nearest([0x87, 0xa0, 0xc8]), Tint::Blue);
        assert_eq!(Tint::nearest([0x48, 0x68, 0x38]), Tint::Green);
    }
}
