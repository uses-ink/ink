mod cased;
mod lean;
mod listed;
mod longhand;
mod program;
mod scale;

use super::codes::Codes;
use super::drawn::Drawn;
use super::encoders::Encoders;
use super::index::Index;
use super::layers::Layers;
use super::length::Length;
use super::linked::Linked;
use super::names::Names;
use super::needed::Needed;
use super::orphan::Orphan;
use super::prose::Prose;
use super::tried::Tried;
use super::{Rule, all};
use crate::draw::Art;
use crate::repo::Repo;

fn places<R: Rule>(files: &[(&str, &str)]) -> Vec<String> {
    R::breaches(&Repo::of(files)).into_iter().map(|(place, _)| place).collect()
}

#[test]
fn this_repository_keeps_every_rule() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).unwrap();
    let breaches: Vec<String> = all(&Repo::read(root).unwrap()).iter().map(ToString::to_string).collect();
    assert!(breaches.is_empty(), "{}", breaches.join("\n"));
}

#[test]
fn a_long_file_is_found() {
    let (long, short) = ("x\n".repeat(201), "/// y\n".repeat(50) + &"x\n".repeat(200));
    let files = [("crates/a.rs", &*long), ("crates/b.rs", &*short), ("crates/c/src/generated/d.rs", &*long)];
    assert_eq!(places::<Length>(&files), ["crates/a.rs"]);
}

#[test]
fn a_file_no_module_names_is_found() {
    let files = [
        ("crates/a/src/lib.rs", "pub mod b;\n// mod lost;\n"),
        ("crates/a/src/b.rs", "#[cfg(test)]\nmod tests;\n"),
        ("crates/a/src/b/tests.rs", ""),
        ("crates/a/src/b/tests/deep.rs", ""),
        ("crates/a/src/lost.rs", ""),
        ("crates/a/tests/whole.rs", "#[path = \"whole/part.rs\"]\nmod part;"),
        ("crates/a/tests/whole/part.rs", ""),
        ("crates/a/tests/whole/lost.rs", ""),
    ];
    let lost = ["crates/a/src/b/tests/deep.rs", "crates/a/src/lost.rs", "crates/a/tests/whole/lost.rs"];
    assert_eq!(places::<Orphan>(&files), lost);
}

#[test]
fn a_code_no_test_sees_is_found() {
    let sees = |place: &str, text: &str| {
        let untried = places::<Tried>(&[(place, text)]).len();
        places::<Tried>(&[]).len() - untried
    };
    assert_eq!(sees("crates/harness/cases/a.case", "file a.md: ink.link.missing line 2"), 1);
    assert_eq!(sees("crates/disk/src/dir/tests.rs", "Error::Read { .. }"), 1);
    assert_eq!(sees("crates/look/src/tests.rs", "Error::Read"), 0, "of another crate");
    assert_eq!(sees("crates/disk/src/dir.rs", "disk.read"), 0, "in no test");
    assert_eq!(sees("crates/xtask/src/rule/tests.rs", "disk.read"), 0, "a test of the rule itself");
}

#[test]
fn a_crate_that_reaches_too_far_is_found() {
    let files = [
        ("crates/xtask/layers.toml", "model = []\nsite = [\"model\"]\ndisk = []\n"),
        ("crates/model/Cargo.toml", "[dependencies]\nserde = \"1\"\n[dev-dependencies]\nsite = \"0\"\n"),
        ("crates/site/Cargo.toml", "[dependencies]\nmodel.workspace = true\nink-disk = { path = \"../disk\" }\n"),
        ("crates/new/Cargo.toml", ""),
        (
            "crates/disk/Cargo.toml",
            "[target.'cfg(unix)'.dependencies]\nmodel = \"0\"\n[build-dependencies]\nsite = \"0\"\n",
        ),
    ];
    let mut found = places::<Layers>(&files);
    found.sort_unstable();
    let twice = "crates/disk/Cargo.toml";
    assert_eq!(found, [twice, twice, "crates/site/Cargo.toml", "crates/xtask/layers.toml"]);
    assert_eq!(places::<Layers>(&[("crates/xtask/layers.toml", "=")]).len(), 1);
}

#[test]
fn a_doc_no_index_names_is_found() {
    let files = [
        ("docs/README.md", "`a/`"),
        ("docs/a/README.md", "`one.md`, `fifty-two.md`"),
        ("docs/a/one.md", ""),
        ("docs/a/two.md", ""),
        ("docs/b/three.md", ""),
    ];
    assert_eq!(places::<Index>(&files), ["docs/a/README.md", "docs/b/README.md"]);
}

#[test]
fn a_name_that_says_nothing_is_found() {
    let text = "struct PageInfo { data: u8 } fn helper(base: u8) { let database = 1; } enum A { Core } mod types {}\n         impl T for A { fn data() {} } impl A { fn util() {} } #[tokio::test] async fn what_data_is() {}";
    let says: Vec<String> = Names::breaches(&Repo::of(&[("a.rs", text)])).into_iter().map(|(_, says)| says).collect();
    let names: Vec<&str> = says.iter().filter_map(|says| Some(says.split_once(':')?.0)).collect();
    assert_eq!(names, ["PageInfo", "data", "helper", "base", "Core", "types", "util"]);
}

#[test]
fn a_script_changed_without_drawing_again_is_found() {
    let files = |script, made| [("crates/home/art/rig.js", script), ("crates/home/src/generated/page.js", made)];
    let stamp = Art::stamped(&Repo::of(&files("a", "b")));
    let drawn = |script, made, stamp: &str| {
        places::<Drawn>(&[&files(script, made)[..], &[("crates/home/src/generated/stamp.toml", stamp)]].concat()).len()
    };
    assert_eq!(drawn("a", "b", &stamp), 0);
    assert_eq!(drawn("c", "b", &stamp), 1);
    assert_eq!(drawn("a", "c", &stamp), 1, "changed by hand");
    assert_eq!(drawn("a", "b", ""), 1, "nothing was drawn yet");
}

#[test]
fn a_dash_and_an_arrow_are_found() {
    let files = [("docs/a.md", "fine\na \u{2014} b"), ("docs/b.md", "a \u{2192} b"), ("crates/c.rs", "\"\u{2192}\"")];
    assert_eq!(places::<Prose>(&files), ["docs/a.md:2", "docs/b.md:1"]);
}

#[test]
fn a_code_missing_on_either_side_is_found() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).unwrap();
    let table = Repo::read(root).unwrap().text("docs/reference/codes.md").replace("| `disk.read` |", "| `site.gone` |");
    let breaches = Codes::breaches(&Repo::of(&[("docs/reference/codes.md", &table)]));
    let says: Vec<&str> = breaches.iter().map(|(_, says)| says.as_str()).collect();
    assert_eq!(says, ["disk.read is missing", "no error has the code site.gone"]);
}

#[test]
fn a_changed_encoder_is_found() {
    let lock = "[[package]]\nname = \"ravif\"\nversion = \"0.0.1\"\n";
    assert_eq!(places::<Encoders>(&[("Cargo.lock", lock)]).len(), 6);
    assert_eq!(places::<Encoders>(&[]).len(), 1, "a lock that cannot be read breaks the rule");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).unwrap();
    let lock = std::fs::read_to_string(root.join("Cargo.lock")).unwrap();
    let inside =
        lock.replacen("name = \"avif-serialize\"\nversion = \"", "name = \"avif-serialize\"\nversion = \"9", 1);
    assert_ne!(inside, lock);
    assert_eq!(places::<Encoders>(&[("Cargo.lock", &inside)]).len(), 1, "a crate the encoder is built on");
}

#[test]
fn a_link_that_leads_nowhere_is_found() {
    let files = [
        ("README.md", "[a](docs/a.md#top) [out](https://uses.ink) [here](#here)\n\n[lost](docs/lost.md)"),
        ("docs/a.md", "[up](../README.md) ![](gone.png) [too far](../../x.md)\n\n```\n[code](no.md)\n```\n"),
        ("crates/a/b.md", "[of a site](/elsewhere/)"),
    ];
    assert_eq!(places::<Linked>(&files), ["README.md:3", "docs/a.md:1", "docs/a.md:1"]);
}

#[test]
fn a_job_nobody_waits_for_is_found() {
    let says = |text: &str| Needed::breaches(&Repo::of(&[(Needed::WORKFLOW, text)])).len();
    assert_eq!(says("jobs: {test: {}, lint: {}, passed: {if: always(), needs: [test, lint]}}"), 0);
    assert_eq!(says("jobs: {test: {}, lint: {}, passed: {if: always(), needs: [test]}}"), 1);
    assert_eq!(says("jobs: {test: {}, passed: {needs: [test]}}"), 1);
    assert_eq!(says("jobs: {test: {}}"), 1);
}
