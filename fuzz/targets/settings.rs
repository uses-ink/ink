#![no_main]
//! Any bytes in the settings of a site and of a section, in front matter of both kinds, and in the writer's CSS.

mod away;

use away::away;
use harness::Case;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|text: &[u8]| {
    let text = &away(text)[..];
    let fenced = |fence: &[u8]| [fence, b"\n", text, b"\n", fence, b"\nwords"].concat();
    let case = Case::new("settings").bytes("notes/_ink.toml", text).bytes("_styles.css", text);
    let case = case.bytes("notes/yaml.md", &fenced(b"---")).bytes("toml.md", &fenced(b"+++"));
    // The root settings may refuse the whole folder, so the rest is built without them first.
    let _ = case.clone().build();
    let _ = case.bytes("_ink.toml", text).settle();
});
