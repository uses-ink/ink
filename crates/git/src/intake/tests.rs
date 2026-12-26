use std::num::NonZeroUsize;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use camino::Utf8PathBuf;
use disk::{Inbox, Places, Room};
use gix_hash::ObjectId;
use tokio::process::Command;

use super::{Intake, Limits};
use crate::error::{Error, Refusal};
use crate::push::Change;
use crate::repo::{MAIN, Repo};
use crate::step::Step;

#[tokio::test(flavor = "multi_thread")]
async fn one_who_is_out_by_the_end_of_a_build_moves_no_branch() {
    let temp = tempfile::tempdir().unwrap();
    let at = |name: &str| Utf8PathBuf::from_path_buf(temp.path().join(name)).unwrap();
    let room = Room { files: 9, file_bytes: 9, total_bytes: 99, changes: NonZeroUsize::MIN, spare: 0 };
    let inbox = Inbox::open(Places::under(&at("folder")), room).unwrap();
    let wait = Duration::from_secs(9);
    let new = ObjectId::from_hex(&[b'1'; 40]).unwrap();
    for may in [false, true] {
        let may = Arc::new(AtomicBool::new(may));
        let asked = Arc::clone(&may);
        let theirs = Arc::new(inbox.only(move || asked.load(Ordering::Relaxed)));
        let limits = Limits { bytes: 99, said: 99, notes: 9, wait, whole: wait };
        let mut intake =
            Intake::new(Repo::open(&at("repo"), &at("in")).unwrap(), theirs, limits, tokio::io::empty(), Vec::new());
        intake.next = Some(new);
        intake.each = vec![(Change { name: MAIN.try_into().unwrap(), old: None, new: Some(new) }, None)];
        let may = may.load(Ordering::Relaxed);
        assert_eq!(intake.end(true).await.unwrap(), may);
        assert_eq!(Repo::open(&at("repo"), &at("in")).unwrap().tip(MAIN).unwrap(), may.then_some(new));
    }
}

/// They may be two disks, and only one is what builds and pushes leave things on.
#[tokio::test(flavor = "multi_thread")]
async fn it_is_told_whether_packs_or_what_writers_sent_had_no_room() {
    let temp = tempfile::tempdir().unwrap();
    let at = |name: &str| Utf8PathBuf::from_path_buf(temp.path().join(name)).unwrap();
    let mut said = Vec::new();
    Step::Refused { why: Refusal::Short, from: None }.write(&mut said, b"").unwrap();
    std::fs::write(at("said"), said).unwrap();
    let new = ObjectId::from_hex(&[b'1'; 40]).unwrap();
    let wait = Duration::from_secs(9);
    for (spare, program, words) in [(u64::MAX, "sleep", "9".into()), (0, "cat", at("said"))] {
        let room = Room { files: 9, file_bytes: 9, total_bytes: 99, changes: NonZeroUsize::MIN, spare };
        let inbox = Arc::new(Inbox::open(Places::under(&at("folder")), room).unwrap());
        let limits = Limits { bytes: 99, said: 99, notes: 9, wait, whole: wait };
        let repo = Repo::open(&at("repo"), &at("in")).unwrap();
        let mut intake = Intake::new(repo, inbox, limits, &b"a pack"[..], Vec::new());
        let unpack = |_: &Repo, _, _| {
            let mut command = Command::new(program);
            command.arg(words);
            command
        };
        let error = intake.update(new, unpack, std::future::ready(())).await.unwrap_err();
        assert_eq!(*error, Error::Refused(Refusal::Short));
        assert_eq!(intake.short(), spare == 0);
    }
}
