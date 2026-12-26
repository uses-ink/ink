/// What CSS asks for that no site loads: its styles and fonts are its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, strum::Display)]
pub enum Barred {
    /// `@import`, whatever it names: there is one file of CSS.
    #[strum(to_string = "@import loads nothing here, so what it would bring is missing")]
    Import,
    /// A font that is not on the reader's machine.
    #[strum(to_string = "no font is loaded from an address here, so readers see the next one in line")]
    Font,
}
