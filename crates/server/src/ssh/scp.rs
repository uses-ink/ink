mod intake;
mod line;
mod refusal;
mod star;
mod supply;

use model::Place;

use super::denied::Denied;

pub use intake::Intake;
pub use supply::Supply;

/// What an old scp asks of the scp it runs at the other end, as scp did before OpenSSH 9 and does still with `-O`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scp {
    /// `scp -t <path>`: take the files it sends.
    Take(Target),
    /// `scp -f <path>`: send it files.
    Give(Fetch),
}

/// Where files go that an old scp sends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    /// The folder they go in, or what the one file or folder sent is to be called.
    pub place: Place,
    /// Whether it must be a folder.
    pub folder: bool,
}

/// What an old scp wants back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fetch {
    /// The files and folders.
    pub places: Vec<Place>,
    /// Whether folders come too.
    pub folders: bool,
    /// Whether it is told when each last changed.
    pub times: bool,
}

impl Fetch {
    /// The most names with a star in one command: each is held against every name in its folder.
    pub const STARS: usize = 4;
}

impl Scp {
    /// Reads the words after `scp`, or says what is wrong with them.
    pub fn read(words: &[String]) -> Result<Self, Denied> {
        let (mut to, mut from, mut folder, mut folders, mut times) = (false, false, false, false, false);
        let mut words = words.iter().map(String::as_str).peekable();
        while let Some(options) = words.next_if(|word| word.starts_with('-')) {
            if options == "--" {
                break;
            }
            for option in options.chars().skip(1) {
                match option {
                    't' => to = true,
                    'f' => from = true,
                    'd' => folder = true,
                    'r' => folders = true,
                    'p' => times = true,
                    'v' | 'q' => {}
                    _ => return Err(Denied::Strange),
                }
            }
        }
        let paths: Vec<&str> = words.collect();
        match (to, from, paths.as_slice()) {
            // Whether folders come too, and with their times, shows in what is sent.
            (true, false, [path]) => {
                Ok(Self::Take(Target { place: Place::shell(path)?, folder: folder || path.ends_with('/') }))
            }
            (false, true, [_, ..]) => {
                let places: Vec<_> = paths.into_iter().map(Place::shell).collect::<Result<_, _>>()?;
                let starred = |place: &&Place| matches!(place, Place::At(path) if path.name().contains('*'));
                if places.iter().filter(starred).count() > Fetch::STARS {
                    return Err(Denied::Stars);
                }
                Ok(Self::Give(Fetch { places, folders, times }))
            }
            _ => Err(Denied::Strange),
        }
    }
}

#[cfg(test)]
mod tests {
    use model::Place;

    use super::{Denied, Fetch, Scp, Target};

    fn read(words: &[&str]) -> Result<Scp, Denied> {
        Scp::read(&words.iter().map(|&word| word.to_owned()).collect::<Vec<_>>())
    }

    fn at(path: &str) -> Place {
        Place::At(path.parse().unwrap())
    }

    #[test]
    fn the_words_say_where_files_go() {
        let to = |place, folder| Ok(Scp::Take(Target { place, folder }));
        assert_eq!(read(&["-t", "."]), to(Place::Root, false));
        assert_eq!(read(&["-r", "-p", "-d", "-t", "/"]), to(Place::Root, true));
        assert_eq!(read(&["-rt", "~/notes/"]), to(at("notes"), true));
        assert_eq!(read(&["-t", "my first.md"]), to(at("my first.md"), false));
        assert_eq!(read(&["-t", "--", "-x.md"]), to(at("-x.md"), false));
        assert_eq!(read(&["-t", "~wren"]), to(at("~wren"), false));
        assert_eq!(read(&["-t", "../../etc"]), to(at("etc"), false));
        for wrong in [&["-tf", "a.md"][..], &["a.md"], &["-t"], &["-t", "a", "b"], &["-tx", "a"], &["-t", "a\\b"]] {
            assert!(read(wrong).is_err(), "{wrong:?}");
        }
    }

    #[test]
    fn the_words_say_what_is_wanted_back() {
        let from = |places: &[Place], folders, times| Ok(Scp::Give(Fetch { places: places.into(), folders, times }));
        assert_eq!(read(&["-f", "a.md"]), from(&[at("a.md")], false, false));
        assert_eq!(read(&["-r", "-p", "-f", "/"]), from(&[Place::Root], true, true));
        assert_eq!(read(&["-f", "a.md", "../../etc/b"]), from(&[at("a.md"), at("etc/b")], false, false));
        for wrong in [&["-f"][..], &["-f", "a\\b"], &["-f", "a\nC0644 1 b"]] {
            assert!(read(wrong).is_err(), "{wrong:?}");
        }
        let starred = |many| read(&[&["-f"][..], &vec!["*.md"; many]].concat());
        assert!(starred(Fetch::STARS).is_ok());
        assert_eq!(starred(Fetch::STARS + 1), Err(Denied::Stars));
    }
}
