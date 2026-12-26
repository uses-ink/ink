/// One of the two ports.
#[derive(Debug, Clone, Copy, strum::AsRefStr)]
#[strum(serialize_all = "lowercase")]
pub enum Way {
    Ssh,
    Http,
}
