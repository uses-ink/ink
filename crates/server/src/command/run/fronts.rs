//! Writers' own domains, as a server is started with them.

use std::sync::Arc;
use std::time::Duration;

use ink_server::{Error, Fronts, Layout, Proof, Rules, System};
use jiff::Timestamp;
use model::Why;
use tokio::net::TcpListener;

use super::Run;

impl Run {
    /// What proves writers' domains; none unless `domains.listen` turns them on.
    ///
    /// # Errors
    /// When that address is one others reach, or there is no resolver.
    pub(super) fn proof(&self, layout: &Layout, clock: fn() -> Timestamp) -> exn::Result<Option<Arc<Proof>>, Error> {
        let Some(address) = self.domains.listen else { return Ok(None) };
        if !address.ip().is_loopback() {
            exn::bail!(Error::Loopback { address });
        }
        let rules = Rules {
            bare: self.domains.bare,
            account: self.domains.account.as_ref().map(ToString::to_string),
            issuer: self.domains.issuer.clone(),
            most: self.domains.most.get(),
            weekly: self.domains.weekly.get(),
            every: self.domains.every.0,
            patience: self.domains.patience.0,
            grace: self.domains.grace.0,
            wait: Proof::WAIT,
        };
        let fronts = Fronts::new(layout.clone());
        let proof = Proof::new(fronts, self.domain.clone(), rules, Arc::new(System::new()?), clock);
        let (name, caa) = (format!("*.{}", self.domain.name()), proof.caa());
        tracing::info!(name, caa, "writers may have domains; publish this CAA record in your own DNS");
        Ok(Some(Arc::new(proof)))
    }

    /// Puts the books right once no one else is changing them, and no start waits for that: what the host switched off
    /// is taken out of them, though it is served no more either way, and a name nobody has is freed. Until then it is
    /// tried again as often as domains are looked at.
    pub(super) async fn tidy(&self, layout: Layout, clock: fn() -> Timestamp, stop: impl Future<Output = ()> + Send) {
        let (on, bare) = (self.domains.listen.is_some(), self.domains.bare);
        let (fronts, mut stop) = (Fronts::new(layout), std::pin::pin!(stop));
        loop {
            let (fronts, now) = (fronts.clone(), clock());
            match tokio::task::spawn_blocking(move || Self::tidied(&fronts, on, bare, now)).await {
                Ok(Ok(())) => return,
                Ok(Err(error)) => tracing::error!(error = %Why::of(&error), "the books of domains are not right yet"),
                Err(error) => tracing::error!(%error, "the books of domains are not right yet"),
            }
            tokio::select! {
                () = &mut stop => return,
                () = tokio::time::sleep(self.domains.every.0) => {}
            }
        }
    }

    fn tidied(fronts: &Fronts, on: bool, bare: bool, now: Timestamp) -> exn::Result<(), Error> {
        let freed = fronts.free()?;
        for name in freed.there {
            tracing::warn!(%name, "nobody here has this domain any more, and it is free");
        }
        for error in freed.bad {
            tracing::error!(error = %Why::of(&error), "whose a domain is is not known");
        }
        if !(on && bare) {
            fronts.rest(|name| !on || (name.bare() && !bare), on, now)?;
            tracing::info!("domains that are switched off are served no more");
        }
        Ok(())
    }

    /// What ink's own pages say of them.
    pub(super) fn offered(proof: Option<&Proof>) -> Option<home::Domains> {
        let day = Duration::from_hours(24).as_secs();
        proof.map(|proof| home::Domains { bare: proof.rules.bare, kept: proof.rules.grace.as_secs() / day })
    }

    /// Answers Caddy until `stop`, where there are domains to answer for.
    pub(super) async fn answer(
        proof: Option<Arc<Proof>>,
        listener: Option<TcpListener>,
        stop: impl Future<Output = ()> + Send + 'static,
    ) -> std::io::Result<()> {
        match proof.zip(listener) {
            Some((proof, listener)) => proof.answer(listener, stop).await,
            None => Ok(()),
        }
    }
}
