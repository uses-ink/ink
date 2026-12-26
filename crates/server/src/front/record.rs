//! The records a writer is to make for a name, as the forms of those who sell names ask for them.

use model::Front;

/// One record: its type, name and value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    /// Its type.
    pub kind: Kind,
    /// The name it is made at.
    pub name: String,
    /// What it holds.
    pub value: String,
}

/// The types ink asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::Display)]
#[strum(serialize_all = "UPPERCASE")]
pub enum Kind {
    /// A name for another name.
    Cname,
    /// The same at a bare name, which some call ANAME or CNAME flattening.
    Alias,
    /// Words at a name.
    Txt,
    /// Who may make certificates.
    Caa,
}

impl Record {
    /// The label under a bare name at which its writer is named.
    pub(super) const MARK: &str = "_ink";

    /// The one that points a name under another at a writer's site.
    #[must_use]
    pub fn cname(name: &Front, target: &str) -> Self {
        Self { kind: Kind::Cname, name: name.to_string(), value: target.to_owned() }
    }

    /// The two a bare name needs: one that leads here, and one that says whose it is.
    #[must_use]
    pub fn bare(name: &Front, target: &str) -> [Self; 2] {
        let points = Self { kind: Kind::Alias, name: name.to_string(), value: target.to_owned() };
        let names = Self { kind: Kind::Txt, name: format!("{}.{name}", Self::MARK), value: target.to_owned() };
        [points, names]
    }

    /// The one that lets only `caa` make certificates for a name and all under it.
    #[must_use]
    pub fn caa(name: &Front, caa: &str) -> Self {
        Self { kind: Kind::Caa, name: name.to_string(), value: caa.to_owned() }
    }
}
