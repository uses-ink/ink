use std::fmt;
use std::str::FromStr;

/// The name of a writer, and of their site under the domain: `wren` in `wren.uses.ink`. It is one label of a
/// domain name, in lowercase.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Handle(String);

/// Why a text is not a [`Handle`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum HandleError {
    /// Empty, or longer than a domain name takes.
    #[error("a name has 1 to {} characters", Handle::LONGEST)]
    Length,
    /// Something other than a letter, a digit or a dash.
    #[error("a name has only the letters a to z, digits and dashes")]
    Character,
    /// A dash where a domain name takes none.
    #[error("a name does not start or end with a dash, or have two in a row")]
    Dash,
}

impl Handle {
    /// The most characters of one label of a domain name.
    pub const LONGEST: usize = 63;

    /// The handle as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for Handle {
    type Err = HandleError;

    /// Uppercase is read as lowercase, as domain names are.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if text.is_empty() || text.len() > Self::LONGEST {
            return Err(HandleError::Length);
        }
        if !text.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-') {
            return Err(HandleError::Character);
        }
        // Two in a row also keeps out `xn--`, which browsers show as other letters than these.
        if text.starts_with('-') || text.ends_with('-') || text.contains("--") {
            return Err(HandleError::Dash);
        }
        Ok(Self(text.to_ascii_lowercase()))
    }
}

impl fmt::Display for Handle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::{Handle, HandleError};

    #[test]
    fn a_handle_is_one_label_of_a_domain_name() {
        assert_eq!("Wren-7".parse::<Handle>().unwrap().as_str(), "wren-7");
        let refused = |text: &str| text.parse::<Handle>().unwrap_err();
        assert_eq!(refused(""), HandleError::Length);
        assert_eq!(refused(&"a".repeat(64)), HandleError::Length);
        assert!("a".repeat(63).parse::<Handle>().is_ok());
        for text in ["a.b", "../a", "a/b", "é", "a_b", "a b", "a\n"] {
            assert_eq!(refused(text), HandleError::Character, "{text}");
        }
        for text in ["-a", "a-", "xn--80ak6aa92e"] {
            assert_eq!(refused(text), HandleError::Dash, "{text}");
        }
    }
}
