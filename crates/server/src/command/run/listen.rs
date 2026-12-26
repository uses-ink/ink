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

    pub(super) async fn listen(address: SocketAddr) -> exn::Result<TcpListener, Error> {
        TcpListener::bind(address).await.or_raise(|| Error::Listen { address })
    }

    /// Where a listener is, which the system picked when it was asked for port 0.
    pub(super) fn at(listener: &TcpListener, address: SocketAddr) -> exn::Result<SocketAddr, Error> {
        listener.local_addr().or_raise(|| Error::Listen { address })
    }
}
