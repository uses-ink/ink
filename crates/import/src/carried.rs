mod moving;
mod seats;

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use model::{Address, Path, Route, Special};
use site::{Class, Reserved, Tree};

use crate::anchors::Anchors;
use crate::body::{Body, Turned};
use crate::config::Config;
use crate::engine::{Engine, Folder};
use crate::front::{Front, Own, Written};
use crate::index::{Index, Known};
use crate::stand::Stand;
use moving::Moving;
use seats::Seats;

/// A folder for ink, made of one for another program, and what of that is not in it.
#[derive(Debug, Default)]
pub struct Carried {
    /// The files.
    pub files: BTreeMap<Path, Arc<[u8]>>,
    /// How many of them are writings.
    pub writings: usize,
    /// The names in front matter that ink has nothing for, and in how many files each was.
    pub keys: BTreeMap<String, usize>,
    /// The writings that are not in it, in a kind of markdown ink does not read or where the program shows none.
    pub lost: Vec<Path>,
    /// Those of them that another writing has the address of.
    pub without: Vec<Path>,
    /// The writings with a number behind their name, for another has it, and had another address.
    pub renamed: Vec<Path>,
    /// The other files that are not in it.
    pub left: Vec<Path>,
    /// The settings of the program that have a mistake, so nothing of them came along.
    pub broken: Vec<Path>,
    /// The settings of the program that ink has nothing for.
    pub settings: Vec<String>,
    /// How many writings were filed under categories, which are tags now.
    pub filed: usize,
    /// How many writings showed code with line numbers or the like.
    pub plainer: usize,
    /// Where the feed was, when that is another address than its own with ink: it is given there too.
    pub feeds: Vec<Route>,
    /// Whether some of the settings are in a program of the writer's, which ink does not run.
    pub coded: bool,
    /// The files that may have made the feed, or something else: ink cannot tell.
    pub makers: Vec<Path>,
    /// Where links led to that is not there: they are words now, and in how many writings.
    pub loose: BTreeMap<String, usize>,
    /// The names of days in writings that need one and have none ink could be sure of.
    pub days: BTreeMap<String, usize>,
    /// The notes of a diary, which are posts now like any other.
    pub diary: Vec<Path>,
    /// The writings that are drafts now, for not everybody was to see all of them, or nobody can tell: by what the marks call that ink
    /// does not know, what hides words, where a program is told to show nobody, or what stands for a day.
    pub doubted: BTreeMap<String, Vec<Path>>,
    /// The writings that are drafts too, which nobody sees: some programs hide only from lists what ink holds back.
    pub drafts: Vec<Path>,
    /// The writings that are as they were, for what they say of themselves cannot be read.
    pub unread: Vec<Path>,
}

impl Carried {
    /// Turns a folder of `engine` into one for ink.
    #[must_use]
    pub fn from(engine: Engine, tree: &Tree) -> Self {
        let program = engine.program();
        let config = Config::of(program, tree);
        let folder = Folder { tree, config: &config };
        let mut carried = Self { broken: config.broken.clone(), settings: config.untaken.clone(), ..Self::default() };
        (carried.feeds, carried.makers) = config.feeds(program, tree);
        carried.coded = program.coded();
        carried.files.extend(config.file(&carried.feeds).map(|(path, bytes)| (path, bytes.into())));
        let old = |file: &Moving<'_>| file.old(program, &file.written.as_ref()?.front, &config);
        let mut seats = Seats::new(&old);
        // ink writes these itself, `robots.txt` and the feed among them.
        let own: BTreeSet<Route> = Reserved::routes().chain(carried.feeds.iter().cloned()).collect();
        let texts = tree.iter().filter(|(path, _)| Stand::markdown(path));
        let texts: BTreeMap<&Path, Cow<'_, str>> =
            texts.filter_map(|(path, blob)| Some((path, blob.text().ok()?))).collect();
        for (from, blob) in tree.iter() {
            let text = texts.get(from);
            let written = text.and_then(|text| Written::read(text, program));
            let unread = written.is_none() && Stand::markdown(from);
            let none = Front::default();
            let front = written.as_ref().map(|written| &written.front);
            let stand = program.stand(from, front, folder).filter(|_| text.is_some() || !config.apart(from));
            let held = text.is_some_and(|text| site::Front::held(text));
            // A page without a word is a place where the program puts a list or a form of its own.
            let blank = written.as_ref().is_some_and(|written| written.front.given && written.body.trim().is_empty());
            let stand = stand.filter(|stand| {
                let used = matches!(Class::of(&stand.to), Ok(class) if class != Class::Private);
                used && !own.contains(&Route::kept(&stand.to)) && !carried.files.contains_key(&stand.to)
            });
            match stand {
                Some(stand) => {
                    let hidden = text.map(|_| config.hidden(program, from, &stand, front.unwrap_or(&none)));
                    let hidden = hidden.unwrap_or_default();
                    let unread = text.map(|text| &**text).filter(|_| unread);
                    seats.add(Moving { from, stand, written, unread, blank, hidden, held, bytes: &blob.bytes });
                }
                // What its settings say is in the settings of ink.
                None if config.from.contains(from) || carried.broken.contains(from) => {}
                None => carried.leave(from),
            }
        }
        let Seats { taken: mut moving, without, renamed, .. } = seats;
        for from in &without {
            carried.leave(from);
        }
        (carried.without, carried.renamed) = (without, renamed);
        // It still says something when it is a post, the home page, or the title of a folder with writings in it.
        let written = moving.values().filter(|file| !file.blank && file.written.is_some());
        let folders = written.flat_map(|file| std::iter::successors(file.stand.to.parent(), Path::parent));
        let folders: BTreeSet<Path> = folders.collect();
        let says = |file: &Moving<'_>| {
            let day = file.stand.day().or_else(|| file.written.as_ref()?.front.day);
            let home = Special::of(&file.stand.to) == Some(Special::Readme);
            let post = file.stand.dated && (!home || day.is_some());
            !file.blank || post || home && file.stand.to.parent().is_none_or(|folder| folders.contains(&folder))
        };
        let blank: Vec<Path> = moving.iter().filter(|(_, file)| !says(file)).map(|(to, _)| to.clone()).collect();
        for file in blank.iter().filter_map(|to| moving.remove(to)) {
            carried.leave(file.from);
        }
        let feeds = carried.feeds.clone();
        let Some(address) = config.address().or_else(|| Address::local(80)) else { return carried };
        let mut index = Index::new(program, &config, address, &feeds);
        for file in moving.values() {
            let front = file.written.as_ref().map(|written| &written.front);
            let route = front.and_then(|front| file.old(program, front, &config));
            // Another name for a note, where aliases are that.
            let names = front.map(|front| front.names.clone()).unwrap_or_default();
            let aliases = front.map(|front| file.aliases(front)).unwrap_or_default();
            let aliases = aliases.iter().filter_map(|alias| alias.parse().ok()).collect();
            let anchors = file.written.as_ref().map(|written| Anchors::of(written.body));
            index.add(Known { from: file.from, to: &file.stand.to, route, aliases, names, anchors });
        }
        for (to, file) in &moving {
            let bytes = match &file.written {
                None => carried.whole(file, |front, text| {
                    let body = Body { program, path: file.from, front, text, broken: config.breaks };
                    body.own(&index).held
                }),
                Some(written) => {
                    carried.writings += 1;
                    carried.filed += usize::from(!written.front.filed.is_empty());
                    let front = &written.front;
                    let dated = !file.stand.dated || front.day.or(file.stand.day()).is_some();
                    let mut other =
                        front.other((dated, file.themed(front).is_some()), |written| index.picture(file.from, written));
                    // What an address is made of counts there.
                    let holes =
                        |name: &String| config.pattern.as_ref().is_some_and(|all| all.contains(&format!(":{name}")));
                    let left = std::mem::take(&mut other.left).into_iter().filter(|name| !holes(name));
                    let left = left.filter(|name| file.odd().is_none_or(|(place, _)| place != name));
                    Self::count(&mut carried.keys, left);
                    Self::count(&mut carried.days, std::mem::take(&mut other.days));
                    let diary = config.diary.as_ref().is_some_and(|diary| file.from.below(diary.as_str()).is_some());
                    let body = Body { program, path: file.from, front, text: written.body, broken: config.breaks };
                    let Turned { text: body, plainer, held, loose } = body.own(&index);
                    Self::count(&mut carried.loose, loose);
                    let route = file.old(program, &written.front, &config);
                    let own = file.front(front, &other, route, !held.is_empty()).around(&body);
                    carried.hold(file, held, diary);
                    carried.plainer += usize::from(plainer);
                    own.into_bytes().into()
                }
            };
            carried.files.insert(to.clone(), bytes);
        }
        carried
    }

    /// A file as it was. A writing that cannot be read is a draft when some of it is `held`, all that is in it below that.
    fn whole(&mut self, file: &Moving<'_>, held: impl Fn(&Front, &str) -> BTreeSet<String>) -> Arc<[u8]> {
        let held = file.unread.map(|text| held(&Front::default(), text)).unwrap_or_default();
        if let Some(text) = file.unread.filter(|_| !file.hidden.is_empty() || !held.is_empty()) {
            self.hold(file, held, false);
            return Own::draft().around(text).into_bytes().into();
        }
        self.unread.extend(file.unread.map(|_| file.from.clone()));
        Arc::clone(file.bytes)
    }

    /// Names a writing nobody is to see yet, or a page of a `diary` that everybody can.
    fn hold(&mut self, file: &Moving<'_>, held: BTreeSet<String>, diary: bool) {
        let doubts = held.into_iter().chain(file.hidden.iter().cloned());
        let doubts: BTreeSet<String> = doubts.chain(file.odd().map(|(_, text)| text.clone())).collect();
        if file.draft() && doubts.is_empty() {
            self.drafts.push(file.from.clone());
        } else if doubts.is_empty() && diary {
            self.diary.push(file.from.clone());
        }
        for doubt in doubts {
            self.doubted.entry(doubt).or_default().push(file.from.clone());
        }
    }

    fn count(all: &mut BTreeMap<String, usize>, names: impl IntoIterator<Item = String>) {
        for name in names {
            *all.entry(name).or_default() += 1;
        }
    }

    /// Names a file that does not come along.
    fn leave(&mut self, from: &Path) {
        let written = Stand::markdown(from) || from.extension().is_some_and(|end| end == "mdx");
        if written { &mut self.lost } else { &mut self.left }.push(from.clone());
    }
}
