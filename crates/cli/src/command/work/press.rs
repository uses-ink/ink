use std::collections::BTreeMap;
use std::io::BufRead as _;
use std::ops::Bound;

use camino::Utf8PathBuf;
use clap::Args;
use disk::{Boot, Folder, Pack, Squeeze};
use exn::ResultExt;
use model::{Address, Answer, Blame, Filed, Filing, Hash, Order, Path, Size, Want, Wants};
use show::{Screen, Shown, grid};
use site::Cache;
use store::{Disk, Shelf};

use super::allowed::Allowed;
use crate::command::source::{Asked, Source};
use crate::confine::{Reach, Walls};
use crate::error::Error;
use crate::{Failure, reply};

/// Builds one writer's folder each time stdin has an [`Order`], and says on stdout how that went. What it read and drew
/// stays in memory for the next one, and nobody else's is ever in it.
#[derive(Debug, Args)]
pub struct Press {
    /// The folder of the site, all of which it may change.
    #[arg(long, value_name = "FOLDER")]
    site: Utf8PathBuf,
    /// Where the site lives.
    #[arg(long, value_name = "URL")]
    address: Address,
    /// Where the ink is that publishes it: its pages lead there, unless `credit` is off.
    #[arg(long, value_name = "URL")]
    ink: Option<Address>,
    /// What titles the site when `_ink.toml` does not [default: the folder's name].
    #[arg(long, value_name = "NAME")]
    name: Option<String>,
    /// What makes the site beside its folder, kept with it: one made by something else is to be built again.
    #[arg(long, value_name = "HASH")]
    by: Option<Hash>,
    /// The memory this may take before the system stops it, until whoever started it says otherwise [default: --max-memory].
    #[arg(long, value_name = "SIZE")]
    memory: Option<Size>,
    /// The most memory that may ever be raised to.
    #[arg(long, value_name = "SIZE")]
    max_memory: Size,
    /// Serve pictures that no build shrunk yet as they were sent, and name so many of them at most.
    #[arg(long, value_name = "COUNT")]
    later: Option<usize>,
    /// Give pages that have no picture a card with their title.
    #[arg(long)]
    cards: bool,
    /// The most bytes of a report.
    #[arg(long, value_name = "SIZE")]
    max_report: Size,
    /// End after one build, and hold on to nothing for another.
    #[arg(long)]
    once: bool,
    #[command(flatten)]
    allowed: Allowed,
    #[command(flatten)]
    walls: Walls,
    #[command(flatten)]
    source: Source,
}

impl Press {
    pub fn run(self) -> exn::Result<(), Error> {
        self.builds().or_else(|error| {
            if Failure::of(&error).full() {
                Self::say(&Answer::Full)?;
            }
            Err(error)
        })
    }

    fn builds(mut self) -> exn::Result<(), Error> {
        self.allowed.hold(&mut self.source);
        super::memory(self.memory.unwrap_or(self.max_memory), self.max_memory)?;
        let write = vec![self.source.keep.root()?, self.site.clone()];
        for path in &write {
            std::fs::create_dir_all(path).or_raise(|| Error::Folder { path: path.clone() })?;
        }
        // No confined program may ask.
        let boot = Boot::now();
        self.walls.enter(&Reach { read: vec![self.source.folder.clone()], write })?;
        // Only now: a thread that was there before would not be confined.
        super::tether();
        self.walls.crew()?;
        let kept = self.source.keep.open()?;
        let mut folder = Folder::new(&self.source.folder);
        let mut pack = Pack::open(&self.site, Squeeze::default(), boot).or_raise(|| Error::Write)?.by(self.by);
        let mut cache = Cache::on(kept.clone()).after(pack.record().or_raise(|| Error::Last)?);
        if !self.once {
            (folder, cache, pack) = (folder.lasting(), cache.lasting(), pack.lasting());
        }
        for line in std::io::stdin().lock().lines() {
            let line = line.or_raise(|| Error::Order)?;
            let order: Order = serde_json::from_str(&line).or_raise(|| Error::Order)?;
            if order.whole {
                cache = cache.afresh();
            }
            let made = kept.made();
            let answer = self.build(order, &mut folder, &mut cache, &mut pack)?;
            Self::say(&answer)?;
            Self::say(&self.settle(&answer, (&kept, made), &cache, &mut pack))?;
            if self.once {
                break;
            }
        }
        Ok(())
    }

    /// Builds the folder and puts the site live, or says what in the folder is in the way.
    fn build(
        &self,
        order: Order,
        folder: &mut Folder,
        cache: &mut Cache<Disk>,
        pack: &mut Pack,
    ) -> exn::Result<Answer, Error> {
        // It goes into a page, whose lines are a little in from the edge.
        let screen = Screen::new(order.colour, Screen::WIDTH - usize::from(grid::EDGE));
        let rows = if order.whole { Shown::Off } else { Shown::Glance };
        let asked = Asked {
            name: self.name.as_deref(),
            address: order.front.as_ref().unwrap_or(&self.address),
            given: Some(&self.address),
            ink: self.ink.as_ref(),
            secret: order.secret,
            now: order.now,
            cards: self.cards,
            later: self.later.is_some(),
            served: true,
        };
        let made = self.source.make(folder, cache, asked).and_then(|mut made| {
            made.built.report.renew(&order.sent);
            let quiet = order.again && made.built.report.news().0.next().is_none();
            let report = if quiet {
                String::new()
            } else {
                self.cut(made.listing(rows, Some(order.front.as_ref().unwrap_or(&self.address))).draw(&screen))
            };
            let sole = made.built.report.sole().filter(|_| !order.whole);
            let wants = self.wants(&made.built.wants, order.after);
            let files = if order.whole { Filed::all(&made.built.report, self.filing()) } else { Filing::default() };
            let answer = Answer::Live { report, sole, files, next: made.built.next, wants };
            pack.answer(made.built.account);
            pack.take(made.built.artifacts).or_raise(|| Error::Write)?;
            Ok(answer)
        });
        made.or_else(|error| {
            let failure = Failure::of(&error);
            if failure.blame() == Blame::Folder {
                let barred = failure.excerpt().map(Filed::barred);
                let files = if order.whole {
                    let last = pack.record().or_raise(|| Error::Write)?;
                    Filing::kept(barred, last.as_ref(), self.filing())
                } else {
                    Filing { files: barred.into_iter().collect(), left: 0 }
                };
                return Ok(Answer::Refused { report: self.cut(failure.drawn(&screen)), files });
            }
            drop(failure);
            Err(error)
        })
    }

    /// The most bytes what is filed of the files may take.
    fn filing(&self) -> usize {
        usize::try_from(Filed::room(self.max_report.0)).unwrap_or(usize::MAX)
    }

    /// What it says of what is left for later.
    fn wants(&self, wants: &BTreeMap<Path, Want>, after: Option<Path>) -> Wants {
        let left = (after.map_or(Bound::Unbounded, Bound::Excluded), Bound::Unbounded);
        let first = wants.range(left).take(self.later.unwrap_or_default());
        let pictures = wants.values().filter(|want| want.smaller).count();
        Wants { first: first.map(|(_, want)| want.clone()).collect(), pictures }
    }

    /// Does what the site can be live without: its compressed copies, its safety, and room in the cache, of which this
    /// build found so many things `made`.
    fn settle(
        &self,
        answer: &Answer,
        (kept, made): (&Shelf<Disk>, u64),
        cache: &Cache<Disk>,
        pack: &mut Pack,
    ) -> Answer {
        let plain = Screen::plain();
        let live = matches!(answer, Answer::Live { .. });
        let settled = if live { pack.settle(cache.last()).or_raise(|| Error::Write) } else { Ok(()) };
        let swept = self.source.keep.swept(kept, made);
        let safe = settled.is_ok();
        let troubles = settled.err().into_iter().chain(swept);
        let mut short = false;
        let troubles = troubles.map(|trouble| {
            let failure = Failure::of(&trouble);
            short |= failure.full();
            failure.drawn(&plain)
        });
        let troubles: Vec<_> = troubles.collect();
        Answer::Settled { safe, short, trouble: (!troubles.is_empty()).then(|| self.cut(troubles.concat())) }
    }

    /// The first of a report, as much as is asked for.
    fn cut(&self, mut report: String) -> String {
        let most = report.floor_char_boundary(self.max_report.bytes());
        if most < report.len() {
            // Whole lines, or a colour or a link would go on after it.
            report.truncate(report.get(..most).and_then(|text| text.rfind('\n')).unwrap_or_default());
            report.push_str("\nand more, too much to show\n");
        }
        report
    }

    fn say(answer: &Answer) -> exn::Result<(), Error> {
        reply::say(format_args!("{}", serde_json::to_string(answer).or_raise(|| Error::Reply)?))
    }
}
