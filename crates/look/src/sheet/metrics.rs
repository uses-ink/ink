use unspliced::css::{Dim, Num};

/// How much room a font takes, in ten-thousandths of its size: a letter of English on average, and above and below the
/// line. Those of the reader's fonts are from `@capsizecss/metrics` 4.5.0, and ink's own are measured alike.
#[derive(Debug, Clone, Copy)]
pub struct Metrics {
    pub width: i64,
    pub ascent: i64,
    pub descent: i64,
}

impl Metrics {
    /// On Apple's and Microsoft's systems.
    pub const GEORGIA: Self = Self::of(4458);
    pub const GEORGIA_BOLD: Self = Self::of(5186);
    pub const GEORGIA_ITALIC: Self = Self::of(4546);
    pub const ARIAL: Self = Self::of(4458);
    pub const ARIAL_BOLD: Self = Self::of(4800);
    /// On Android.
    pub const NOTO: Self = Self::of(4810);
    pub const NOTO_BOLD: Self = Self::of(5120);
    pub const NOTO_ITALIC: Self = Self::of(4690);
    pub const ROBOTO: Self = Self::of(4448);
    pub const ROBOTO_BOLD: Self = Self::of(4521);
    pub const ROBOTO_ITALIC: Self = Self::of(4326);

    /// Of a font that only stands in, whose own heights are not used.
    const fn of(width: i64) -> Self {
        Self { width, ascent: 0, descent: 0 }
    }

    const fn percent(share: i64, of: i64) -> Dim {
        Num::milli((share * 1000 + of / 2) / of * 100).of(Dim::pct(0).unit())
    }

    /// The `size-adjust` that makes this as wide as `font`.
    pub const fn size(self, font: Self) -> Dim {
        Self::percent(font.width, self.width)
    }

    /// The `ascent-override` that makes it as high, once it is that wide.
    pub const fn ascent(self, font: Self) -> Dim {
        Self::percent(font.ascent * self.width / font.width, 10_000)
    }

    /// The same for `descent-override`.
    pub const fn descent(self, font: Self) -> Dim {
        Self::percent(font.descent * self.width / font.width, 10_000)
    }
}

#[cfg(test)]
mod tests {
    use unspliced::Render as _;

    use super::Metrics;

    #[test]
    fn georgia_takes_the_room_of_literata() {
        let literata = Metrics { width: 4800, ascent: 11770, descent: 3080 };
        let (size, up, down) =
            (Metrics::GEORGIA.size(literata), Metrics::GEORGIA.ascent(literata), Metrics::GEORGIA.descent(literata));
        assert_eq!([size, up, down].map(|dim| dim.value().html()), ["107.7%", "109.3%", "28.6%"]);
    }
}
