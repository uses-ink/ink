use cli::{Failure, Line};
use disk::Folder;
use harness::Case;
use model::{Code, Fate, Path, Report};
use show::{Listing, Screen, Shown};
use site::{Build, Cache, Scan, Tree};

use crate::within::plain;

const FILES: [&str; 5] = ["_ink.toml", "a.md", "notes/_ink.toml", "_styles.css", "notes/b.md"];

/// A narrow terminal, the usual one and a wide one.
const WIDTHS: [usize; 3] = [24, 80, 200];

/// A file, what became of it, and its notes.
#[derive(Debug, PartialEq)]
struct File {
    name: String,
    fate: Fate,
    notes: Vec<Note>,
}

/// A note with its line and the words it points at.
#[derive(Debug, PartialEq)]
struct Note {
    code: Code,
    line: Option<usize>,
    words: Option<String>,
}

/// What a writer is told of a folder, less how many bytes it takes.
#[derive(Debug, Default, PartialEq)]
pub struct Seen {
    files: Vec<File>,
    /// The first line of what stopped the build.
    stopped: Option<String>,
}

impl Seen {
    /// Builds a folder of these files and draws all that is said of it.
    pub fn of(chunks: &[&[u8]]) -> Self {
        let mut rest = chunks.iter().copied();
        let mut case = Case::new("report");
        for (name, chunk) in FILES.into_iter().zip(&mut rest) {
            case = case.bytes(name, chunk);
        }
        if let Some(name) = rest.next().and_then(|chunk| str::from_utf8(chunk).ok()) {
            let name = format!("x/{name}");
            if name.parse::<Path>().is_ok() && name.split('/').all(|part| part.len() < 200) {
                case = case.bytes(&name, b"[gone](gone.md)");
            }
        }
        let host = case.plan().host();
        let Ok(tree) = Folder::new(case.root()).read(Scan::new(case.plan().limits)) else { return Self::default() };
        match Build::new(host).run(&tree, &mut Cache::default()) {
            Ok(built) => {
                for (name, chunk) in FILES.into_iter().zip(chunks) {
                    Self::held_back(name, chunk, &built.report);
                }
                Self { files: Self::drawn(&built.report, &tree), stopped: None }
            }
            Err(failure) => {
                for width in WIDTHS {
                    said(&Failure::of(&failure).drawn(&Screen::new(false, width)));
                    let _ = Failure::of(&failure).drawn(&Screen::new(true, width));
                }
                let drawn = Failure::of(&failure).drawn(&Screen::new(false, 200));
                let stopped = drawn.lines().next().map(str::to_owned);
                Self { files: Vec::new(), stopped }
            }
        }
    }

    /// A page that says it is a draft where ink reads that, whatever an old editor put around it, is not published.
    fn held_back(name: &str, chunk: &[u8], report: &Report) {
        let Ok(text) = str::from_utf8(chunk) else { return };
        let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n").replace('\r', "\n");
        let says = ["---\ndraft: true\n---\n", "+++\ndraft = true\n+++\n"];
        let page = name.parse::<Path>().is_ok_and(|path| path.extension().as_deref() == Some("md"));
        if page && says.iter().any(|says| text.starts_with(says)) {
            let file = report.files().iter().find(|file| file.name.as_str() == name);
            let published = file.is_some_and(|file| matches!(file.fate, Fate::Published(..)));
            assert!(!published, "{name} is a draft and was published");
        }
    }

    fn drawn(report: &Report, tree: &Tree) -> Vec<File> {
        // As `ink check` hands it to the listing.
        let text = |path: &Path| tree.get(path).and_then(|blob| blob.text().ok());
        let listing = Listing { report, site: None, rows: Shown::All, text };
        for width in WIDTHS {
            said(&listing.draw(&Screen::new(false, width)));
            let _ = listing.draw(&Screen::new(true, width));
        }
        for line in Line::of(report) {
            let _ = serde_json::to_string(&line).unwrap();
        }
        let files = report.files().iter().map(|file| {
            let text = file.name.as_str().parse().ok().and_then(|path| text(&path));
            let notes = file.diagnostics.iter().map(|note| {
                let words = text.as_deref().and_then(|text| {
                    let span = note.span(text)?;
                    let words = text.get(span.clone());
                    assert!(words.is_some(), "{}: {span:?} cuts a letter", file.name);
                    words.map(str::to_owned)
                });
                Note { code: note.code(), line: note.line, words }
            });
            File { name: file.name.as_str().to_owned(), fate: file.fate.clone(), notes: notes.collect() }
        });
        files.collect()
    }
}

fn said(shown: &str) {
    plain(&shown.replace('\n', " "));
}
