use std::collections::BTreeSet;
use std::ffi::OsString;

use camino::Utf8PathBuf;
use clap::ArgMatches;
use ink_server::Mistake;
use model::{Address, Coded as _};

use super::{Line, Place};
use crate::command::Server;
use crate::command::time::Time;

/// The settings of `words` for `run`, with these variables and a file that says this.
fn read(words: &[&str], variables: &[(&str, &str)], file: &str) -> exn::Result<ArgMatches, Mistake> {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("ink.toml");
    std::fs::write(&path, file).unwrap();
    let mut all: Vec<OsString> = vec!["ink-server".into(), "run".into(), "--config".into(), path.into()];
    all.extend(words.iter().map(Into::into));
    let variables = variables.iter().map(|(name, value)| ((*name).into(), (*value).into()));
    Server::line().read(&all, variables)
}

/// The code of what is wrong with a file, the text it is shown on, and what is said there.
fn wrong(file: &str) -> (&'static str, String, String) {
    let error = read(&[], &[], file).unwrap_err();
    let at = error.excerpt().unwrap();
    (error.code(), at.text[at.span.clone()].to_owned(), at.label.clone())
}

#[test]
fn a_key_is_words_in_lower_case_and_says_what_it_is_for() {
    let line = Server::line();
    for arg in line.args().filter(|arg| line.keys.contains(arg.get_id())) {
        let key = arg.get_id().as_str();
        assert!(
            key.split(Line::DOT).all(|word| !word.is_empty() && word.bytes().all(|b| b.is_ascii_lowercase())),
            "{key}"
        );
        assert!(arg.get_help().is_some(), "{key}");
        assert_eq!(arg.get_long(), Some(key));
    }
    assert_eq!(line.keys.len(), line.keys.iter().collect::<BTreeSet<_>>().len());
}

#[test]
fn no_two_settings_have_one_variable() {
    let line = Server::line();
    let names: Vec<_> = line.args().filter_map(clap::Arg::get_env).collect();
    assert_eq!(names.len(), names.iter().collect::<BTreeSet<_>>().len(), "{names:?}");
    assert_eq!(names.len(), line.keys.len() + 2, "the file and the journal have one too");
}

#[test]
fn no_key_is_also_the_beginning_of_another() {
    let line = Server::line();
    for id in &line.keys {
        let path: Vec<_> = id.as_str().split(Line::DOT).collect();
        assert!(matches!(line.at(&path), Place::Setting(_)) && line.under(&path).next().is_none(), "{id}");
    }
}

#[test]
fn a_flag_wins_over_a_variable_and_that_over_the_file_and_that_over_the_default() {
    let file = "domain = 'http://a.example'\nstop = '1s'\n[ssh]\nidle = '1s'\n[github]\nask = false\n";
    let seconds =
        |found: &ArgMatches, key: &str| found.subcommand().unwrap().1.get_one::<Time>(key).unwrap().0.as_secs();
    let ask = |found: &ArgMatches| *found.subcommand().unwrap().1.get_one::<bool>("github.ask").unwrap();
    let found = read(&["--domain=http://b.example"], &[], "").unwrap();
    assert_eq!((seconds(&found, "stop"), seconds(&found, "ssh.idle"), ask(&found)), (10, 600, true));
    let found = read(&[], &[], file).unwrap();
    assert_eq!((seconds(&found, "stop"), seconds(&found, "ssh.idle"), ask(&found)), (1, 1, false));
    let domain = found.subcommand().unwrap().1.get_one::<Address>("domain").unwrap();
    assert_eq!(domain, &"http://a.example".parse().unwrap(), "the file gives what has to be given");
    let flags = ["--stop=3s", "--ssh.idle=3s", "--github.ask=true"];
    let found = read(&flags, &[], file).unwrap();
    assert_eq!((seconds(&found, "stop"), seconds(&found, "ssh.idle"), ask(&found)), (3, 3, true));
}

#[test]
fn what_is_wrong_in_the_file_is_shown_at_its_place() {
    for (file, code, on, says) in [
        ("[ssh]\nadress = 3", "server.setting", "adress", "did you mean address?"),
        ("[shh]\nidle = '3s'", "server.setting", "shh", "did you mean ssh?"),
        ("'ssh.idle' = '3s'", "server.setting", "'ssh.idle'", "in quotes, a dot is part of the word"),
        ("root = ''", "server.value", "''", "something goes here"),
        ("[machine]\nmemory = 0", "server.value", "0", "a build needs some"),
        ("[ssh]\nport = 0", "server.value", "0", "none at all is not enough"),
        ("config = 'x'", "server.setting", "config", ""),
        ("[ssh]\nconnections = 0", "server.value", "0", "none at all is not enough"),
        ("[ssh]\nconnections = 'many'", "server.value", "'many'", "a whole number goes here"),
        ("[ssh]\nport = 70000", "server.value", "70000", "that is more than there can be"),
        ("[ssh]\nidle = 600", "server.value", "600", "a time is a number with its unit, like 90s, 10m or 1h"),
        ("[build]\ncards = 'no'", "server.value", "'no'", "it is true or false"),
        ("[build]\nconfine = 'no'", "server.value", "'no'", "it is full, most or none"),
        ("[log]\nlevel = 'loud'", "server.value", "'loud'", "a level is off, error, warn, info, debug or trace"),
        ("ssh = 3", "server.value", "3", "this is a section, with settings in it"),
        ("[ssh.idle]\na = 3", "server.value", "[ssh.idle]", "one value goes here, and no table"),
        ("[ssh]\nconnections = [3]", "server.value", "[3]", "one value goes here, and no array"),
        ("[ssh", "server.config", "", "unclosed table, expected `]`"),
    ] {
        assert_eq!(wrong(file), (code, on.to_owned(), says.to_owned()), "{file}");
    }
}

#[test]
fn a_wrong_value_in_the_file_is_found_even_when_a_flag_overrides_it() {
    let error = read(&["--ssh.idle=3s", "--domain=http://localhost"], &[], "[ssh]\nidle = 3").unwrap_err();
    assert_eq!(error.code(), "server.value");
}

#[test]
fn a_variable_of_ours_that_sets_nothing_or_sets_it_wrong_stops_the_start() {
    let error = read(&[], &[("INK_SSH_IDEL", "3s")], "").unwrap_err();
    assert_eq!((error.code(), error.help()), ("server.variable", "did you mean INK_SSH_IDLE?".to_owned()));
    let error = read(&[], &[("ink_ssh_idle", "3s")], "").unwrap_err();
    assert_eq!(error.help(), "did you mean INK_SSH_IDLE?");
    let error = read(&[], &[("INK_SSH_CONNECTIONS", "0")], "").unwrap_err();
    assert_eq!(error.code(), "server.given");
    for (name, value) in [("INKWELL", "x"), ("INK", "x"), ("JOURNAL_STREAM", "1:2"), ("INK_LOG", "ink_server=debug")] {
        assert!(read(&["--domain=http://localhost"], &[(name, value)], "").is_ok(), "{name}");
    }
}

#[test]
fn what_compose_takes_from_its_env_file_is_no_variable_ink_stops_at() {
    let compose = include_str!("../../../../../deploy/compose.yaml");
    let taken = compose.split("${").skip(1).filter_map(|rest| rest.split([':', '}']).next());
    let taken: BTreeSet<_> = taken.collect();
    assert!(taken.contains("IMAGE") && taken.contains("DOMAIN"), "{taken:?}");
    for name in taken {
        assert!(read(&["--domain=http://localhost"], &[(name, "x")], "").is_ok(), "{name}");
    }
}

/// What is read of `words` when the usual file is at `usual`.
fn by(usual: &Utf8PathBuf, words: &[&str]) -> exn::Result<ArgMatches, Mistake> {
    let mut line = Server::line();
    line.usual.clone_from(usual);
    let words: Vec<OsString> = ["ink-server"].iter().chain(words).map(Into::into).collect();
    line.read(&words, [])
}

#[test]
fn every_command_a_host_types_reads_the_usual_file_when_none_is_named() {
    let folder = tempfile::tempdir().unwrap();
    let usual = Utf8PathBuf::from_path_buf(folder.path().join("ink.toml")).unwrap();
    std::fs::write(&usual, "domain = 'http://a.example'\nroot = '/srv/ink'\n").unwrap();
    let line = Server::line();
    let commands: Vec<_> = line.command.get_subcommands().collect();
    assert!(commands.len() > 9 && commands.iter().any(|command| command.is_hide_set()));
    for command in commands {
        let name = command.get_name();
        if command.is_hide_set() {
            assert_eq!(line.there(Some(name)), None, "the server's own: {name}");
        } else if name != Line::WRITES {
            let found = by(&usual, &[name]).unwrap();
            assert_eq!(found.get_one::<Utf8PathBuf>("root").unwrap(), "/srv/ink", "{name}");
            assert_eq!(found.get_one::<Utf8PathBuf>("config"), Some(&usual), "{name}");
        }
    }
    assert_eq!(by(&usual, &["writers", "--root", "/b"]).unwrap().get_one::<Utf8PathBuf>("root").unwrap(), "/b");
    // What writes the file is not told by it.
    assert_eq!(by(&usual, &[Line::WRITES]).unwrap().get_one::<Utf8PathBuf>("config"), None);
}

#[test]
fn a_usual_file_that_cannot_be_read_stops_the_command_and_says_so() {
    let folder = tempfile::tempdir().unwrap();
    let file = Utf8PathBuf::from_path_buf(folder.path().join("file")).unwrap();
    std::fs::write(&file, "").unwrap();
    // A folder in its place, and a path through a file: neither can be read, by root either.
    for usual in [Utf8PathBuf::from_path_buf(folder.path().to_owned()).unwrap(), file.join("ink.toml")] {
        let error = by(&usual, &["writers"]).unwrap_err();
        assert_eq!(error.code(), "server.unread", "{usual}");
        assert!(error.help().contains("as one who may"), "{}", error.help());
    }
}
