use std::num::NonZeroUsize;

use clap::Subcommand;
use ink_server::{Deed, Error, Invite, Writers};
use show::{Columns, Screen};

use super::{Command, Root};

#[derive(Debug, Subcommand)]
pub enum Change {
    /// Makes invites of the host's and says them, one a line.
    Add {
        /// How many.
        #[arg(default_value_t = NonZeroUsize::MIN)]
        count: NonZeroUsize,
    },
    /// Takes an invite back, so that it lets nobody in.
    Remove {
        /// Its words: `oddly-calmly-tidy-otter`.
        invite: Invite,
    },
}

impl Change {
    /// Makes the change, or with none lists every open invite and who may give it.
    pub fn run(change: Option<Self>, root: &Root) -> exn::Result<(), Error> {
        let Some(change) = change else {
            let open = Writers::new(root.there()?).invites()?;
            let rows = open.there.into_iter().map(|(invite, from)| [invite.to_string(), Command::giver(from.as_ref())]);
            return Command::all(&Columns::plain(rows), open.bad, "no invite is open");
        };
        match change {
            Self::Add { count } => {
                let layout = root.there()?;
                let writers = Writers::new(layout.clone());
                for _ in 0..count.get() {
                    let invite = writers.invite(None, &mut rand::rng())?;
                    Command::done(&layout, &[Deed::Invited], format_args!("{invite}\n"))?;
                }
                // Beside the words, not among them: what reads them keeps reading invites alone.
                if let Some(gate) = layout.gate()? {
                    Screen::print(&format!("send a friend one of these, and this to type: {}\n", gate.join()));
                }
                Ok(())
            }
            Self::Remove { invite } => {
                let layout = root.there()?;
                Writers::new(layout.clone()).revoke(&invite)?;
                Command::done(&layout, &[Deed::Uninvited], format_args!("{invite} lets nobody in\n"))
            }
        }
    }
}
