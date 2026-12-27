use std::collections::BTreeMap;

use camino::Utf8PathBuf;
use clap::builder::{PossibleValuesParser, TypedValueParser};
use clap::{Args, ValueHint};
use disk::{Folder, Fresh};
use exn::{OptionExt, ResultExt};
use import::{Carried, Engine};
use model::{Every, Path, Quoted, Special, Visible};
use show::{Line, Tone};
use site::{Limits, Scan};
use strum::VariantArray as _;

use crate::error::Error;
use crate::told::Told;

#[derive(Debug, Args)]
pub struct Import {
    /// The folder to import; it stays as it is.
    #[arg(value_parser = super::folder(), value_hint = ValueHint::DirPath)]
    from: Utf8PathBuf,
    /// The folder to make.
    #[arg(value_parser = super::folder(), value_hint = ValueHint::DirPath)]
    to: Utf8PathBuf,
    /// The program it was made for, if ink takes it for another.
    #[arg(long = "as", value_name = "PROGRAM", value_parser = Self::programs())]
    engine: Option<Engine>,
}

impl Import {
    /// The most names of front matter that are said.
    const MOST: usize = 8;

    /// The programs by name, so that a slip in one is answered with the one meant.
    fn programs() -> impl TypedValueParser<Value = Engine> {
        let names = Engine::VARIANTS.iter().map(ToString::to_string);
        PossibleValuesParser::new(names).try_map(|name| name.parse::<Engine>())
    }

    pub fn run(self) -> exn::Result<(), Error> {
        let failed = || Error::Import;
        let to = Fresh::new(&self.to);
        // Before the work, which may take a while.
        to.check().or_raise(failed)?;
        if Folder::new(&self.from).holds(&self.to) {
            exn::bail!(Error::Inside { from: self.from.clone(), to: self.to.clone() });
        }
        let mut folder = Folder::new(&self.from);
        let tree = folder.read(Scan::new(Limits::NONE)).or_raise(failed)?;
        let engine = self.engine.or_else(|| Engine::of(&tree));
        let engine = engine.ok_or_raise(|| Error::Engine { path: self.from.clone() })?;
        let hidden = folder.some(&engine.hidden(), Scan::new(Limits::NONE).open()).or_raise(failed)?;
        let carried = Carried::from(engine, &tree.with(hidden));
        to.fill(carried.files.iter().map(|(path, bytes)| (path, &**bytes))).or_raise(failed)?;
        self.told(engine, &carried).print();
        Ok(())
    }

    fn many(count: usize, what: &str) -> String {
        if count == 1 { format!("1 {what}") } else { format!("{count} {what}s") }
    }

    /// The names that are in most writings, and in how many of these the first is.
    fn most(names: &BTreeMap<String, usize>) -> String {
        let mut names: Vec<_> = names.iter().collect();
        names.sort_by_key(|(_, count)| std::cmp::Reverse(**count));
        Self::few(&names.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>())
    }

    /// The first of these names, and how many more there are. A stranger wrote them, and may steer a terminal with one.
    fn few(names: &[&str]) -> String {
        let mut few: Vec<String> = names.iter().take(Self::MOST).map(|name| Visible::line(name)).collect();
        let more = names.len().saturating_sub(few.len());
        few.extend((more > 0).then(|| format!("{more} more")));
        Every(&few).to_string()
    }

    /// What came of it, what did not come along and what to do next.
    fn told(&self, engine: Engine, carried: &Carried) -> Told {
        let writings = Self::many(carried.writings, "writing");
        let others = Self::many(carried.files.len().saturating_sub(carried.writings), "other file");
        let came = format!("{writings} and {others}, from {engine}");
        // To those who read only the first line, none is no success.
        let told = if carried.writings > 0 {
            Told::done(self.to.as_str(), came)
        } else {
            Told::default().line(Tone::Odd.say(format!("{}  {came}", self.to))).gap()
        };
        let told = if carried.feeds.is_empty() {
            told
        } else {
            told.line(format!("your feed is given at {} too, so its readers stay", Every(&carried.feeds))).gap()
        };
        let doubted = Self::doubted(carried);
        let told = if doubted.is_empty() {
            told
        } else {
            let why = "drafts now: ink cannot tell if everybody may read them, or when they are from";
            told.line(Tone::Odd.say(why)).rows(doubted)
        };
        let left = Self::left(carried);
        let told = if left.is_empty() { told } else { told.line(Tone::Ink.say("left behind")).rows(left) };
        let to = Quoted::path(self.to.as_str().trim_end_matches('/'));
        // The server is not known, and its place is left for the writer to fill: no shell takes it as it is.
        let send = format!("{} <server>:/", Quoted::line(&["rsync", "-r", &format!("{to}/")]));
        let next = [
            (Quoted::line(&["ink", "serve", &to]), "look at it"),
            (Quoted::line(&["ink", "check", &to]), "what needs a hand"),
            (send, "send it to your ink server"),
        ];
        told.next(next)
    }

    /// What holds writings back, most of them first, and which these are.
    fn doubted(carried: &Carried) -> Vec<[Line; 2]> {
        let mut doubted: Vec<_> = carried.doubted.iter().collect();
        doubted.sort_by_key(|(_, files)| std::cmp::Reverse(files.len()));
        let row = |(name, files): (&String, &Vec<Path>)| {
            [Tone::Odd.say(Visible::line(name)).into(), Every(files).to_string().into()]
        };
        doubted.into_iter().map(row).collect()
    }

    /// What did not come along, or not as ink has it, a row for each kind.
    fn left(carried: &Carried) -> Vec<[Line; 2]> {
        let mut left: Vec<[Line; 2]> = Vec::new();
        let some = |files: &[Path]| {
            let some: Vec<_> = files.iter().take(3).collect();
            format!("{}{}", if files.len() > some.len() { "like " } else { "" }, Every(&some))
        };
        if !carried.lost.is_empty() {
            let count = Self::many(carried.lost.len(), "writing");
            left.push([Tone::Odd.say(count).into(), some(&carried.lost).into()]);
        }
        if !carried.without.is_empty() {
            let why = format!("{}: another writing has the address", some(&carried.without));
            left.push([Tone::Odd.say("one address").into(), why.into()]);
        }
        if !carried.renamed.is_empty() {
            let why = format!("{}: another has it, so theirs end in a number", some(&carried.renamed));
            left.push([Tone::Odd.say("one name").into(), why.into()]);
        }
        for path in &carried.broken {
            let why = format!("{path} has a mistake: none of its settings came");
            left.push([Tone::Odd.say("not read").into(), why.into()]);
        }
        if !carried.keys.is_empty() {
            left.push([Tone::Quiet.say("front matter").into(), Self::most(&carried.keys).into()]);
        }
        if !carried.days.is_empty() {
            let why =
                format!("{} may hold it: ink cannot tell, so these writings are pages", Self::most(&carried.days));
            left.push([Tone::Odd.say("no day").into(), why.into()]);
        }
        if !carried.settings.is_empty() {
            let names: Vec<&str> = carried.settings.iter().map(String::as_str).collect();
            left.push([Tone::Quiet.say("settings").into(), Self::few(&names).into()]);
        }
        if carried.plainer > 0 {
            let why = format!("line numbers and marked lines, in {}", Self::many(carried.plainer, "writing"));
            left.push([Tone::Quiet.say("code").into(), why.into()]);
        }
        if !carried.loose.is_empty() {
            let why = format!("{}: not in it, so links there are words now", Self::most(&carried.loose));
            left.push([Tone::Quiet.say("links").into(), why.into()]);
        }
        // Lists have new addresses, which no alias can stand in for.
        if carried.filed > 0 {
            left.push([Tone::Odd.say("categories").into(), "are tags now, listed under /tags/".into()]);
        }
        // Its address is in a program of theirs, which ink does not run.
        if carried.feeds.is_empty() && carried.coded {
            let elsewhere = match carried.makers.as_slice() {
                [] => "yours was elsewhere, name that".to_owned(),
                makers => format!("yours came from {}, name its address", some(makers)),
            };
            let why = format!("is at /feed.xml: if {elsewhere} in {}, under aliases", Special::Settings);
            left.push([Tone::Odd.say("feed").into(), why.into()]);
        }
        if !carried.left.is_empty() {
            let count = Self::many(carried.left.len(), "file");
            left.push([Tone::Quiet.say(count).into(), some(&carried.left).into()]);
        }
        if !carried.drafts.is_empty() {
            let count = Self::many(carried.drafts.len(), "draft");
            left.push([Tone::Odd.say(count).into(), format!("{}: ink shows nobody", some(&carried.drafts)).into()]);
        }
        if !carried.diary.is_empty() {
            let why = format!("{}: posts now, which readers can see", some(&carried.diary));
            left.push([Tone::Odd.say("daily notes").into(), why.into()]);
        }
        if !carried.unread.is_empty() {
            let why = format!("{}: a mistake in front matter", some(&carried.unread));
            left.push([Tone::Odd.say("as it was").into(), why.into()]);
        }
        left
    }
}
