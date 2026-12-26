#![no_main]
//! What an old scp sends, said by one that waits for each answer: every answer and the folder afterwards are what a
//! plain model says.

#![expect(clippy::unwrap_used, clippy::indexing_slicing, reason = "a target: a panic is what it finds")]

#[expect(dead_code, clippy::unwrap_used, reason = "a target uses what it needs of it, and may panic")]
mod within;

#[expect(dead_code, clippy::unwrap_used, reason = "a target uses what it needs of it, and may panic")]
mod plain;

use std::sync::LazyLock;

use ink_server::fuzz;
use libfuzzer_sys::arbitrary::{self, Arbitrary};
use libfuzzer_sys::fuzz_target;
use model::Place;
use plain::Plain;
use tokio::io::{AsyncBufReadExt as _, AsyncReadExt as _, AsyncWriteExt as _, BufReader};
use tokio::runtime::{Builder, Runtime};
use within::{ROOM, Within};

static RUNTIME: LazyLock<Runtime> =
    LazyLock::new(|| Builder::new_multi_thread().worker_threads(1).enable_all().build().unwrap());

/// How scp may be run here, where that puts things, and whether it must be a folder.
const WORDS: [(&[&str], &str, bool); 6] = [
    (&["-t", "."], "", false),
    (&["-r", "-t", "/"], "", true),
    (&["-d", "-t", "d"], "d", true),
    (&["-t", "a.md"], "a.md", false),
    (&["-rt", "~/a/b/"], "a/b", true),
    (&["-t", "old.md"], "old.md", false),
];

const NAMES: [&str; 10] = ["a.md", "b.md", "old.md", "d", "x.md", "e", ".", "..", "a\\b", ""];

#[derive(Debug, Arbitrary)]
enum Item {
    File {
        name: u8,
        length: u16,
        byte: u8,
        /// Whether the sender says at the end that it could not read all of it.
        broke: bool,
    },
    Folder(u8),
    End,
    Times,
    Skipped,
    /// The connection goes in the middle of a file.
    Cut(u8, u16),
}

fn name(at: u8) -> &'static str {
    NAMES[usize::from(at) % NAMES.len()]
}

fn text(place: &Place) -> &str {
    match place {
        Place::Root => "",
        Place::At(path) => path.as_str(),
    }
}

fuzz_target!(|session: (u8, Vec<Item>)| {
    let (how, items) = session;
    let (words, to, mut folder) = WORDS[usize::from(how) % WORDS.len()];
    let words: Vec<String> = words.iter().map(|&word| word.to_owned()).collect();
    let target = if to.is_empty() { Place::Root } else { Place::At(to.parse().unwrap()) };
    let within = Within::new();
    let mut model = Plain::seeded(within.path("files").as_std_path());
    let inbox = within.inbox();
    let (near, far) = tokio::io::duplex(1 << 16);
    RUNTIME.block_on(async {
        let (from, mut to) = tokio::io::split(near);
        let mut from = BufReader::new(from);
        let client = async {
            'said: {
                // A zero goes on, and anything else comes with a line.
                let mut answer = async || {
                    let code = from.read_u8().await.unwrap();
                    if code != 0 {
                        let mut line = String::new();
                        from.read_line(&mut line).await.unwrap();
                        within::plain(line.trim_end_matches('\n'));
                    }
                    code
                };
                if folder && target != Place::Root && !model.folders(text(&target), ROOM) {
                    assert_eq!(answer().await, 2, "made a folder there is no way to make");
                    break 'said;
                }
                folder |= target == Place::Root || model.is_folder(text(&target));
                assert_eq!(answer().await, 0);
                let mut open: Vec<Place> = Vec::new();
                let mut skipping = 0;
                for item in items.iter().take(32) {
                    if skipping > 0 {
                        skipping += match item {
                            Item::Folder(_) => 1,
                            Item::End => -1,
                            _ => 0,
                        };
                        continue;
                    }
                    let place = |name: &str| match open.last() {
                        None if name == "." || !folder => Some(target.clone()),
                        above => above.unwrap_or(&target).inside(name).ok().map(Place::At),
                    };
                    match item {
                        Item::File { name: at, length, byte, broke } => {
                            let (called, length) = (name(*at), usize::from(*length % 1100));
                            to.write_all(format!("C0644 {length} {called}\n").as_bytes()).await.unwrap();
                            let path = place(called).filter(|place| *place != Place::Root);
                            let admitted =
                                path.as_ref().is_some_and(|path| model.admits(text(path), length as u64, ROOM));
                            // Room is judged once a file is whole, so one there is none for may still be asked for.
                            let asked = answer().await;
                            assert!(asked == 0 || !admitted, "{called} of {length}");
                            if asked != 0 {
                                continue;
                            }
                            let bytes = vec![*byte; length];
                            to.write_all(&bytes).await.unwrap();
                            if *broke {
                                to.write_all(b"\x01it went\n").await.unwrap();
                                assert_eq!(answer().await, 0);
                            } else {
                                to.write_all(&[0]).await.unwrap();
                                let kept = model.put(text(&path.unwrap()), &bytes, ROOM);
                                assert_eq!(answer().await, u8::from(!kept), "{called} of {length}");
                            }
                        }
                        Item::Folder(at) => {
                            let called = name(*at);
                            to.write_all(format!("D0755 0 {called}\n").as_bytes()).await.unwrap();
                            let path = place(called);
                            let made = path
                                .as_ref()
                                .is_some_and(|path| *path == Place::Root || model.folders(text(path), ROOM));
                            assert_eq!(answer().await, u8::from(!made), "the folder {called}");
                            match path.filter(|_| made) {
                                Some(path) => open.push(path),
                                None => skipping = 1,
                            }
                        }
                        Item::End => {
                            to.write_all(b"E\n").await.unwrap();
                            if open.pop().is_none() {
                                assert_eq!(answer().await, 2);
                                break 'said;
                            }
                            assert_eq!(answer().await, 0);
                        }
                        Item::Times => {
                            to.write_all(b"T1 0 1 0\n").await.unwrap();
                            assert_eq!(answer().await, 0);
                        }
                        Item::Skipped => to.write_all(b"\x01scp: gone\n").await.unwrap(),
                        Item::Cut(at, length) => {
                            let called = name(*at);
                            to.write_all(format!("C0644 {} {called}\nhalf", usize::from(*length % 900) + 5).as_bytes())
                                .await
                                .unwrap();
                            break 'said;
                        }
                    }
                }
            }
            to.shutdown().await.unwrap();
        };
        let (said, heard) = tokio::io::split(far);
        let (ran, ()) = tokio::join!(fuzz::scp(inbox.clone(), &words, said, heard), client);
        assert!(ran);
    });
    model.check(within.path("files").as_std_path(), &inbox);
});
