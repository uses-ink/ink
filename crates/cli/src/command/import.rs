use camino::Utf8PathBuf;
use clap::Args;
use clap::builder::{PossibleValuesParser, TypedValueParser};
use disk::{Folder, Fresh};
use exn::{OptionExt, ResultExt};
use import::{Carried, Engine};
use model::{Every, Path, Quoted};
use show::{Line, Tone};
use site::{Limits, Scan};
use strum::VariantArray as _;

use crate::error::Error;
use crate::told::Told;

#[derive(Debug, Args)]
pub struct Import {
    /// The folder to import; it stays as it is.
    #[arg(value_parser = super::folder())]
    from: Utf8PathBuf,
    /// The folder to make.
    #[arg(value_parser = super::folder())]
    to: Utf8PathBuf,
    /// What it was made for, if ink cannot tell.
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
        let tree = Folder::new(&self.from).read(Scan::new(Limits::NONE)).or_raise(failed)?;
        let engine = self.engine.or_else(|| Engine::of(&tree));
        let engine = engine.ok_or_raise(|| Error::Engine { path: self.from.clone() })?;
        let carried = Carried::from(engine, &tree);
        to.fill(carried.files.iter().map(|(path, bytes)| (path, &**bytes))).or_raise(failed)?;
        self.told(engine, &carried).print();
        Ok(())
    }

    fn many(count: usize, what: &str) -> String {
        if count == 1 { format!("1 {what}") } else { format!("{count} {what}s") }
    }

    /// The first of these names, and how many more there are.
    fn few(names: &[&str]) -> String {
        let mut few: Vec<String> = names.iter().take(Self::MOST).map(|name| (*name).to_owned()).collect();
        let more = names.len().saturating_sub(few.len());
        few.extend((more > 0).then(|| format!("{more} more")));
        Every(&few).to_string()
    }

    /// What came of it, what did not come along and what to do next.
    fn told(&self, engine: Engine, carried: &Carried) -> Told {
        let writings = Self::many(carried.writings, "writing");
        let others = Self::many(carried.files.len().saturating_sub(carried.writings), "other file");
        let told = Told::done(self.to.as_str(), format!("{writings} and {others}, from {engine}"));
        let told = if carried.doubted.is_empty() {
            told
        } else {
            let why = "may show what was hidden: ink does not know how it was, so read these before you send them";
            let told = told.line(Tone::Odd.say(why));
            carried.doubted.iter().fold(told, |told, path| told.line(format!("  {path}"))).gap()
        };
        let left = Self::left(engine, carried);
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

    /// What did not come along, or not as ink has it, a row for each kind.
    fn left(engine: Engine, carried: &Carried) -> Vec<[Line; 2]> {
        let mut left: Vec<[Line; 2]> = Vec::new();
        let some = |files: &[Path]| {
            let some: Vec<_> = files.iter().take(3).collect();
            format!("{}{}", if files.len() > some.len() { "like " } else { "" }, Every(&some))
        };
        for path in &carried.broken {
            let why = format!("{path} has a mistake: none of its settings came");
            left.push([Tone::Odd.say("not read").into(), why.into()]);
        }
        if !carried.keys.is_empty() {
            let mut keys: Vec<_> = carried.keys.iter().collect();
            keys.sort_by_key(|(_, count)| std::cmp::Reverse(**count));
            let names: Vec<&str> = keys.iter().map(|(name, _)| name.as_str()).collect();
            left.push([Tone::Quiet.say("front matter").into(), Self::few(&names).into()]);
        }
        if !carried.settings.is_empty() {
            let names: Vec<&str> = carried.settings.iter().map(String::as_str).collect();
            left.push([Tone::Quiet.say("settings").into(), Self::few(&names).into()]);
        }
        if carried.plainer > 0 {
            let why = format!("line numbers and marked lines, in {}", Self::many(carried.plainer, "writing"));
            left.push([Tone::Quiet.say("code").into(), why.into()]);
        }
        // Feeds and lists have new addresses, which no alias can stand in for.
        if carried.filed > 0 {
            left.push([Tone::Odd.say("categories").into(), "are tags now, listed under /tags/".into()]);
        }
        if engine == Engine::Hugo {
            left.push([Tone::Odd.say("feed").into(), "is at /feed.xml, not /index.xml: tell who follows it".into()]);
        }
        if !carried.left.is_empty() {
            let count = Self::many(carried.left.len(), "file");
            left.push([Tone::Quiet.say(count).into(), some(&carried.left).into()]);
        }
        if !carried.unread.is_empty() {
            let why = format!("{}: a mistake in front matter", some(&carried.unread));
            left.push([Tone::Odd.say("as it was").into(), why.into()]);
        }
        left
    }
}
