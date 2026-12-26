use ink_server::{Error, Layout, Writers};
use model::{Address, Gate, Handle};

use super::Run;
use crate::command::Root;

/// What a host is told when nobody has a site yet: the three things that come next.
pub(super) struct Welcome {
    /// The domain, while the server has no writer.
    domain: Option<Address>,
    /// What a command of the host has to say besides, to find the folder.
    root: Option<String>,
}

impl Run {
    pub(super) fn welcome(&self, layout: &Layout) -> exn::Result<Welcome, Error> {
        let writers = Writers::new(layout.clone()).list()?;
        let empty = writers.there.is_empty() && writers.bad.is_empty();
        let root = Some(layout.root()).filter(|root| *root != Root::USUAL);
        Ok(Welcome { domain: empty.then(|| self.domain.clone()), root: root.map(|root| format!(" --root {root}")) })
    }
}

impl Welcome {
    /// Says them, once the server listens where `gate` says.
    pub(super) fn say(&self, gate: &Gate) {
        let Some(domain) = &self.domain else { return };
        let root = self.root.as_deref().unwrap_or_default();
        tracing::info!("nobody has a site here yet. first, make an invite: ink-server invites add{root}");
        tracing::info!("second, sign up with it from your computer: {}", gate.join());
        if let Some(site) = "wren".parse::<Handle>().ok().and_then(|wren| domain.under(&wren)) {
            tracing::info!("third, send a folder; whoever signs up as wren gets {site}");
        }
    }
}
