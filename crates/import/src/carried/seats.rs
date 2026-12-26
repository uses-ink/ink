use std::collections::BTreeMap;

use model::{Path, Route};

use super::moving::Moving;
use crate::stand::Stand;

/// The files that come along, each with a place and an address of its own.
pub struct Seats<'a, 'b> {
    /// The address one had before.
    old: &'b dyn Fn(&Moving<'a>) -> Option<Route>,
    /// Each by its place.
    pub taken: BTreeMap<Path, Moving<'a>>,
    routes: BTreeMap<Route, Path>,
    /// The last number given to a name.
    last: BTreeMap<Path, usize>,
    /// Those that had the address of another, and have none now.
    pub without: Vec<Path>,
    /// Those whose name has a number now.
    pub renamed: Vec<Path>,
}

impl<'a, 'b> Seats<'a, 'b> {
    /// None taken yet.
    pub fn new(old: &'b dyn Fn(&Moving<'a>) -> Option<Route>) -> Self {
        let (taken, routes, last) = (BTreeMap::new(), BTreeMap::new(), BTreeMap::new());
        Self { old, taken, routes, last, without: Vec::new(), renamed: Vec::new() }
    }

    /// Gives a file its place. When another has it, or its address, both come if they had two before, as with a day in them: a number
    /// tells them apart. Otherwise it is that of the one that was to be seen, or that came first.
    pub fn add(&mut self, mut file: Moving<'a>) {
        let route = file.stand.route();
        let there = self.taken.contains_key(&file.stand.to).then_some(&file.stand.to);
        let there = there.or_else(|| self.routes.get(route.as_ref()?)).cloned();
        if let Some((to, other)) = there.and_then(|to| self.taken.get_key_value(&to)) {
            let apart = (self.old)(&file).zip((self.old)(other)).is_some_and(|(one, other)| one != other);
            if apart && other.draft() && !file.draft() {
                // The one to be seen keeps the name.
                let to = to.clone();
                if let Some(mut other) = self.taken.remove(&to) {
                    other.stand = self.numbered(other.stand);
                    self.renamed.push(other.from.clone());
                    self.sit(other);
                }
            } else if other.draft() && !file.draft() {
                let to = to.clone();
                self.without.extend(self.taken.remove(&to).map(|other| other.from.clone()));
            } else if apart {
                file.stand = self.numbered(file.stand);
                self.renamed.push(file.from.clone());
            } else if *to == file.stand.to {
                self.without.push(file.from.clone());
                return;
            }
        }
        self.sit(file);
    }

    fn sit(&mut self, file: Moving<'a>) {
        self.routes.extend(file.stand.route().map(|route| (route, file.stand.to.clone())));
        self.taken.insert(file.stand.to.clone(), file);
    }

    /// The same with the next number behind its name that nobody has.
    fn numbered(&mut self, stand: Stand) -> Stand {
        let last = self.last.entry(stand.to.clone()).or_insert(1);
        loop {
            *last += 1;
            let Some(to) = stand.to.sibling(&format!("{}-{last}.md", stand.to.stem())) else { return stand };
            let next = Stand { to, ..stand.clone() };
            if !self.taken.contains_key(&next.to) && next.route().is_none_or(|route| !self.routes.contains_key(&route))
            {
                return next;
            }
        }
    }
}
