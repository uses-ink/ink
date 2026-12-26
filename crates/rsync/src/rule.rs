mod glob;

use regex_automata::meta::Regex;
use tokio::io::AsyncRead;

use crate::error::{Error, Result};
use crate::order::Delete;
use crate::wire::Reader;
use glob::{Glob, Misread};

/// What a client leaves out, which is then not deleted here either: the first rule that fits a name decides.
#[derive(Debug)]
pub struct Rules {
    all: Vec<Rule>,
    /// The bytes of memory left for more.
    left: usize,
}

#[derive(Debug)]
struct Rule {
    regex: Regex,
    glob: Glob,
    /// Whether what fits may be deleted.
    includes: bool,
    /// It is for what does not fit.
    unless: bool,
    /// It holds nothing back once the folder around it goes.
    perishes: bool,
}

/// What stands before the pattern of a rule.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[expect(clippy::struct_excessive_bools, reason = "each is a mark a rule may have")]
struct Head {
    includes: bool,
    unless: bool,
    perishes: bool,
    /// Which side it is for, when it is for one.
    sends: bool,
    takes: bool,
    /// For the names of attributes, of which ink keeps none.
    attributes: bool,
}

impl Rules {
    /// None yet, and `most` bytes of memory for those to come: a short rule can take a lot.
    pub fn new(most: usize) -> Self {
        Self { all: Vec::new(), left: most }
    }

    /// Reads the rules a client sends. Without `delete` they are only read past: what is left out is not sent.
    pub async fn read<R: AsyncRead + Unpin>(
        mut self,
        from: &mut Reader<R>,
        version: i32,
        delete: Option<Delete>,
    ) -> Result<Self> {
        loop {
            let length = usize::try_from(from.int().await?).ok();
            let line = match length.ok_or(Error::Strange("a rule of no length"))? {
                0 => return Ok(self),
                length => from.bytes(length).await?,
            };
            if let Some(delete) = delete {
                self.add(&line, version, delete.excluded)?;
            }
        }
    }

    fn add(&mut self, line: &[u8], version: i32, excluded: bool) -> Result<()> {
        if line == b"!" {
            self.all.clear();
            return Ok(());
        }
        let unknown = || Error::Rule { rule: String::from_utf8_lossy(line).into_owned() };
        let (head, pattern) = if version < 29 { Head::old(line) } else { Head::read(line).ok_or_else(unknown)? };
        // One for no side is for the sender alone when even what it leaves out is deleted.
        let ours = head.takes || !head.sends && !excluded;
        if !ours || head.attributes {
            return Ok(());
        }
        let (glob, regex) = Glob::read(pattern, self.left).map_err(|misread| match misread {
            Misread::Broken => unknown(),
            Misread::Big => Error::Long,
        })?;
        self.left = self.left.checked_sub(regex.memory_usage()).ok_or(Error::Long)?;
        let Head { includes, unless, perishes, .. } = head;
        self.all.push(Rule { regex, glob, includes, unless, perishes });
        Ok(())
    }

    /// Whether something the client does not have is left alone. `deep` says that the folder it is in goes.
    pub fn spare(&self, name: &[u8], folder: bool, deep: bool) -> bool {
        let fits = |rule: &&Rule| !(deep && rule.perishes) && rule.glob.fits(&rule.regex, name, folder) != rule.unless;
        self.all.iter().find(fits).is_some_and(|rule| !rule.includes)
    }
}

impl Head {
    /// Before protocol 29 a rule leaves out, unless it starts with a plus.
    fn old(line: &[u8]) -> (Self, &[u8]) {
        let plain = Self::default();
        match line {
            [b'+', b' ', pattern @ ..] => (Self { includes: true, ..plain }, pattern),
            [b'-', b' ', pattern @ ..] | pattern => (plain, pattern),
        }
    }

    /// Reads `-p *.tmp`; `None` for a rule that reads files of rules, or is seen from another folder.
    fn read(line: &[u8]) -> Option<(Self, &[u8])> {
        let end = line.iter().position(|byte| matches!(byte, b' ' | b'_'))?;
        let (words, pattern) = line.split_at_checked(end)?;
        let (sign, marks) = words.split_first()?;
        let mut head = Self { includes: *sign == b'+', ..Self::default() };
        if !matches!(sign, b'+' | b'-') {
            return None;
        }
        for mark in marks {
            match mark {
                b'!' => head.unless = true,
                b'p' => head.perishes = true,
                b's' => head.sends = true,
                b'r' => head.takes = true,
                b'x' => head.attributes = true,
                b',' => {}
                _ => return None,
            }
        }
        let pattern = pattern.get(1..).filter(|pattern| !pattern.is_empty())?;
        Some((head, pattern))
    }
}

#[cfg(test)]
mod tests;
