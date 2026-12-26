#![no_main]
//! Any files of a folder of Hugo, Jekyll or Obsidian: they are carried over, no larger than they can be, to names
//! inside the folder and with front matter that reads again.

#![expect(clippy::indexing_slicing, reason = "a target: a panic is what it finds")]

use import::{Carried, Engine};
use libfuzzer_sys::arbitrary::{self, Arbitrary};
use libfuzzer_sys::fuzz_target;
use site::{Cut, Fence, Limits, Scan};
use strum::VariantArray as _;

#[derive(Debug, Arbitrary)]
enum Name<'a> {
    Known(u8),
    Any(&'a str),
}

/// Where files of these programs stand.
const NAMES: [&str; 16] = [
    "hugo.toml",
    "_config.yml",
    ".obsidian/app.json",
    "content/posts/a.md",
    "content/posts/b/index.md",
    "content/_index.md",
    "content/about.fr.md",
    "static/pic.png",
    "_posts/2026-01-02-a.md",
    "_drafts/b.md",
    "notes/_posts/2026-03-04-c.markdown",
    "index.md",
    "Daily/A note.md",
    "b.md",
    "pic.png",
    "config/_default/languages.toml",
];

fuzz_target!(|folder: (u8, Vec<(Name<'_>, &str)>)| {
    let (engine, files) = folder;
    let engine = Engine::VARIANTS[usize::from(engine) % Engine::VARIANTS.len()];
    let mut scan = Scan::new(Limits::NONE);
    let mut sent = 0;
    for (name, text) in files.iter().take(12) {
        let name = match name {
            Name::Known(at) => NAMES[usize::from(*at) % NAMES.len()],
            Name::Any(name) => name,
        };
        sent += name.len() + text.len();
        // One that is taken, or no name at all, is not in the folder.
        let _ = scan.file(name, text.as_bytes().to_vec());
    }
    let tree = scan.finish();
    let _ = Engine::of(&tree);
    let carried = Carried::from(engine, &tree);
    let made: usize = carried.files.values().map(|bytes| bytes.len()).sum();
    // Each link may grow to the longest name there is, and there are few names here.
    assert!(made <= 64 * sent + 4096, "{sent} bytes became {made}");
    for (path, bytes) in &carried.files {
        assert_eq!(path.as_str().parse().ok().as_ref(), Some(path));
        let Ok(text) = str::from_utf8(bytes) else { continue };
        // What could not be read is left as it was; all else reads, and no words of the text are taken for settings.
        if !carried.unread.is_empty() || path.extension().as_deref() != Some("md") {
            continue;
        }
        if let Some(Ok(Cut { fence, inside, .. })) = Cut::of(text) {
            let read = match fence {
                Fence::Toml => toml::from_str::<toml::Table>(inside).is_ok(),
                Fence::Yaml => inside.trim().is_empty() || serde_saphyr::from_str::<toml::Table>(inside).is_ok(),
            };
            assert!(read, "{path} has front matter that does not read: {text:?}");
        }
    }
});
