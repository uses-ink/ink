use crate::share::told;
use crate::town::Town;

/// `press` confines itself to the folders it is given (`crates/cli/src/confine/tests.rs`), so these are all it reaches.
#[test]
fn a_build_is_given_the_folder_the_site_and_the_pictures_of_one_writer() {
    let mut kept = None;
    let town = Town::with(|host| kept = Some(told(host, "echo \"ran $*\"", ":")));
    town.admit("robin", "robin");
    for who in ["wren", "robin"] {
        assert!(town.ssh(who, &["hi.md"], b"Hi.\n").ok());
    }
    let said = std::fs::read_to_string(kept.unwrap().1).unwrap();
    let runs: Vec<_> = said.lines().filter(|line| line.starts_with("ran press ")).collect();
    assert_eq!(runs.len(), 2, "{said}");
    for (run, who) in runs.iter().zip(["wren", "robin"]) {
        let mut paths: Vec<_> = run.split(' ').filter(|word| word.contains('/') && !word.contains("://")).collect();
        paths.sort_unstable();
        let made = |what| format!("scratch/writers/{who}/{what}");
        assert_eq!(paths, [made("cache"), made("site"), format!("writers/{who}/folder")], "{run}");
    }
}
