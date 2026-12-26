mod certificate;
mod disk;
mod found;
mod machine;
mod net;
mod report;

use std::process::ExitCode;

use camino::Utf8Path;
use clap::Args;
use exn::ResultExt;
use ink_server::{Error, Outlook};
use model::Visible;
use show::{Columns, Line, Screen};

use self::found::{Found, Verdict, Way};
use self::report::Report;
use super::owner::Owner;
use super::run::Run;
use super::{Command, Root};

/// What is asked of `check`.
#[derive(Debug, Args)]
pub struct Check {
    /// Asks nothing over the network. Without it, this machine's resolver is asked for the domain and a name under it,
    /// and both are asked for a page over https, where the certificate's last day is read. Nothing else is asked.
    #[arg(long)]
    offline: bool,
    /// Ends with 1 on a warning too, not only on what is wrong.
    #[arg(long)]
    strict: bool,
    /// Says it as one object of JSON.
    #[arg(long)]
    json: bool,
    #[command(flatten)]
    run: Run,
}

impl Check {
    pub fn run(self, root: &Root, config: Option<&Utf8Path>) -> exn::Result<ExitCode, Error> {
        let layout = root.layout();
        let folder = std::fs::metadata(layout.root()).ok();
        let served = folder.is_some() && layout.served()?;
        let settings = Found::Settings { file: config.map(Utf8Path::to_owned), domain: self.run.domain.clone() };
        let mut found = vec![settings];
        // Ports first: the right to a low one is root's, and is given up next.
        found.push(Found::port(Way::Ssh, self.run.ssh.listen, served));
        found.push(Found::port(Way::Http, self.run.http.listen, served));
        if let Some(folder) = &folder {
            Owner::of(folder).become_from_root(layout.root())?;
        }
        found.push(Found::folder(layout.root()));
        // A volume that was only just made belongs to root.
        let builds = Found::folder(&layout.builds());
        if builds.verdict() == Verdict::Wrong {
            found.push(builds);
        }
        let laid = Found::layout(&layout);
        let known = folder.is_some() && matches!(laid, Found::Layout(Outlook::Same { .. }));
        found.push(laid);
        if known {
            found.extend(Found::bad(&layout));
        }
        found.push(Found::walls(&self.run));
        let writers = known.then_some(&layout);
        found.extend(Found::disk(&layout, writers, &self.run.writer, &self.run.disk)?);
        found.push(Found::clock());
        found.push(Found::backup(&self.run.backup));
        if self.offline {
            found.push(Found::Offline);
        } else {
            found.push(Found::names(&self.run.domain));
            found.extend(Found::secured(&self.run.domain));
        }
        let failed = found.iter().any(|found| found.verdict().fails(self.strict));
        if self.json {
            let text = serde_json::to_string_pretty(&Report::from(&found[..])).or_raise(|| Error::Reply)?;
            Command::say(format_args!("{text}\n"))?;
        } else {
            Command::say(format_args!("{}", Columns(Self::rows(&found)).draw(&Screen::stdout())))?;
        }
        Ok(ExitCode::from(u8::from(failed)))
    }

    fn rows(found: &[Found]) -> Vec<[Line; 3]> {
        let rows = found.iter().flat_map(|found| {
            let verdict = found.verdict();
            // What is found names files in the folder, which anyone who wrote one there has named.
            let says = |text: &str| Line::from(Visible::line(text));
            let row = [verdict.word().into(), Line::from(found.subject()), says(&found.to_string())];
            let fix = found.fix().map(|fix| [Line::default(), Line::default(), says(&format!("do: {fix}"))]);
            [Some(row), fix].into_iter().flatten()
        });
        rows.collect()
    }
}
