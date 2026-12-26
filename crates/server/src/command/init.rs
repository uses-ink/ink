use std::fs::File;
use std::io::{ErrorKind, Write as _};
use std::net::SocketAddr;

use camino::{Utf8Path, Utf8PathBuf};
use clap::{Arg, Args};
use exn::ResultExt;
use ink_server::Error;
use model::Address;

use super::config::Config;
use super::setting::Line;
use super::{Command, Root, Server};

/// The settings a host says at once; the rest are written as comments.
#[derive(Debug, Args)]
pub struct Init {
    /// The domain sites are to live under: `https://example.com`, or `http://localhost:8080` to try.
    #[arg(long, value_name = "URL", env = "INK_DOMAIN")]
    domain: Option<Address>,
    /// Where ssh is to listen: `[::]:22` on a machine whose own sshd has moved.
    #[arg(long, value_name = "ADDRESS")]
    ssh: Option<SocketAddr>,
}

impl Init {
    /// Where it is written when no file is named.
    const FILE: &str = "ink.toml";
    const HEAD: &str = "# The settings of ink-server, each with what it is by itself; `ink-server run --help` says the same.\n\
                        # Take the `#` away to change one. A flag or a variable wins over this file.\n";

    pub fn run(self, root: &Root, config: Option<Utf8PathBuf>) -> exn::Result<(), Error> {
        let path = config.unwrap_or_else(|| Self::FILE.into());
        let failed = || Error::Keep { path: path.clone() };
        if let Some(folder) = path.parent().filter(|folder| !folder.as_str().is_empty()) {
            std::fs::create_dir_all(folder).or_raise(failed)?;
        }
        let mut file = match File::create_new(&path) {
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                return Command::say(format_args!("{path} is there already, and stays as it is\n"));
            }
            file => file.or_raise(failed)?,
        };
        let text = self.text(&Server::line(), root);
        file.write_all(text.as_bytes()).or_raise(failed)?;
        let next = match self.domain {
            Some(_) => "look at it, then",
            None => "say the domain in it, then",
        };
        Command::say(format_args!("wrote {path}\n{next}: {}\n", Self::check(&path)))
    }

    /// What to type to have a file looked at.
    fn check(path: &Utf8Path) -> String {
        if path == Config::USUAL { "ink-server check".to_owned() } else { format!("ink-server check --config {path}") }
    }

    /// The file: the settings at the top first, then a table for each section.
    fn text(&self, line: &Line, root: &Root) -> String {
        let mut sections = vec![(String::new(), Vec::new())];
        for setting in line.settings() {
            let key = setting.get_id().as_str();
            let mut words: Vec<_> = key.split(Line::DOT).collect();
            let word = words.pop().unwrap_or(key);
            let section = words.join(Line::DOT);
            let entry = self.entry(word, setting, root);
            match sections.iter_mut().find(|(name, _)| *name == section) {
                Some((_, entries)) => entries.push(entry),
                None => sections.push((section, vec![entry])),
            }
        }
        let tables = sections.into_iter().map(|(section, entries)| {
            let head = if section.is_empty() { section } else { format!("\n[{section}]\n") };
            head + &entries.concat()
        });
        [Self::HEAD.to_owned()].into_iter().chain(tables).collect()
    }

    /// One setting: what it is for, and what it is, as a comment unless the host said it.
    fn entry(&self, word: &str, setting: &Arg, root: &Root) -> String {
        let help = setting.get_help().map(ToString::to_string).unwrap_or_default();
        match self.said(setting.get_id().as_str(), root) {
            Some(value) => format!("# {help}\n{word} = {}\n", Self::value(&value)),
            None => format!("# {help}\n# {word} = {}\n", Self::usual(setting)),
        }
    }

    /// What the host said a setting is to be.
    fn said(&self, key: &str, root: &Root) -> Option<String> {
        match key {
            "domain" => self.domain.as_ref().map(ToString::to_string),
            "ssh.listen" => self.ssh.map(|at| at.to_string()),
            "root" => Some(&root.root).filter(|root| **root != Root::USUAL).map(ToString::to_string),
            _ => None,
        }
    }

    /// What a setting is when nobody says it, or a word for what goes there.
    fn usual(setting: &Arg) -> String {
        let word = setting.get_value_names().and_then(|names| names.first());
        let value = setting.get_default_values().first().map(|value| value.to_string_lossy());
        Self::value(&value.unwrap_or_else(|| word.map_or("", |word| word.as_str()).into()))
    }

    /// It, as TOML writes it: a number or a yes bare, all else in quotes.
    fn value(text: &str) -> String {
        let bare = text.parse::<u64>().map(toml::Value::try_from).ok();
        let bare = bare.or_else(|| text.parse::<bool>().map(toml::Value::try_from).ok());
        bare.and_then(Result::ok).unwrap_or_else(|| toml::Value::String(text.to_owned())).to_string()
    }
}

#[cfg(test)]
mod tests {
    use camino::Utf8PathBuf;

    use super::{Config, Init, Root, Server};

    /// The file `init` writes, with every setting it shows as a comment taken up too when `all`.
    fn written(all: bool) -> (usize, usize) {
        let init = Init { domain: "https://example.com".parse().ok(), ssh: "[::]:22".parse().ok() };
        let line = Server::line();
        let mut text = init.text(&line, &Root { root: Root::USUAL.into() });
        if all {
            let usual: Vec<_> = line.settings().filter(|arg| !arg.get_default_values().is_empty()).collect();
            text = text
                .lines()
                .map(|line| {
                    let taken = line.strip_prefix("# ").filter(|rest| {
                        usual.iter().any(|arg| {
                            let word = arg.get_id().as_str().split('.').next_back().unwrap();
                            rest.starts_with(&format!("{word} = "))
                        })
                    });
                    taken.filter(|rest| !Init::computed(rest)).unwrap_or(line)
                })
                .collect::<Vec<_>>()
                .join("\n");
        }
        let folder = tempfile::tempdir().unwrap();
        let path = Utf8PathBuf::from_path_buf(folder.path().join("ink.toml")).unwrap();
        std::fs::write(&path, &text).unwrap();
        let values = Config::open(&path).unwrap().values(&line).unwrap();
        (values.len(), line.settings().count())
    }

    impl Init {
        /// Whether a line shows a word for a value that is worked out, and no value.
        fn computed(line: &str) -> bool {
            line.split_once(" = ").is_some_and(|(_, value)| {
                let value = value.trim_matches('"');
                !value.is_empty() && value.chars().all(|c| c.is_ascii_uppercase())
            })
        }
    }

    #[test]
    fn the_file_it_writes_is_one_the_server_reads_and_says_only_what_it_was_told() {
        assert_eq!(written(false).0, 2);
    }

    #[test]
    fn the_usual_file_needs_no_naming() {
        assert_eq!(Init::check(Config::USUAL.into()), "ink-server check");
        assert_eq!(Init::check("ink.toml".into()), "ink-server check --config ink.toml");
    }

    #[test]
    fn every_value_it_shows_is_one_the_setting_takes() {
        let (read, settings) = written(true);
        assert!(read > settings * 3 / 4, "{read} of {settings}");
    }
}
