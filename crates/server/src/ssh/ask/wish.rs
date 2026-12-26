use crate::keys::{Name, Which};
use crate::ssh::denied::Denied;
use crate::writers::Code;

/// What a writer wants done with their keys, each of which is a computer to them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wish {
    /// `keys`
    List,
    /// `keys add`: how that goes, with a one-time word for a device that cannot type at `join@`.
    How,
    /// `keys add tidy-otter laptop`: let in the computer that waits under that code, and call it so.
    Add(Code, Option<Name>),
    /// `keys name computer-1 laptop`, or `keys name laptop` for the one it is typed on.
    Name(Option<Name>, Name),
    /// `keys remove laptop`
    Remove(Which),
}

/// What is done with a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::Display, strum::EnumString, strum::IntoStaticStr)]
#[strum(serialize_all = "lowercase")]
pub enum Act {
    List,
    Add,
    Name,
    Remove,
}

impl Wish {
    /// Reads one.
    ///
    /// # Errors
    /// When it is mistyped.
    pub fn read(words: &str) -> Result<Self, Denied> {
        let words: Vec<&str> = words.split_whitespace().collect();
        let act = words.first().map_or(Ok(Act::List), |act| act.parse()).map_err(|_| Denied::Key)?;
        Ok(match (act, words.get(1..).unwrap_or_default()) {
            (Act::List, []) => Self::List,
            (Act::Add, []) => Self::How,
            (Act::Add, [code]) => Self::Add(code.parse().map_err(Denied::Code)?, None),
            (Act::Add, [code, name]) => Self::Add(code.parse().map_err(Denied::Code)?, Some(name.parse()?)),
            (Act::Name, [name]) => Self::Name(None, name.parse()?),
            (Act::Name, [which, name]) => Self::Name(Some(which.parse()?), name.parse()?),
            (Act::Remove, [which]) => Self::Remove(which.parse()?),
            (Act::Remove, []) => return Err(Denied::Unremoved),
            (Act::Name, []) => return Err(Denied::Unnamed),
            _ => return Err(Denied::Key),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Denied, Which, Wish};
    use crate::keys::Name;

    #[test]
    fn a_wish_is_one_of_five_and_a_mistyped_one_is_no_file() {
        let read = Wish::read;
        let name = |text: &str| text.parse::<Name>().unwrap();
        assert_eq!((read(""), read(" list"), read("add")), (Ok(Wish::List), Ok(Wish::List), Ok(Wish::How)));
        let code = || "tidy-otter".parse().unwrap();
        assert_eq!(read("add Tidy-Otter"), Ok(Wish::Add(code(), None)));
        assert_eq!(read("add tidy-otter laptop"), Ok(Wish::Add(code(), Some(name("laptop")))));
        assert_eq!(read("name Laptop"), Ok(Wish::Name(None, name("laptop"))));
        assert_eq!(read("name computer-1 desk"), Ok(Wish::Name(Some(name("computer-1")), name("desk"))));
        assert_eq!(read("remove desk"), Ok(Wish::Remove(Which::Name(name("desk")))));
        let print = "SHA256:8Z5J4eaTX7/pTbBpaIFU9fwbibkFSbTNrOApOTJcQLg";
        assert_eq!(read(&format!("remove {print}")), Ok(Wish::Remove(Which::Print(print.parse().unwrap()))));
        for wrong in ["lime pie.md", "remove a b", "add tidy-otter a b", "list all"] {
            assert_eq!(read(wrong), Err(Denied::Key), "{wrong}");
        }
        assert_eq!((read("remove"), read("name")), (Err(Denied::Unremoved), Err(Denied::Unnamed)));
        assert!(matches!(read("add tidy"), Err(Denied::Code(_))));
        assert!(matches!(read("remove SHA256:a/b"), Err(Denied::Label(_))));
    }
}
