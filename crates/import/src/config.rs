mod hidden;

use model::{Address, Key, Path, Route, Slug, Special};
use site::Tree;

use crate::engine::{Engine, hugo};
use crate::field::Field;
use crate::front::{Front, Own};
use crate::pattern::{Filling, Pattern};
use crate::stand::Stand;
use crate::table::{Table, Value};

/// The settings of the program the folder is for.
#[derive(Debug)]
pub struct Config {
    engine: Engine,
    all: Value,
    languages: Table,
    /// The files it was read from.
    from: Vec<Path>,
    /// Those that are there and have a mistake, so nothing of them was taken.
    broken: Vec<Path>,
    /// Those that say of other files who may see them.
    pub hides: Vec<Path>,
}

impl Config {
    /// The table of Hugo that themes read.
    const PARAMS: &'static str = "params";
    /// The names something is taken from, here or in what is made of a file.
    const TAKEN: [&'static str; 15] = [
        "title",
        "description",
        "tagline",
        "languageCode",
        "lang",
        "defaultContentLanguage",
        "author",
        "timezone",
        "timeZone",
        "baseURL",
        "baseurl",
        "url",
        "permalinks",
        "permalink",
        "languages",
    ];

    /// Those in a folder: empty when it has none, or none that can be read.
    pub fn of(engine: Engine, tree: &Tree) -> Self {
        let (mut from, mut broken) = (Vec::new(), Vec::new());
        let mut read = |name: &str| {
            let path: Path = name.parse().ok()?;
            let table = Self::table(&path, &tree.get(&path)?.bytes);
            if table.is_some() {
                from.push(path);
            } else {
                broken.push(path);
            }
            table
        };
        let all = engine.configs().iter().find_map(|name| read(name)).unwrap_or_default();
        let languages = match all.get("languages") {
            Some(Value::Table(languages)) => languages.clone(),
            _ => read(hugo::LANGUAGES).unwrap_or_default(),
        };
        let all = Value::Table(all);
        let hides = Self::hides(engine, &all, &from, tree);
        Self { engine, all, languages, from, broken, hides }
    }

    /// What a settings file says, unless it has a mistake.
    fn table(path: &Path, bytes: &[u8]) -> Option<Table> {
        let text = std::str::from_utf8(bytes).ok()?;
        match path.extension()?.as_str() {
            "toml" => toml::from_str(text).ok(),
            _ => serde_saphyr::from_str::<Option<Table>>(text).ok().map(Option::unwrap_or_default),
        }
    }

    /// Whether a folder has a settings file of this program, sound or not.
    pub fn has(engine: Engine, tree: &Tree) -> bool {
        engine.configs().iter().any(|name| name.parse::<Path>().is_ok_and(|path| tree.get(&path).is_some()))
    }

    /// The settings files that have a mistake.
    pub fn broken(&self) -> &[Path] {
        &self.broken
    }

    /// Whether what this file says is in it.
    pub fn read(&self, path: &Path) -> bool {
        self.from.contains(path)
    }

    /// Whether the site is in this language, among others.
    pub fn speaks(&self, lang: &str) -> bool {
        self.languages.contains_key(lang)
    }

    /// Whether it is the one its addresses do not name: `en`, when nothing says another.
    pub fn first(&self, lang: &str) -> bool {
        self.word(&[&["defaultContentLanguage"]]).map_or(lang == "en", |first| first == lang)
    }

    fn word(&self, places: &[&[&str]]) -> Option<String> {
        places.iter().find_map(|place| self.all.at(place)?.word())
    }

    /// Where the site is now, for links that name it whole.
    pub fn address(&self) -> Option<Address> {
        // To Jekyll the base is only the path under it.
        let places: &[&[&str]] =
            if self.engine == Engine::Jekyll { &[&["url"]] } else { &[&["baseURL"], &["baseurl"]] };
        self.word(places)?.parse().ok()
    }

    /// The names of what it says that ink takes nothing from: a theme, menus and the like.
    pub fn untaken(&self) -> Vec<String> {
        let Value::Table(all) = &self.all else { return Vec::new() };
        let mut untaken = Vec::new();
        for (name, value) in all {
            match value {
                Value::Table(within) if name == Self::PARAMS => {
                    let others = within.keys().filter(|key| !Self::TAKEN.contains(&key.as_str()));
                    untaken.extend(others.map(|key| format!("{name}.{key}")));
                }
                _ if !Self::TAKEN.contains(&name.as_str()) => untaken.push(name.clone()),
                _ => {}
            }
        }
        untaken
    }

    /// The same for ink.
    pub fn own(&self) -> Own {
        let mut own = Own::default();
        let mut say = |key, places: &[&[&str]]| own.say(key, self.word(places).map(Value::Text));
        say(Key::Title, &[&["title"]]);
        say(Key::Description, &[&["description"], &["params", "description"], &["tagline"]]);
        say(Key::Lang, &[&["languageCode"], &["lang"], &["defaultContentLanguage"]]);
        say(Key::Author, &[&["author"], &["params", "author"]]);
        say(Key::Timezone, &[&["timezone"], &["timeZone"]]);
        own
    }

    /// The settings as a file.
    pub fn file(&self) -> Option<(Path, Vec<u8>)> {
        let own = self.own();
        let text = toml::to_string(&own).ok().filter(|_| !own.is_empty())?;
        Some((Special::Settings.path(), text.into_bytes()))
    }

    /// The address a page has now.
    pub fn route(&self, stand: &Stand, front: &Front) -> Option<Route> {
        let mut folders = stand.folders();
        folders.truncate(stand.filed.unwrap_or(folders.len()));
        let (day, slug) = (front.day().or_else(|| stand.day()), stand.slug()?);
        let own = front.word(Field::Address);
        match self.engine {
            Engine::Hugo => {
                let section = folders.first().map_or("", Slug::as_str);
                let places: [&[&str]; 2] = [&["permalinks", section], &["permalinks", "page", section]];
                let pattern = own.or_else(|| self.word(&places));
                // Its name whole: Hugo keeps a date in it.
                let name = stand.to.stem().parse().ok()?;
                let title = front.word(Field::Title).and_then(|title| title.parse().ok());
                let title = title.as_ref().unwrap_or(&name);
                let slug = if front.word(Field::Slug).is_some() { &name } else { title };
                let filling = Filling { day, name: &name, title, slug, folders: &folders };
                pattern.map_or_else(
                    || Some(Route::page(folders.iter().chain([&name]))),
                    |pattern| Pattern::read(&pattern)?.fill(filling),
                )
            }
            Engine::Jekyll => {
                let pattern = self.word(&[&["permalink"]]).unwrap_or_else(|| Pattern::JEKYLL.to_owned());
                let pattern = Pattern::read(&pattern)?;
                if own.is_none() && !stand.dated {
                    let page = Route::page(folders.iter().chain([&slug]));
                    let file = stand.to.sibling(&format!("{slug}.html"));
                    return if pattern.closes() { Some(page) } else { file.map(|file| Route::kept(&file)) };
                }
                let filed: Vec<Slug> = front.filed().iter().filter_map(|name| name.parse().ok()).collect();
                let folders = [folders, filed].concat();
                let pattern = own.map_or(Some(pattern), |own| Pattern::read(&own))?;
                pattern.fill(Filling { day, name: &slug, title: &slug, slug: &slug, folders: &folders })
            }
            Engine::Obsidian => None,
        }
    }
}
