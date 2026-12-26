use model::Path;
use site::Tree;

use super::Config;
use crate::engine::{Engine, hugo};
use crate::table::Value;

/// What the settings of a program say of who may see a file.
impl Config {
    /// What of these settings keeps this file off the site: a folder, or the file. As Jekyll has it, a name is the start
    /// of any. What they say with a `*` in the middle is taken for more than it is, never for less.
    pub fn excludes(&self, file: &Path) -> Option<Path> {
        let path = file.as_str();
        let said = self.all.at(&["exclude"]).filter(|_| self.engine == Engine::Jekyll).map(Value::words);
        said.unwrap_or_default().iter().find_map(|name| {
            let start = name.trim_start_matches("./").trim_start_matches('/').trim_end_matches('*');
            if !start.contains(['*', '?', '[']) {
                let rest = path.strip_prefix(start)?;
                // Up to the end of the part of the path that the name ends in.
                let end = if start.ends_with('/') { Some(0) } else { rest.find('/') };
                let whole = path.strip_suffix(rest.get(end.unwrap_or(rest.len())..)?)?;
                return whole.trim_end_matches('/').parse().ok().or_else(|| Some(file.clone()));
            }
            // Of `a[bc]d*` only `a` and `d` are sure to be there.
            let mut sure = name.split(['*', '?', '[']).map(|part| part.split(']').next_back().unwrap_or(part));
            sure.all(|part| path.contains(part.trim_start_matches("./").trim_matches('/'))).then(|| file.clone())
        })
    }

    /// The files of settings that say of others who may see them, without a name ink could look for.
    pub(super) fn hides(engine: Engine, all: &Value, from: &[Path], tree: &Tree) -> Vec<Path> {
        let hides = match engine {
            Engine::Hugo => ["cascade", "ignoreFiles"].iter().any(|name| all.at(&[name]).is_some()),
            Engine::Jekyll => match all.at(&["defaults"]) {
                Some(Value::List(all)) => all.iter().any(|one| one.at(&["values", "published"]).is_some()),
                _ => false,
            },
            Engine::Obsidian => false,
        };
        // Hugo may have each part of its settings in a file of that name.
        let part = |path: &Path| path.parts().next() == Some(hugo::SETTINGS) && path.stem() == "cascade";
        let parts = tree.iter().map(|(path, _)| path).filter(|path| engine == Engine::Hugo && part(path));
        from.iter().filter(|_| hides).chain(parts).cloned().collect()
    }
}
