use clap::{Args, Subcommand};
use ink_server::{Deed, Error, Found, Fronts};
use jiff::tz::TimeZone;
use model::{Front, FrontError, Handle, Visible};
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
            Err(error) => Err(error),
        }
    }
}

impl Change {
    /// Makes the change, or with none lists the domains writers have or wait for, and those blocked.
    pub fn run(change: Option<Self>, root: &Root) -> exn::Result<(), Error> {
        let layout = root.there()?;
        let fronts = Fronts::new(layout.clone());
        let Some(change) = change else {
            let day = |at: jiff::Timestamp| TimeZone::UTC.to_datetime(at).date().to_string();
            let ties = fronts.list()?;
            let rows = ties.there.iter().map(|(handle, tie)| {
                let why = tie.found.as_ref().map(Found::brief).unwrap_or_default();
                [tie.name.shown(), handle.to_string(), tie.state.to_string(), day(tie.since), why]
            });
            let blocked = fronts.blocks()?.into_iter();
            let blocked = blocked
                .map(|name| [Visible::line(&name), String::new(), "blocked".to_owned(), String::new(), String::new()]);
            let none = "no domains yet. writers get them where domains.listen is set";
            return Command::all(&Columns::plain(rows.chain(blocked)), ties.bad, none);
        };
        #[expect(clippy::disallowed_methods, reason = "this is the host that passes it in")]
        let now = jiff::Timestamp::now();
        match change {
            Self::Remove(Named { domain }) => {
                let taken = fronts.remove(&domain, now)?;
                if taken.is_empty() {
                    exn::bail!(Error::Domain { name: domain });
                }
                let deeds: Vec<_> = taken.iter().map(|handle| Deed::Taken(&domain, handle)).collect();
                let from = Self::names(&taken);
                let said = format_args!("{domain} removed from {from}. their site is at its handle within a minute\n");
                Command::done(&layout, &deeds, said)
            }
            Self::Block(Named { domain }) => {
                let taken = fronts.block(&domain, now);
                if taken.is_err() && fronts.blocks()?.contains(&domain) {
                    let rest = "and not yet taken from whoever has it: run the command again";
                    let said = format_args!("{domain} is blocked, {rest}\n");
                    Command::done(&layout, &[Deed::Blocked(&domain)], said)?;
                }
                let taken = taken?;
                let from =
                    if taken.is_empty() { String::new() } else { format!(", taken from {}", Self::names(&taken)) };
                let mut deeds = vec![Deed::Blocked(&domain)];
                deeds.extend(taken.iter().map(|handle| Deed::Taken(&domain, handle)));
                let said = format_args!("{domain} and all under it are blocked{from}\n");
                Command::done(&layout, &deeds, said)
            }
            Self::Unblock(Named { domain }) => {
                if fronts.unblock(&domain)? {
                    let said = format_args!("{domain} is not blocked any more\n");
                    Command::done(&layout, &[Deed::Unblocked(&domain)], said)
                } else {
                    exn::bail!(Error::Domain { name: domain })
                }
            }
        }
    }

    fn names(handles: &[Handle]) -> String {
        handles.iter().map(Handle::as_str).collect::<Vec<_>>().join(", ")
    }
}
