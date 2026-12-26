use strum::Display;

/// Who hands out a token of a shape, and what they call it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Display)]
pub enum Maker {
    /// github.com.
    #[strum(serialize = "a GitHub token")]
    GitHub,
    /// gitlab.com.
    #[strum(serialize = "a GitLab token")]
    GitLab,
    /// npmjs.com.
    #[strum(serialize = "an npm token")]
    Npm,
    /// Amazon Web Services.
    #[strum(serialize = "an AWS access key")]
    Aws,
    /// slack.com.
    #[strum(serialize = "a Slack token")]
    Slack,
    /// stripe.com.
    #[strum(serialize = "a Stripe secret key")]
    Stripe,
}

/// An access token that is written out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Credential {
    /// Whose shape it has.
    pub maker: Maker,
    /// Whether it carries a checksum, and the right one: nobody makes such a one up by hand.
    pub summed: bool,
}
