//! What a preview says once it listens.

use exn::ResultExt as _;
use model::{Absolute, Address, Route};
use show::{Line, Screen, Tone};
use site::Built;

use super::Serve;
use super::lan::Lan;
use crate::command::Source;
use crate::error::Error;
use crate::line;
use crate::publish::Publish;
use crate::reply;
use crate::told::Told;

impl Serve {
    /// Says where the preview is, who else can open it, and what to do now; gives the address `--open` asks for.
    pub(super) fn greet(
        &self,
        port: u16,
        lan: Option<&Lan>,
        taken: Option<u16>,
        built: Option<&Built>,
    ) -> exn::Result<Option<Absolute>, Error> {
        let home = Source::local(port)?.at(&Route::home());
        let outer = lan.map(|lan| Self::outer(lan, port)).transpose()?;
        if self.source.json {
            for url in std::iter::once(&home).chain(outer.iter().map(|(url, _)| url)) {
                line::Line::Serving { url: url.as_str() }.print()?;
            }
        } else {
            let other = taken.map(|taken| format!(", {taken} is in use")).unwrap_or_default();
            let shown = Self::link(&home);
            reply::say(format_args!("\n  serving {} on {shown}  (ctrl-c stops{other})", self.source.folder))?;
            if let Some((url, name)) = &outer {
                reply::say(format_args!("  and on {name}  {}", Self::link(url)))?;
                reply::say(format_args!(
                    "  open that on a phone in the same network; if it does not load, let port {port} through the firewall here"
                ))?;
            }
        }
        if let Some((_, name)) = &outer {
            let who =
                format!("whoever is on {name} and has that address can open it, drafts too, and it goes unencrypted");
            Screen::print(&format!("  {}\n", Screen::stderr().tint(Tone::Odd, &who)));
        }
        if let Some(built) = built {
            if built.report.files().is_empty() {
                Told::default().next(self.source.first()).print();
            } else if let Some((says, step)) = Publish::of(&self.source.folder, built).step() {
                Told::default().under(Line::from(Tone::Ink.say(says)), [step]).print();
            }
        }
        // The one of this computer: a command line is there for others to read, and holds no key.
        Ok(self.open.then_some(home))
    }

    /// The address to hand on, and the name of the network it is good in.
    fn outer(lan: &Lan, port: u16) -> exn::Result<(Absolute, &str), Error> {
        let ip = lan.network.ip;
        let origin = format!("http://{ip}:{port}").parse::<Address>().or_raise(|| Error::Serve { port })?;
        Ok((origin.at(lan.door()), &lan.network.name))
    }

    /// An address that a terminal can open.
    fn link(url: &Absolute) -> String {
        Line::from(Tone::Strong.say(url.to_string()).to(url.clone())).draw(&Screen::stdout())
    }
}
