use std::time::Duration;

use super::{Save, Step, Watch};

const SETTLE: Duration = Duration::from_millis(20);

/// Waits for one change, failing rather than hanging when it never comes.
fn change(watch: &Watch) {
    watch.changes.recv_timeout(Duration::from_secs(3)).unwrap().unwrap();
}

#[test]
fn a_change_made_before_anyone_listens_is_not_missed() {
    let temp = tempfile::tempdir().unwrap();
    let watch = Watch::new(temp.path(), SETTLE).unwrap();
    std::fs::write(temp.path().join("a.md"), "# A").unwrap();
    change(&watch);
}

#[test]
fn what_was_made_for_a_build_is_no_save() {
    let temp = tempfile::tempdir().unwrap();
    let mut watch = Watch::new(temp.path(), SETTLE).unwrap();
    let made = watch.made();
    made();
    assert!(!watch.next().unwrap().saved);
    std::fs::write(temp.path().join("a.md"), "# A").unwrap();
    made();
    // One round or two, by how long the system takes to tell of the file.
    assert!(std::iter::from_fn(|| watch.next()).take(2).any(|round| round.saved));
}

// Windows lets a program make a link only with a right it mostly has not.
#[cfg(unix)]
#[test]
fn hidden_files_and_what_links_lead_to_do_not_count() {
    let (temp, other) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    std::os::unix::fs::symlink(other.path(), temp.path().join("link")).unwrap();
    let watch = Watch::new(temp.path(), SETTLE).unwrap();
    std::fs::write(other.path().join("a.md"), "# A").unwrap();
    std::fs::write(temp.path().join(".swap"), "x").unwrap();
    assert!(watch.changes.recv_timeout(SETTLE * 8).is_err());
    std::fs::write(temp.path().join("a.md"), "# A").unwrap();
    change(&watch);
}

#[test]
fn a_folder_moved_away_and_made_again_is_still_watched() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("notes");
    std::fs::create_dir(&root).unwrap();
    let mut watch = Watch::new(&root, SETTLE).unwrap();
    std::fs::rename(&root, temp.path().join("before")).unwrap();
    std::fs::create_dir(&root).unwrap();
    while Watch::identity(&root) != watch.seen {
        assert!(watch.next().unwrap().missed.is_empty());
    }
    while watch.changes.recv_timeout(SETTLE * 4).is_ok() {}
    std::fs::write(root.join("a.md"), "# A").unwrap();
    change(&watch);
}

#[test]
fn a_save_is_whole_only_once_no_file_is_missing_or_half_written() {
    let paths = |name: &str| vec![name.into()];
    let ends = |steps: Vec<Step>| {
        let mut save = Save::default();
        steps.into_iter().map(|step| save.take(step)).collect::<Vec<_>>()
    };
    let (new, open, whole, gone) = (Step::New, Step::Open, Step::Whole, Step::Gone);
    let within = vec![open(paths("a")), whole(paths("a"))];
    assert_eq!(ends(within), [false, true]);
    let beside = vec![new(paths("t")), open(paths("t")), whole(paths("t")), gone(paths("t")), whole(paths("a"))];
    assert_eq!(ends(beside).last(), Some(&true));
    let away = vec![gone(paths("a")), whole(paths("a~")), new(paths("a")), whole(paths("a"))];
    assert_eq!(ends(away), [false, false, false, true]);
    let two = vec![open(paths("a")), open(paths("b")), whole(paths("a"))];
    assert_eq!(ends(two).last(), Some(&false));
}

#[cfg(target_os = "linux")]
#[test]
fn a_file_that_is_saved_is_told_long_before_the_folder_would_be_quiet() {
    let temp = tempfile::tempdir().unwrap();
    let (file, beside) = (temp.path().join("a.md"), temp.path().join("a.new"));
    std::fs::write(&file, "# A").unwrap();
    let quiet = Duration::from_secs(60);
    let mut watch = Watch::new(temp.path(), quiet).unwrap();
    std::fs::write(&file, "# B").unwrap();
    assert!(watch.next().unwrap().missed.is_empty());
    std::fs::write(&beside, "# C").unwrap();
    std::fs::rename(&beside, &file).unwrap();
    assert!(watch.next().unwrap().missed.is_empty());
}
