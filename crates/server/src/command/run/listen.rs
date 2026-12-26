//! What a running server listens for.

use std::net::SocketAddr;

use exn::ResultExt;
use ink_server::Error;
use tokio::net::TcpListener;
use tokio::signal::unix::Signal;

use super::Run;

impl Run {
    /// Done once someone asks the server to stop, from a terminal or a service manager.
    pub(super) async fn asked(mut term: Signal) {
        tokio::select! { _ = tokio::signal::ctrl_c() => {} _ = term.recv() => {} }
    }

    /// Where writers, readers and, when writers may have domains, Caddy come.
    pub(super) async fn listeners(&self) -> exn::Result<(TcpListener, TcpListener, Option<TcpListener>), Error> {
        let (way, window) = (Self::listen(self.ssh.listen).await?, Self::listen(self.http.listen).await?);
        let asking = match self.domains.listen {
            Some(address) => Some(Self::listen(address).await?),
            None => None,
        };
        Ok((way, window, asking))
    }

    async fn listen(address: SocketAddr) -> exn::Result<TcpListener, Error> {
        TcpListener::bind(address).await.or_raise(|| Error::Listen { address })
    }

    /// Where a listener is, which the system picked when it was asked for port 0.
    pub(super) fn at(listener: &TcpListener, address: SocketAddr) -> exn::Result<SocketAddr, Error> {
        listener.local_addr().or_raise(|| Error::Listen { address })
    }
}
