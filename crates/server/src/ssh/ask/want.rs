use super::Denied;

/// What a writer wants of a domain of their own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Want {
    /// `domain`: how it stands.
    Look,
    /// `domain add blog.example.com`, as it was typed.
    Add(String),
    /// `domain remove`, or with the one name to forget.
    Remove(Option<String>),
}

/// What changes it.
#[derive(Debug, Clone, Copy, strum::Display, strum::EnumString, strum::IntoStaticStr)]
#[strum(serialize_all = "lowercase")]
pub enum Change {
    Add,
    Remove,
}

impl Want {
    /// Reads one. `check` and `status` are what someone may try for a look.
    ///
    /// # Errors
    /// When it is mistyped.
    pub fn read(words: &str) -> Result<Self, Denied> {
        let words: Vec<&str> = words.split_whitespace().collect();
        Ok(match words.as_slice() {
            [] | ["check" | "status"] => Self::Look,
            [change, rest @ ..] => match (change.parse().map_err(|_| Denied::Domain)?, rest) {
                (Change::Add, [name]) => Self::Add((*name).to_owned()),
                (Change::Remove, []) => Self::Remove(None),
                (Change::Remove, [name]) => Self::Remove(Some((*name).to_owned())),
                _ => return Err(Denied::Domain),
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Denied, Want};

    #[test]
    fn a_domain_is_looked_at_added_or_removed() {
        assert_eq!((Want::read(""), Want::read(" check")), (Ok(Want::Look), Ok(Want::Look)));
        assert_eq!(Want::read("add blog.example.com"), Ok(Want::Add("blog.example.com".to_owned())));
        assert_eq!(Want::read("remove"), Ok(Want::Remove(None)));
        assert_eq!(Want::read("remove blog.example.com"), Ok(Want::Remove(Some("blog.example.com".to_owned()))));
        for wrong in ["add", "add a b", "remove a b", "drop", "blog.example.com"] {
            assert_eq!(Want::read(wrong), Err(Denied::Domain), "{wrong}");
        }
    }
}
