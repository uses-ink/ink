//! A backup that runs while somebody goes.

use camino::Utf8Path;

use super::town::{Town, handle};
use super::trace::child;

/// A backup that took the mark just before the change has them as they were: there is a new mark after it.
#[test]
fn a_backup_in_the_middle_is_not_the_last() {
    for work in ["leave", "close", "delete"] {
        let temp = tempfile::tempdir().unwrap();
        let temp = Utf8Path::from_path(temp.path()).unwrap();
        let (town, wren) = (Town::new(&temp.join("ink")), handle("wren"));
        if work == "delete" {
            town.writers().close(&wren).unwrap();
        }
        assert!(child(town.0.root(), work, &temp.join("seen"), true, None).success());
        let seen = std::fs::read_to_string(temp.join("seen")).unwrap();
        let last = |path: &Utf8Path| {
            let to = format!("\"{path}\"");
            let lines = seen.lines().enumerate();
            lines.filter(|(_, line)| line.contains("rename") && line.contains(&to)).map(|(n, _)| n).max().unwrap()
        };
        assert!(last(&town.0.parted()) > last(&town.0.about(&wren)), "{work}: {seen}");
    }
}
