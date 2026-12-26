//! A builder that dies, and one that is kept ready for a folder that is there no more.

use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;
use std::time::Duration;

use model::Codec;

use crate::host::Host;
use crate::soon::soon;
use crate::town::Town;

/// Puts a script in the place of `ink` that answers in its place when `dies` holds of the lease it got: the site is live,
/// it says, and then it aborts, as one does that has too little memory for what is left to do.
fn dying(host: &mut Host, dies: &str) -> (tempfile::TempDir, PathBuf) {
    let temp = tempfile::tempdir().unwrap();
    let (script, said) = (temp.path().join("ink"), temp.path().join("said"));
    let (ink, to) = (&host.worker.program, said.display());
    let live = r#"{"live":{"report":"","sole":null,"files":{"files":[],"left":0},"next":null,"wants":{"first":[],"pictures":0}}}"#;
    let text = format!(
        "#!/bin/sh\nfor word; do case $last in --memory) memory=${{word%B}};; --max-memory) most=${{word%B}};; esac; last=$word; done\n\
         if [ \"$1\" = press ]; then echo \"$memory\" >> '{to}'; if {dies}; then read -r order; printf '%s\\n' '{live}'; exit 134; fi; fi\n\
         exec '{ink}' \"$@\"\n"
    );
    std::fs::write(&script, text).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o700)).unwrap();
    host.worker.program = script.to_str().unwrap().into();
    (temp, said)
}

/// Waits until a writer's site is all it is to be.
fn settled(town: &Town, who: &str) {
    soon("it is due still", || !town.due(who));
}

#[test]
fn a_builder_that_dies_once_the_site_is_live_has_it_built_again() {
    let mut kept = None;
    let town = Town::with(|host| kept = Some(dying(host, "[ \"$memory\" -lt \"$most\" ]")));
    let text = "The same words again and again. ".repeat(100);
    assert!(town.ssh("wren", &["hi.md"], text.as_bytes()).ok());
    settled(&town, "wren");
    let site = town.site("wren").unwrap();
    assert!(site.get(&"/hi/".parse().unwrap()).unwrap().copies.contains_key(&Codec::Brotli));
    drop(kept);
}

#[test]
fn one_built_again_does_not_bring_back_the_site_of_who_was_closed_meanwhile() {
    let mut kept = None;
    let server = env!("CARGO_BIN_EXE_ink-server");
    // The first dies, and the host closes the writer before the next begins.
    let dies = format!("[ ! -e \"$0.died\" ] && : > \"$0.died\" || ! '{server}' writers close wren --root . >&2");
    let mut town = Town::with(|host| {
        host.pace.stop = Duration::from_secs(30);
        kept = Some(dying(host, &dies));
    });
    assert!(town.ssh("wren", &["hi.md"], b"Hi.\n").ok());
    let wren = "wren".parse().unwrap();
    soon("they are not closed", || town.writers.closed(&wren).unwrap());
    // The site is gone before that build ends, and a server that stops has waited for it.
    town.stop.cancel();
    let stopped = town.served.take().unwrap();
    town.runtime.block_on(stopped).unwrap();
    assert!(!town.has("wren", "/hi/"), "the build that ran meanwhile put the site back");
    drop(kept);
}

#[test]
fn a_lease_that_was_too_little_is_not_given_again() {
    let mut kept = None;
    // The first alone dies, whatever it got.
    let town = Town::with(|host| kept = Some(dying(host, "[ ! -s \"$0.died\" ] && echo x > \"$0.died\"")));
    for text in ["One.\n", "Two.\n"] {
        assert!(town.ssh("wren", &["hi.md"], text.as_bytes()).ok());
        settled(&town, "wren");
    }
    let leases: Vec<u64> =
        std::fs::read_to_string(kept.unwrap().1).unwrap().lines().map(|line| line.parse().unwrap()).collect();
    assert!(leases[2] >= leases[0] + leases[0] / 2, "{leases:?}");
}

#[test]
fn what_is_kept_ready_is_not_given_the_folder_an_undo_brought_back() {
    let mut kept = None;
    let town = Town::with(|host| kept = Some(dying(host, "false")));
    for text in ["One.\n", "Two.\n"] {
        assert!(town.ssh("wren", &["hi.md"], text.as_bytes()).ok());
    }
    assert!(town.ssh("wren", &["undo"], b"").ok());
    assert!(town.page("wren", "/hi/").contains("One."));
    let said = std::fs::read_to_string(kept.unwrap().1).unwrap();
    let leases: Vec<u64> = said.lines().map(|line| line.parse().unwrap()).collect();
    // One that failed is tried again with all there is, which no first try gets.
    assert!(leases.len() == 2 && leases[1] <= leases[0], "{leases:?}");
}
