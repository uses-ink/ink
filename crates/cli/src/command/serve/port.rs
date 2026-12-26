use std::io::{self, ErrorKind};
use std::net::{Ipv4Addr, TcpListener};

use exn::ResultExt;

use crate::error::Error;

/// Where the preview listens.
pub struct Listen {
    /// What listens for this computer.
    pub listener: TcpListener,
    /// What listens for a network, on the same port.
    pub outer: Option<TcpListener>,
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

    /// Listens at `localhost`, and at the address of a network if one is given, on the port `asked` for, or else on
    /// the first near the usual one that is free on both.
    pub fn on(outer: Option<Ipv4Addr>, asked: Option<u16>) -> exn::Result<Self, Error> {
        let tries: Vec<u16> =
            asked.map_or_else(|| (Self::USUAL..Self::USUAL + Self::NEAR).chain([0]).collect(), |port| vec![port]);
        let first = tries.first().copied().unwrap_or_default();
        let mut last = None;
        for port in tries {
            match Self::both(outer, port) {
                Ok((listener, outer)) => {
                    let failed = || Error::Serve { port };
                    // Asked for port 0, the system picks one.
                    let found = listener.local_addr().or_raise(failed)?.port();
                    let taken = (asked.is_none() && found != first).then_some(first);
                    return Ok(Self { listener, outer, port: found, taken });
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

    fn both(outer: Option<Ipv4Addr>, port: u16) -> io::Result<(TcpListener, Option<TcpListener>)> {
        let bind = |at: Ipv4Addr, port: u16| {
            let listener = TcpListener::bind((at, port))?;
            listener.set_nonblocking(true)?;
            Ok::<_, io::Error>(listener)
        };
        let listener = bind(Ipv4Addr::LOCALHOST, port)?;
        let port = listener.local_addr()?.port();
        let outer = outer.map(|at| bind(at, port)).transpose()?;
        Ok((listener, outer))
    }
}
