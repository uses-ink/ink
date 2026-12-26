use std::io::ErrorKind;
use std::net::TcpListener;

use exn::ResultExt;

use crate::error::Error;

/// Where the preview listens.
pub struct Listen {
    /// What listens there.
    pub listener: TcpListener,
    /// Its number.
    pub port: u16,
    /// The usual one, when another had it.
    pub taken: Option<u16>,
}

impl Listen {
    /// The one a preview is on when none is asked for.
    const USUAL: u16 = 4747;
    /// How many after it are tried before the system picks one.
    const NEAR: u16 = 10;

    /// What `--port` is for.
    pub fn help() -> String {
        format!("The port on this machine to serve on [default: {}, or the next free one]", Self::USUAL)
    }

    /// Listens on the port `asked` for, or else on the first free one near the usual one.
    pub fn on(asked: Option<u16>) -> exn::Result<Self, Error> {
        let tries: Vec<u16> =
            asked.map_or_else(|| (Self::USUAL..Self::USUAL + Self::NEAR).chain([0]).collect(), |port| vec![port]);
        let first = tries.first().copied().unwrap_or_default();
        let mut last = None;
        for port in tries {
            match TcpListener::bind(("127.0.0.1", port)) {
                Ok(listener) => {
                    let failed = || Error::Serve { port };
                    // Asked for port 0, the system picks one.
                    let found = listener.local_addr().or_raise(failed)?.port();
                    listener.set_nonblocking(true).or_raise(failed)?;
                    let taken = (asked.is_none() && found != first).then_some(first);
                    return Ok(Self { listener, port: found, taken });
                }
                Err(error) if error.kind() == ErrorKind::AddrInUse => last = Some(error),
                Err(error) => return Err(exn::Exn::new(error).raise(Error::Serve { port })),
            }
        }
        let port = asked.unwrap_or(Self::USUAL);
        match last {
            Some(error) => Err(exn::Exn::new(error).raise(Error::Serve { port })),
            None => exn::bail!(Error::Serve { port }),
        }
    }
}
