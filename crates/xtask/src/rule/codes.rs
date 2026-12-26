use std::collections::BTreeSet;

use strum::VariantNames;

use super::Rule;
use crate::repo::Repo;

/// Every error code is in `docs/reference/codes.md`, and every one there is a code. The codes of diagnostics are
/// compared by a test of `model`.
pub struct Codes;

impl Codes {
    pub const TABLE: &'static str = "docs/reference/codes.md";

    pub fn all() -> BTreeSet<&'static str> {
        let crates = [
            ink_cli::Error::VARIANTS,
            disk::Error::VARIANTS,
            site::Error::VARIANTS,
            store::Error::VARIANTS,
            #[cfg(target_os = "linux")]
            ink_server::Error::VARIANTS,
            #[cfg(target_os = "linux")]
            ink_server::Mistake::VARIANTS,
        ];
        crates.into_iter().flatten().copied().collect()
    }

    /// The first cell of a row of the error table: `` | `disk.read` | could not be read | ``.
    fn row(line: &str) -> Option<&str> {
        let code = line.strip_prefix("| `")?.split_once("` |")?.0;
        (!code.starts_with("ink.")).then_some(code)
    }
}

impl Rule for Codes {
    const NAME: &'static str = "codes";

    fn breaches(repo: &Repo) -> Vec<(String, String)> {
        let table: BTreeSet<&str> = repo.text(Self::TABLE).lines().filter_map(Self::row).collect();
        let all = Self::all();
        let missing = all.difference(&table).map(|code| format!("{code} is missing"));
        let stale = table.difference(&all).map(|code| format!("no error has the code {code}"));
        missing.chain(stale).map(|says| (Self::TABLE.to_owned(), says)).collect()
    }
}
