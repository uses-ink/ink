use super::{Desk, path, why};
use crate::Error;

// A mac makes no pipe through `rustix`.
#[cfg(target_os = "linux")]
#[test]
fn a_pipe_the_host_put_there_holds_up_nobody() {
    use std::num::NonZeroUsize;

    use rustix::fs::{CWD, Mode, mkfifoat};
    let desk = Desk::new();
    let mode = Mode::RUSR | Mode::WUSR;
    mkfifoat(CWD, desk.root.join("files/pipe.md").as_std_path(), mode).unwrap();
    assert_eq!(why(desk.inbox.read(&path("pipe.md"))), Error::Read { path: "pipe.md".into() });
    desk.send("a.md", "a").unwrap();
    assert!(desk.inbox.undo(NonZeroUsize::MIN).unwrap());
    assert!(desk.inbox.read(&path("pipe.md")).is_err());
    desk.send("a.md", "b").unwrap();
}

#[test]
fn a_name_longer_than_any_is_not_there_and_no_fault_of_the_disk() {
    let long = "a".repeat(9000);
    let missing = Error::Missing { path: long.as_str().into() };
    assert_eq!(why(Desk::new().inbox.read(&path(&long))), missing);
}
