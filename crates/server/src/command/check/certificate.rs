use std::io::{Error, ErrorKind, Result};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs as _};
use std::sync::Arc;
use std::time::Duration;

use jiff::{SignedDuration, Timestamp};
use model::Address;
use rustls::pki_types::ServerName;
use rustls::{ClientConfig, ClientConnection, RootCertStore};
use x509_cert::der::Decode as _;

use super::found::Found;

mod deadline;
#[cfg(test)]
mod tests;

use self::deadline::Deadline;

/// The certificate a server shows: whose it is, and from when to when it holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shown {
    /// The name it was asked for.
    pub name: String,
    /// Who signed it, as it says itself.
    pub issuer: String,
    pub from: Timestamp,
    pub until: Timestamp,
}

impl Shown {
    /// The one `asked` shows to a client that trusts what browsers trust, and what this machine does.
    pub fn at(asked: &Address, patience: Duration) -> Result<Self> {
        let mut roots = RootCertStore { roots: webpki_roots::TLS_SERVER_ROOTS.to_vec() };
        let own = rustls_native_certs::load_native_certs();
        roots.add_parsable_certificates(own.certs);
        Self::trusted(asked, patience, roots).map_err(|error| match own.errors.first() {
            Some(unread) => Error::new(error.kind(), format!("{error}; this machine's certificates: {unread}")),
            None => error,
        })
    }

    /// The handshake and nothing after it, all of it within `patience`.
    fn trusted(asked: &Address, patience: Duration, roots: RootCertStore) -> Result<Self> {
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let config = ClientConfig::builder_with_provider(provider).with_safe_default_protocol_versions();
        let config = config.map_err(Error::other)?.with_root_certificates(roots).with_no_client_auth();
        let server = match asked.ip() {
            Some(ip) => ServerName::from(ip),
            None => ServerName::try_from(asked.name()).map_err(Error::other)?,
        };
        let mut session = ClientConnection::new(Arc::new(config), server).map_err(Error::other)?;
        let deadline = Deadline::after(patience);
        let mut stream = Self::connect(asked, &deadline)?;
        // One read or write at a time, each with what is left: a server that sends a byte now and then ends here too.
        while session.is_handshaking() {
            deadline.bound(&stream)?;
            if session.wants_write() {
                session.write_tls(&mut stream).map_err(|error| deadline.said(error))?;
            } else {
                if session.read_tls(&mut stream).map_err(|error| deadline.said(error))? == 0 {
                    return Err(Error::from(ErrorKind::UnexpectedEof));
                }
                session.process_new_packets().map_err(|error| Error::new(ErrorKind::InvalidData, error))?;
            }
        }
        let shown = session.peer_certificates().and_then(<[_]>::first);
        let shown = shown.ok_or_else(|| Error::from(ErrorKind::InvalidData))?;
        Self::read(asked.name(), shown)
    }

    /// To the first of the addresses that answers.
    fn connect(asked: &Address, deadline: &Deadline) -> Result<TcpStream> {
        let port = asked.port();
        let ats: Vec<SocketAddr> = match asked.ip() {
            Some(ip) => vec![SocketAddr::new(ip, port)],
            None => (asked.name(), port).to_socket_addrs()?.collect(),
        };
        let mut failed = Error::from(ErrorKind::AddrNotAvailable);
        for at in ats {
            match TcpStream::connect_timeout(&at, deadline.left()?) {
                Ok(stream) => return Ok(stream),
                Err(error) => failed = error,
            }
        }
        Err(failed)
    }

    fn read(name: String, der: &[u8]) -> Result<Self> {
        let certificate = x509_cert::Certificate::from_der(der).map_err(Error::other)?;
        let certificate = certificate.tbs_certificate();
        let at = |since: Duration| {
            let since = SignedDuration::try_from(since).map_err(Error::other)?;
            Timestamp::from_duration(since).map_err(Error::other)
        };
        let from = at(certificate.validity().not_before.to_unix_duration())?;
        let until = at(certificate.validity().not_after.to_unix_duration())?;
        Ok(Self { name, issuer: certificate.issuer().to_string(), from, until })
    }

    /// When its renewal is overdue. Caddy, and certbot where the authority does not say when, renew with a third of its
    /// life left; by the time a third of that has gone by too, one that renews has had its tries.
    pub fn late(&self) -> Timestamp {
        let due = self.until.duration_since(self.from) / 3;
        self.until - (due - due / 3)
    }

    /// What `check` says of it at `now`.
    pub fn found(self, now: Timestamp) -> Found {
        let late = self.late();
        let Self { name, issuer, until: ends, .. } = self;
        if now < late { Found::Valid { name, issuer, ends } } else { Found::Unrenewed { name, issuer, ends, late } }
    }
}
