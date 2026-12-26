use model::Path;

use super::Hugo;

/// The setting a file of the folder is the text of: `params.fr.toml` is the `params` of the language `fr`.
pub fn of(path: &Path) -> String {
    let (name, lang) = path.stem().split_once('.').unwrap_or((path.stem(), ""));
    match lang {
        _ if Hugo::NAMES.contains(&path.stem()) => String::new(),
        "" => name.to_owned(),
        lang if name == "languages" => format!("languages.{lang}"),
        lang => format!("languages.{lang}.{name}"),
    }
}
