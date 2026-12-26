//! An undo while the folder is being built.

use std::io::Write as _;
use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::host::Host;
use crate::soon::soon;
use crate::town::{Done, Town};

/// Puts a script in the place of `ink` that holds an order back while there is a `gate` beside it, once the builder has
/// confined itself: one that does so after an undo builds what the undo left, and is not in its way. One that reads `die`
/// there never gets its order. It writes down the lease of each one that starts.
pub fn gated(host: &mut Host) -> (tempfile::TempDir, PathBuf) {
    let temp = tempfile::tempdir().unwrap();
    let script = temp.path().join("ink");
    let (ink, at) = (&host.worker.program, temp.path().display());
    let text = format!(
        "#!/bin/sh\nfor word; do case $last in --memory) echo \"$word\" >> '{at}/said';; esac; last=$word; done\n\
         [ \"$1\" = press ] || exec '{ink}' \"$@\"\n\
         filters() {{ grep Seccomp_filters /proc/$$/status; }}; own=$(filters); \
         in='{at}/in'.$$; mkfifo \"$in\"; exec 3<&0\n\
         {{ while IFS= read -r line; do g=$(ls '{at}'/gate* 2>/dev/null | head -n1); \
         if [ -n \"$g\" ]; then while [ \"$(filters)\" = \"$own\" ]; do sleep 0.01; done; \
         exec 9<\"$g\"; rm \"$g\"; [ \"$(cat <&9)\" = die ] && break; exec 9<&-; fi; \
         printf '%s\\n' \"$line\"; done; }} <&3 >\"$in\" 2>/dev/null 3<&- &\n\
         exec '{ink}' \"$@\" <\"$in\" 3<&-\n"
    );
    std::fs::write(&script, text).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o700)).unwrap();
    host.worker.program = script.to_str().unwrap().into();
    let said = temp.path().join("said");
    (temp, said)
}

/// What becomes of a builder that waits with its order.
#[derive(Clone, Copy, PartialEq)]
enum Held {
    /// It dies.
    Dies,
    /// A change is taken back, and it goes on.
    Undone,
    /// A change is taken back, and it waits until it has taken too long.
    Late,
}

/// What became of one change and the undos under it.
struct Went {
    town: Town,
    sent: Done,
    /// The leases of all builders.
    leases: Vec<u64>,
    most: u64,
    /// What each undo was told.
    undone: Vec<String>,
}

/// Sends a third version of a post, and does this to one builder after the other.
fn sent(builders: &[Held], time: Duration) -> Went {
    then(&["hi.md"], builders, time)
}

/// The same with another change after two versions of the post, and a file beside it.
fn then(change: &[&str], builders: &[Held], time: Duration) -> Went {
    let (mut kept, mut most) = (None, 0);
    let town = Town::with(|host| {
        (most, host.worker.time) = (host.worker.memory, time);
        kept = Some(gated(host));
    });
    let (temp, said) = kept.unwrap();
    assert!(town.ssh("wren", &["hi.md"], b"One.\n").ok());
    assert!(town.ssh("wren", &["hi.md"], b"Two.\n").ok());
    assert!(town.ssh("wren", &["old.md"], b"Old.\n").ok());
    let gates: Vec<PathBuf> = (1..=builders.len()).map(|at| temp.path().join(format!("gate{at}"))).collect();
    for gate in &gates {
        assert!(std::process::Command::new("mkfifo").arg(gate).status().unwrap().success());
    }
    let folder = town.temp.path().join("ink/writers/wren/folder");
    let which = |folder: &Path| std::fs::metadata(folder).map(|there| there.ino()).ok();
    let (sent, undone) = std::thread::scope(|scope| {
        let mut third = Some(scope.spawn(|| town.ssh("wren", change, b"Three.\n")));
        let (mut done, mut undos) = (None, Vec::new());
        for (gate, does) in gates.iter().zip(builders) {
            // Opens once a builder waits with the order in hand.
            let mut held = std::fs::File::create(gate).unwrap();
            if *does == Held::Dies {
                held.write_all(b"die").unwrap();
                continue;
            }
            let before = which(&folder);
            undos.push(scope.spawn(|| town.ssh("wren", &["undo"], b"")));
            soon("nothing was undone", || which(&folder).is_some_and(|now| Some(now) != before));
            if *does == Held::Late {
                done = third.take().map(|third| third.join().unwrap());
            }
            drop(held);
        }
        let done = done.or_else(|| third.map(|third| third.join().unwrap()));
        let undone = undos.into_iter().map(|undo| {
            let undo = undo.join().unwrap();
            assert!(undo.ok(), "{}", undo.err);
            undo.err
        });
        (done.unwrap(), undone.collect())
    });
    let leases =
        std::fs::read_to_string(said).unwrap().lines().map(|line| line.parse::<model::Size>().unwrap().0).collect();
    Went { town, sent, leases, most, undone }
}

/// Long enough for any build here.
const AMPLE: Duration = Duration::from_secs(60);

#[test]
fn an_undo_while_a_folder_is_read_is_no_failure() {
    let Went { town, sent, leases, most, .. } = sent(&[Held::Undone], AMPLE);
    assert!(sent.ok(), "{}", sent.err);
    assert!(town.page("wren", "/hi/").contains("Two."));
    // One that is taken for failed is tried again with all there is.
    assert!(leases.len() > 1 && leases.iter().all(|lease| *lease < most), "{leases:?}");
}

#[test]
fn an_undo_while_the_second_try_reads_is_no_failure() {
    let Went { town, sent, .. } = sent(&[Held::Dies, Held::Undone], AMPLE);
    assert!(sent.ok(), "{}", sent.err);
    assert!(town.page("wren", "/hi/").contains("Two."));
}

#[test]
fn one_that_took_too_long_is_not_begun_again_for_an_undo() {
    let Went { sent, .. } = sent(&[Held::Late], Duration::from_secs(2));
    assert!(!sent.ok() && sent.err.contains("took more than"), "{}", sent.err);
}

#[test]
fn whoever_undoes_over_and_over_holds_no_build_for_good() {
    let Went { town, sent, .. } = sent(&[Held::Undone; 3], AMPLE);
    assert!(!sent.ok() && sent.err.contains("undone over and over"), "{}", sent.err);
    // The third undo left the second version in place, and its own build put that on the site.
    assert!(town.page("wren", "/hi/").contains("Two."));
}

#[test]
fn an_undo_of_one_who_is_gone_before_the_answer_is_on_the_site() {
    let town = Town::new();
    assert!(town.ssh("wren", &["hi.md"], b"One.\n").ok());
    assert!(town.ssh("wren", &["hi.md"], b"Two.\n").ok());
    // The undo waits for the folder until the one who asked for it has gone.
    let held = std::fs::File::open(town.temp.path().join("ink/writers/wren")).unwrap();
    held.lock().unwrap();
    let mut client = town.client("ssh", "wren");
    client.args(["127.0.0.1", "undo"]).stdin(std::process::Stdio::null());
    let mut client = client.stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().unwrap();
    std::thread::sleep(Duration::from_millis(500));
    client.kill().unwrap();
    client.wait().unwrap();
    std::thread::sleep(Duration::from_millis(200));
    drop(held);
    let start = tokio::time::Instant::now();
    while !town.page("wren", "/hi/").contains("One.") {
        assert!(start.elapsed() < Duration::from_secs(3), "what was taken back is on the site still");
        std::thread::yield_now();
    }
}

#[test]
fn what_a_build_that_gave_way_had_to_say_of_a_deletion_is_said_by_the_next() {
    let Went { sent, undone, .. } = then(&["rm", "old.md"], &[Held::Undone; 3], AMPLE);
    assert!(sent.err.contains("undone over and over"), "{}", sent.err);
    assert!(undone.iter().any(|said| said.contains("brings back what is gone")), "{undone:?}");
}
