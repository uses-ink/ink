use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use model::{Address, Key, Path, Special};
use site::{Class, Cut, Tree};

use crate::body::{Body, Turned};
use crate::config::Config;
use crate::engine::{Engine, Folder};
use crate::field::Field;
use crate::front::{Front, Own, Written};
use crate::index::Index;
use crate::stand::Stand;
use crate::table::Value;

/// A folder for ink, made of one for another program, and what of that is not in it.
#[derive(Debug, Default)]
pub struct Carried {
    /// The files.
    pub files: BTreeMap<Path, Arc<[u8]>>,
    /// How many of them are writings.
    pub writings: usize,
    /// The names in front matter that ink has nothing for, and in how many files each was.
    pub keys: BTreeMap<String, usize>,
    /// The files that are not in it.
    pub left: Vec<Path>,
    /// The settings of the program that have a mistake, so nothing of them came along.
    pub broken: Vec<Path>,
    /// The settings of the program that ink has nothing for.
    pub settings: Vec<String>,
    /// How many writings were filed under categories, which are tags now.
    pub filed: usize,
    /// How many writings showed code with line numbers or the like.
    pub plainer: usize,
    /// The writings that are as they were, for what they say of themselves cannot be read.
    pub unread: Vec<Path>,
    /// The files and folders, as they were named, that may show what was hidden: ink does not know how it was.
    pub doubted: BTreeSet<Path>,
}

/// A file on its way.
struct Moving<'a> {
    from: &'a Path,
    stand: Stand,
    written: Option<Written<'a>>,
    bytes: &'a Arc<[u8]>,
}

impl Carried {
    /// Turns a folder of `engine` into one for ink.
    #[must_use]
    pub fn from(engine: Engine, tree: &Tree) -> Self {
        let config = Config::of(engine, tree);
        let folder = Folder { tree, config: &config };
        let mut carried = Self {
            broken: config.broken().to_vec(),
            settings: config.untaken(),
            doubted: config.hides.iter().cloned().collect(),
            ..Self::default()
        };
        carried.files.extend(config.file().map(|(path, bytes)| (path, bytes.into())));
        let mut moving: BTreeMap<Path, Moving<'_>> = BTreeMap::new();
        for (from, blob) in tree.iter() {
            let written = Moving::written(engine, from, &blob.bytes);
            let unread = written.is_none() && Moving::markdown(from);
            let stand = engine.stand(from, written.as_ref().map(|written| &written.front), folder);
            let stand = stand.filter(|stand| {
                let used = matches!(Class::of(&stand.to), Ok(class) if class != Class::Private);
                used && !moving.contains_key(&stand.to) && !carried.files.contains_key(&stand.to)
            });
            match stand {
                Some(stand) => {
                    let to = stand.to.clone();
                    carried.unread.extend(unread.then(|| from.clone()));
                    moving.insert(to, Moving { from, stand, written, bytes: &blob.bytes });
                }
                // What its settings say is in the settings of ink.
                None if config.read(from) || carried.broken.contains(from) => {}
                None => carried.left.push(from.clone()),
            }
        }
        let Some(address) = config.address().or_else(|| Address::local(80)) else { return carried };
        let mut index = Index::new(engine, address);
        for file in moving.values() {
            let front = file.written.as_ref().map(|written| &written.front);
            let route = front.and_then(|front| config.route(&file.stand, front));
            // Another name for a note, where aliases are that.
            let names = front.map(Front::names).unwrap_or_default();
            index.add(file.from, &file.stand.to, route, names);
        }
        for (to, file) in &moving {
            carried.doubted.extend(config.excludes(file.from));
            let bytes = match &file.written {
                None => Arc::clone(file.bytes),
                Some(written) => {
                    carried.writings += 1;
                    carried.filed += usize::from(!written.front.filed().is_empty());
                    for name in &written.front.left {
                        *carried.keys.entry(name.clone()).or_default() += 1;
                    }
                    let (own, plainer) = file.own(engine, written, &config, &index);
                    carried.plainer += usize::from(plainer);
                    let hides = written.front.hides || engine.veils(&own);
                    let shown = hides && !file.draft(&written.front) || written.front.cascades;
                    carried.doubted.extend(shown.then(|| file.from.clone()));
                    own.into_bytes().into()
                }
            };
            carried.files.insert(to.clone(), bytes);
        }
        carried
    }
}

impl<'a> Moving<'a> {
    fn markdown(path: &Path) -> bool {
        path.extension().is_some_and(|extension| Class::MARKDOWN.contains(&extension.as_str()))
    }

    /// What is written in a file, if it is one of markdown that can be read.
    fn written(engine: Engine, path: &Path, bytes: &'a [u8]) -> Option<Written<'a>> {
        std::str::from_utf8(bytes).ok().filter(|_| Self::markdown(path)).and_then(|text| Written::read(text, engine))
    }

    /// The file for ink.
    fn own(&self, engine: Engine, written: &Written<'_>, config: &Config, index: &Index<'_>) -> (String, bool) {
        let Turned { text: body, plainer } = Body { engine, path: self.from, text: written.body }.own(index);
        let front = self.front(&written.front, config, index);
        // It cannot fail: every key is a word, and no value holds a type YAML has not.
        let text = match serde_saphyr::to_string(&front) {
            Ok(front_text) if !front.is_empty() => {
                format!("---\n{}\n---\n\n{}", front_text.trim_end(), body.trim_start_matches(['\r', '\n']))
            }
            // A rule that was below the front matter would be the start of one: a line above keeps it a rule.
            _ if matches!(Cut::of(&body), Some(Ok(_))) => format!("\n{body}"),
            _ => body,
        };
        (text, plainer)
    }

    fn draft(&self, front: &Front) -> bool {
        self.stand.draft || front.flag(Field::Draft) == Some(true) || front.flag(Field::Published) == Some(false)
    }

    fn front(&self, front: &Front, config: &Config, index: &Index<'_>) -> Own {
        let day = front.day().filter(|day| self.stand.dated && self.stand.day() != Some(*day));
        let image = front.word(Field::Image).map(|image| index.link(self.from, &image).unwrap_or(image));
        let mut aliases = front.words(Field::Aliases);
        let route = config.route(&self.stand, front).filter(|route| Some(route) != self.stand.route().as_ref());
        aliases.extend(route.map(|route| route.to_string()).filter(|route| !aliases.contains(route)));
        let mut own = Own::default();
        own.say(Key::Title, front.word(Field::Title).map(Value::Text));
        own.say(Key::Date, day.map(|day| Value::Text(day.to_string())));
        own.say(Key::Description, front.word(Field::Description).map(Value::Text));
        own.say(Key::Draft, self.draft(front).then_some(Value::Flag(true)));
        own.say(Key::Image, image.map(Value::Text));
        own.say(Key::Contents, front.flag(Field::Contents).map(Value::Flag));
        own.say(Key::Series, front.word(Field::Series).map(Value::Text));
        own.list(Key::Tags, front.words(Field::Tags));
        own.list(Key::Aliases, aliases);
        let readme = Special::of(&self.stand.to) == Some(Special::Readme);
        own.only(if readme { Key::README } else { Key::WRITING })
    }
}
