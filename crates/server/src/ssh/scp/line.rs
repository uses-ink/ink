use winnow::ascii::dec_uint;
use winnow::combinator::{alt, eof, preceded};
use winnow::token::{rest, take_while};
use winnow::{Parser, Result};

/// What an old scp says between files, a line each. A name is `None` when it is not UTF-8.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Line {
    /// `C0644 12 hi.md`: a file of so many bytes comes next.
    File {
        /// How many.
        bytes: u64,
        /// Its name.
        name: Option<String>,
    },
    /// `D0755 0 notes`: what follows is in this folder, until its [`Line::End`].
    Folder {
        /// Its name.
        name: Option<String>,
    },
    /// `E`: the folder ends.
    End,
    /// `T1766275200 0 1766275200 0`: when the next one last changed.
    Times {
        /// In seconds since 1970.
        changed: u64,
    },
    /// Something it could not read, which it has told whoever runs it.
    Skipped,
    /// It gives up.
    Broken,
}

impl Line {
    /// Reads a line without its end; `None` when it is none of these.
    pub fn read(line: &[u8]) -> Option<Self> {
        alt((
            preceded(b'C', entry).map(|(bytes, name)| Self::File { bytes, name }),
            preceded(b'D', entry).map(|(_, name)| Self::Folder { name }),
            (b'E', eof).map(|_| Self::End),
            (b'T', dec_uint, b' ', rest).map(|(_, changed, _, _)| Self::Times { changed }),
            (1, rest).map(|_| Self::Skipped),
            (2, rest).map(|_| Self::Broken),
        ))
        .parse(line)
        .ok()
    }
}

/// The size and the name after a mode, which means nothing here. The name is the rest, spaces too.
fn entry(from: &mut &[u8]) -> Result<(u64, Option<String>)> {
    let mode = take_while(1.., b'0'..=b'7');
    let name = rest.map(|name: &[u8]| str::from_utf8(name).ok().map(str::to_owned));
    let (_, _, bytes, _, name) = (mode, b' ', dec_uint, b' ', name).parse_next(from)?;
    Ok((bytes, name))
}

#[cfg(test)]
mod tests {
    use super::Line;

    #[test]
    fn each_line_is_read_and_nothing_else_is() {
        let name = |name: &str| Some(name.to_owned());
        assert_eq!(Line::read(b"C0644 12 my first.md"), Some(Line::File { bytes: 12, name: name("my first.md") }));
        assert_eq!(Line::read(b"C0644 0 \xff"), Some(Line::File { bytes: 0, name: None }));
        assert_eq!(Line::read(b"D0755 0 notes"), Some(Line::Folder { name: name("notes") }));
        assert_eq!(Line::read(b"E"), Some(Line::End));
        assert_eq!(Line::read(b"T1766275200 0 1766275200 0"), Some(Line::Times { changed: 1_766_275_200 }));
        assert_eq!(Line::read(b"\x01scp: gone.md: No such file"), Some(Line::Skipped));
        assert_eq!(Line::read(b"\x02"), Some(Line::Broken));
        for not in [
            &b""[..],
            b"X",
            b"Extra",
            b"C0644 12",
            b"C0644 -1 a",
            b"C 1 a",
            b"C0999 1 a",
            b"Cx 1 a",
            b"T",
            b"T-1 0 0 0",
        ] {
            assert_eq!(Line::read(not), None, "{}", not.escape_ascii());
        }
    }
}
