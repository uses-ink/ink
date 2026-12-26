use clap::{Args, Subcommand};
use ink_server::{Error, Fronts};
use model::{Front, FrontError};
use show::Columns;

use super::{Command, Root};

#[derive(Debug, Subcommand)]
pub enum Change {
    /// Takes a domain from its writer. They can ask for it again.
    Remove(Named),
    /// Takes a domain and all under it from whoever has one, and lets nobody have them.
    Block(Named),
    /// Undoes `block`.
    Unblock(Named),
}

/// One domain.
#[derive(Debug, Args)]
pub struct Named {
    /// Its name.
    #[arg(value_parser = Named::read)]
    domain: String,
}

impl Named {
    /// Reads any domain name, a bare one too: one is blocked with all under it.
    fn read(text: &str) -> Result<String, FrontError> {
        match text.parse::<Front>() {
            Ok(front) => Ok(front.to_string()),
            Err(FrontError::Bare(name)) => Ok(name),
            Err(error) => Err(error),
        }
    }
}

impl Change {
    /// Makes the change, or with none lists the domains writers have or wait for, and those blocked.
    pub fn run(change: Option<Self>, root: &Root) -> exn::Result<(), Error> {
        let fronts = Fronts::new(root.there()?);
        let Some(change) = change else {
            let ties = fronts.list()?;
            let rows =
                ties.there.iter().map(|(handle, tie)| [tie.name.shown(), handle.to_string(), tie.state.to_string()]);
            let blocked = fronts.blocks()?.into_iter().map(|name| [name, String::new(), "blocked".to_owned()]);
            return Command::all(&Columns::plain(rows.chain(blocked)), ties.bad, "no domains yet");
        };
        #[expect(clippy::disallowed_methods, reason = "this is the host that passes it in")]
        let now = jiff::Timestamp::now();
        match change {
            Self::Remove(Named { domain }) => {
                if fronts.remove(&domain, now)?.is_empty() {
                    exn::bail!(Error::Domain { name: domain });
                }
                Command::say(format_args!(
                    "{domain} is taken; a running server has the site at its handle within a minute\n"
                ))
            }
            Self::Block(Named { domain }) => {
                let taken = fronts.block(&domain, now)?;
                Command::say(format_args!(
                    "{domain} and all under it are blocked, {} taken from a writer\n",
                    taken.len()
                ))
            }
            Self::Unblock(Named { domain }) => {
                if fronts.unblock(&domain)? {
                    Command::say(format_args!("{domain} is not blocked any more\n"))
                } else {
                    exn::bail!(Error::Domain { name: domain })
                }
            }
        }
    }
}
