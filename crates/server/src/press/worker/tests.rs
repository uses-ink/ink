use std::num::NonZeroUsize;
use std::time::Duration;

use disk::Room;
use model::Confine;
use site::{Limits, Shrink};

use super::Worker;

/// The rest of what a writer may have is the server's settings, which their own test holds to `Limits::HOSTED`.
#[test]
fn a_picture_has_the_memory_ink_check_gives_one() {
    let worker = Worker {
        program: "ink".into(),
        memory: 1 << 30,
        time: Duration::ZERO,
        pictures: Duration::ZERO,
        threads: NonZeroUsize::MIN,
        shrinks: NonZeroUsize::MIN,
        output: 0,
        search: 1 << 20,
        cache: 0,
        report: 0,
        confine: Confine::None,
        cards: false,
        remember: 0,
        clock: || jiff::Timestamp::UNIX_EPOCH,
    };
    let room =
        Room { files: 1, file_bytes: Limits::HOSTED.file_bytes, total_bytes: 1, changes: NonZeroUsize::MIN, spare: 0 };
    assert_eq!(worker.picture(room), Shrink::hosted().memory);
}
