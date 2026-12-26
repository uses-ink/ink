/// How much of what keeps a build to its folders must be there.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, strum::Display, strum::EnumString, strum::IntoStaticStr, strum::VariantNames,
)]
#[strum(serialize_all = "lowercase")]
pub enum Confine {
    /// All of it, or nothing is built.
    Full,
    /// What this system has.
    Most,
    /// None: a build reaches all that the server can.
    None,
}
