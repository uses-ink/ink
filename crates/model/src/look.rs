/// How a site looks: a stylesheet and a font set over one shared page structure.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    strum::Display,
    strum::EnumString,
    strum::IntoStaticStr,
    strum::VariantArray,
)]
#[strum(serialize_all = "lowercase")]
pub enum Look {
    /// Serif reading, warm paper or warm dark. The default.
    Quiet,
    /// The reader's own font and colours, nothing downloaded.
    Plain,
    /// Monospace, for people who live in a terminal.
    Mono,
    /// Headlines, a masthead and a red pencil.
    Magazine,
    /// Pictures first: large in the text, and a wall of them for a list.
    Gallery,
    /// ink's own crayons, for those who want them.
    Crayon,
}
