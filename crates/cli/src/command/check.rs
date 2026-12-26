use clap::Args;
use model::{Key, Origin, Special};
use show::{Line, Tone};
use site::Built;

use super::Source;
use crate::error::Error;
use crate::publish::Publish;
use crate::told::Told;

#[derive(Debug, Args)]
pub struct Check {
    /// Fail if any file has a warning, for CI.
    #[arg(long)]
    strict: bool,
    #[command(flatten)]
    source: Source,
}

impl Check {
    /// The port of a site that is not served anywhere: the one of plain HTTP, which addresses leave out.
    const PORT: u16 = 80;
    pub fn run(self) -> exn::Result<(), Error> {
        self.source.there()?;
        let kept = self.source.keep.open()?;
        let done = Source::local(Self::PORT).and_then(|address| {
            let mut files = disk::Folder::new(&self.source.folder);
            self.source.build(&mut files, self.source.asked(&address), &mut site::Cache::on(kept.clone()))
        });
        self.source.keep.tidy(&kept);
        let made = match done {
            Ok(made) => made,
            Err(error) => {
                self.source.stopped(&error)?;
                return Err(error);
            }
        };
        if !self.source.lines() {
            self.after(&made.built).print();
        }
        if !self.strict {
            return Ok(());
        }
        made.strict().or_else(|error| {
            self.source.stopped(&error)?;
            Err(error)
        })
    }

    /// What to do in a folder that says no language.
    fn tongue() -> String {
        format!(
            "say which language you write in, so it is read out right: {} = \"en\" in {}",
            Key::Lang,
            Special::Settings
        )
    }

    /// What is said under a report: whose limits the folder was held to, and what to do now.
    fn after(&self, built: &Built) -> Told {
        let publish = Publish::of(&self.source.folder, built);
        let other = publish.server().filter(|gate| gate.host() != Source::HOSTED);
        let limits = match other {
            Some(gate) => format!("with ink's default limits; {gate} may have others"),
            None => format!("with the limits of {}", Source::HOSTED),
        };
        let told = Told::default().line(Tone::Quiet.say(limits));
        if built.report.files().is_empty() {
            return told.gap().next(self.source.first());
        }
        // A hint and not a note: no file is wrong, and only its writer knows which language it is.
        let silent = matches!(built.origins.0.get(&Key::Lang), None | Some(Origin::Default));
        let told = if silent { told.line(Tone::Quiet.say(Self::tongue())) } else { told };
        if let Some((says, step)) = publish.step() {
            told.gap().under(Line::from(Tone::Ink.say(says)), [step])
        } else {
            told
        }
    }
}
