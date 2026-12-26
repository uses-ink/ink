use std::str::FromStr;

use derive_more::Display;

use crate::{Elsewhere, Mail};

/// One entry of `me`: where else its writer is.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Display)]
pub enum Me {
    /// A mail address, which readers reply to.
    Mail(Mail),
    /// A page of theirs on another site, which may name this one as theirs in turn.
    #[display("a page")]
    Page(Elsewhere),
}

/// A text that is no entry of `me`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("neither a mail address nor a page")]
pub struct MeError;

impl FromStr for Me {
    type Err = MeError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let page = text.parse().map(Self::Page).ok();
        page.or_else(|| text.parse().map(Self::Mail).ok()).ok_or(MeError)
    }
}

#[cfg(test)]
mod tests {
    use super::{Me, MeError};

    #[test]
    fn it_is_a_mail_address_or_a_page() {
        assert!(matches!("wren@example.org".parse(), Ok(Me::Mail(_))));
        assert!(matches!("https://bikes.example/wren".parse(), Ok(Me::Page(_))));
        assert!(matches!("https://medium.example/@wren".parse(), Ok(Me::Page(_))));
        for no in ["wren", "@wren", "bikes.example/wren", "ftp://bikes.example"] {
            assert_eq!(no.parse::<Me>(), Err(MeError), "{no}");
        }
    }
}
