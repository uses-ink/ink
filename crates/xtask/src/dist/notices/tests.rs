use std::path::Path;

use super::{Notices, Part};
use crate::dist::platform::{Platform, Program};

fn holders(program: Program, platform: Platform) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).unwrap();
    Notices::of(root, root).holders(program, platform).unwrap()
}

#[test]
fn those_who_wrote_what_a_crate_only_wraps_are_named() {
    let text = holders(Program::Server, Platform::Gnu);
    for holder in ["google/brotli", "Eric Young", "aws-lc-sys "] {
        assert!(text.contains(holder), "{holder}");
    }
}

#[test]
fn a_program_names_only_what_is_in_it() {
    let text = holders(Program::Ink, Platform::Linux);
    for other in ["aws-lc", "ring ", "Eric Young"] {
        assert!(!text.contains(other), "{other}");
    }
}

#[test]
fn what_is_linked_in_beside_the_crates_is_named_for_its_platform() {
    let has = |platform, part| Notices::parts(platform).contains(&part);
    assert!(has(Platform::Linux, Part::Zig) && has(Platform::Linux, Part::Musl));
    assert!(has(Platform::GnuArm, Part::Zig) && !has(Platform::GnuArm, Part::Musl));
    assert!(!has(Platform::Mac, Part::Zig) && !has(Platform::Windows, Part::Musl));
    assert!(has(Platform::Mac, Part::Rust) && has(Platform::Windows, Part::Grammars));
}

#[test]
fn the_toolchain_brings_the_licences_of_its_library() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for file in ["licenses/Apache-2.0.txt", "COPYRIGHT-library.html"] {
        assert!(!Notices::of(root, root).rust(file).unwrap().is_empty(), "{file}");
    }
}
