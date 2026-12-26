use std::collections::BTreeSet;

use model::Path;
use regex_automata::meta::Regex;
use site::Tree;

use crate::config::Config;
use crate::engine::Program;
use crate::front::{Front, Written};
use crate::said::Said;
use crate::stand::Stand;
use crate::table::{Table, Value};

/// Something a program is told in one place about many files, by which some may be for nobody.
#[derive(Debug)]
pub struct Rule {
    /// Where it is said: the name of a setting, or a file.
    pub place: String,
    /// The files it is about.
    files: Regex,
    /// The kind of page it is about; any, when nothing is said.
    kind: Option<String>,
    /// What each of them says by it, unless it says something else itself; `None` when they are no part of the site.
    given: Option<Table>,
}

impl Rule {
    /// How an expression ends that is about a whole address: a folder stands for all that is in it, and an address for the file
    /// without its end.
    const WHOLE: &'static str = "(?:/.*|\\.[a-z]+)?$";

    /// One about the files with such an address, where `*` is any text; `None` when it says none.
    pub fn glob(place: &str, glob: &str) -> Option<Self> {
        let glob = glob.trim().trim_start_matches("./").trim_matches('/');
        if glob.is_empty() { None } else { Self::new(place, &[&Self::expression(glob), Self::WHOLE].concat()) }
    }

    /// One about the files whose address begins so, with `/` at its end only those in that folder; about each there is when
    /// nothing is said.
    pub fn start(place: &str, start: &str) -> Option<Self> {
        let folder = start.trim().ends_with('/');
        let start = start.trim().trim_start_matches("./").trim_matches('/');
        let expression = if start.is_empty() { String::new() } else { Self::expression(start) };
        Self::new(place, &[expression.as_str(), if folder && !start.is_empty() { Self::WHOLE } else { "" }].concat())
    }

    /// One for each of the globs these settings list, whose files are no part of the site.
    pub fn globs(said: &mut Said, places: &[&'static str]) -> impl Iterator<Item = Self> {
        let all = places.iter().map(|place| (*place, said.words(&[place]).unwrap_or_default())).collect::<Vec<_>>();
        all.into_iter().flat_map(|(place, globs)| globs.into_iter().filter_map(move |glob| Self::glob(place, &glob)))
    }

    /// One about the files an expression is found in.
    pub fn new(place: &str, expression: &str) -> Option<Self> {
        let files = Regex::new(expression).ok()?;
        Some(Self { place: place.to_owned(), files, kind: None, given: None })
    }

    /// One about all files in a folder, or about each there is.
    pub fn below(place: &str, folder: &str) -> Option<Self> {
        Self::glob(place, folder).or_else(|| Self::new(place, ""))
    }

    /// The same, by which they say this.
    pub fn given(self, table: Table) -> Self {
        Self { given: Some(table), ..self }
    }

    /// The same, for one kind of page.
    pub fn of(self, kind: Option<String>) -> Self {
        Self { kind, ..self }
    }

    /// A glob as an expression that finds no less: what stands in brackets is any text.
    fn expression(glob: &str) -> String {
        let mut expression = "(?i)^/?".to_owned();
        let mut signs = glob.chars();
        while let Some(sign) = signs.next() {
            match sign {
                '*' => expression.push_str(".*"),
                '?' => expression.push('.'),
                '[' | '{' => {
                    let close = if sign == '[' { ']' } else { '}' };
                    signs.by_ref().take_while(|sign| *sign != close).for_each(drop);
                    expression.push_str(".*");
                }
                sign => expression.extend(["\\x{", &format!("{:x}", u32::from(sign)), "}"]),
            }
        }
        expression
    }

    /// Whether it is about a file, called `rest` in the folder of the site it is in.
    fn about(&self, path: &Path, rest: Option<&Path>) -> bool {
        // An address has a dash for a blank in a name.
        let found = |path: &Path| {
            let whole = format!("/{path}");
            [path.as_str(), &whole, &whole.replace(' ', "-")].iter().any(|path| self.files.is_match(path))
        };
        found(path) || rest.is_some_and(found)
    }

    /// Whether by it nobody is to see a page that says this of itself, or only for a time.
    pub fn hides(&self, stand: &Stand, front: &Front, program: &dyn Program) -> bool {
        let Some(given) = &self.given else { return true };
        let given = given.iter().filter(|(name, _)| !front.has(name));
        let given: Table = given.map(|(name, value)| (name.clone(), value.clone())).collect();
        self.kind.as_ref().is_none_or(|kind| stand.is(kind))
            && (Front::hidden(&mut given.clone().into(), program).is_some() || Self::draft(&given))
    }

    /// Whether this in front matter makes a draft, in any of the ways ink knows. What cannot be written may be one.
    fn draft(given: &Table) -> bool {
        let text = serde_saphyr::to_string(given);
        !given.is_empty() && text.map_or(true, |text| site::Front::held(&format!("---\n{}\n---\n", text.trim_end())))
    }

    /// Those the pages of folders say for all below them: under `cascade`, and by being drafts themselves.
    pub fn sections(program: &dyn Program, tree: &Tree) -> Vec<Self> {
        let named = |path: &Path| path.stem().split('.').next() == Some("_index");
        let mut rules = Vec::new();
        for (path, blob) in tree.iter().filter(|(path, _)| Stand::markdown(path) && named(path)) {
            let Ok(text) = blob.text() else { continue };
            let folder = path.parent().map(|folder| folder.to_string()).unwrap_or_default();
            let front = Written::read(&text, program).map(|written| written.front).unwrap_or_default();
            rules.extend(Self::cascade(path.as_str(), &folder, &front.value("cascade")));
            if site::Front::held(&text) {
                let draft = Table::from([("draft".to_owned(), Value::Flag(true))]);
                rules.extend(Self::below(path.as_str(), &folder).map(|rule| rule.given(draft)));
            }
        }
        rules
    }

    /// What is said once for all pages below a folder, or for those its target names:
    /// <https://gohugo.io/configuration/cascade/>
    pub fn cascade(place: &str, folder: &str, cascade: &Value) -> Vec<Self> {
        let all = if let Value::Table(_) = cascade { std::slice::from_ref(cascade) } else { cascade.items() };
        let of = |one: &Value| {
            let Value::Table(table) = one else { return None };
            let target = |name: &str| ["target", "_target"].iter().find_map(|target| one.at(&[target, name])?.word());
            // One about lists is about no writing.
            if target("kind").is_some_and(|kind| !kind.contains("page") && !kind.contains('*')) {
                return None;
            }
            let rule = target("path").map_or_else(|| Self::below(place, folder), |path| Self::glob(place, &path))?;
            Some(rule.given(table.clone()))
        };
        all.iter().filter_map(of).collect()
    }
}

impl Config {
    /// Whether a file is no part of the site.
    pub fn apart(&self, path: &Path) -> bool {
        self.about(path).any(|rule| rule.given.is_none())
    }

    /// By what a page is for nobody, or not for all or for ever: what it says itself, and where else that is said.
    pub fn hidden(&self, program: &dyn Program, path: &Path, stand: &Stand, front: &Front) -> BTreeSet<String> {
        let rules = self.about(path).filter(|rule| rule.hides(stand, front, program));
        rules.map(|rule| rule.place.clone()).chain(front.hides.clone()).collect()
    }

    /// What is said elsewhere of a file.
    fn about<'a>(&'a self, path: &'a Path) -> impl Iterator<Item = &'a Rule> {
        let rest = self.below(path).map(|(rest, _)| rest);
        self.rules.iter().filter(move |rule| rule.about(path, rest.as_ref()))
    }
}
