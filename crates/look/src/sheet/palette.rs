use unspliced::css::Color;

/// The colours of a look by day, which its sheet and its pictures share.
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    /// Behind everything.
    pub ground: [u8; 3],
    /// The words.
    pub text: [u8; 3],
    /// Words that matter less.
    pub faint: [u8; 3],
}

impl Palette {
    /// What a browser shows a page in that says nothing of colours.
    pub const PAPER: Self = Self { ground: [255; 3], text: [0; 3], faint: [97; 3] };

    /// One of them, as a sheet has it.
    #[must_use]
    pub const fn colour([red, green, blue]: [u8; 3]) -> Color {
        Color::rgb(red, green, blue)
    }

    /// The icon of a site whose writer sent none: a dot of its words' colour on its ground, so that it shows on a
    /// light tab bar and a dark one.
    #[must_use]
    pub fn icon(self) -> String {
        let hex = |[red, green, blue]: [u8; 3]| format!("#{red:02x}{green:02x}{blue:02x}");
        let (ground, text) = (hex(self.ground), hex(self.text));
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\">\
             <rect width=\"16\" height=\"16\" rx=\"3\" fill=\"{ground}\"/>\
             <circle cx=\"8\" cy=\"8\" r=\"4\" fill=\"{text}\"/></svg>"
        )
    }
}
