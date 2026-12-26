//! What `status` says of the server and who is on it.

use ink_server::{Full, Layout};

use super::said;
use crate::KEY;

#[test]
fn status_counts_writers_and_says_the_server_is_not_running() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::create_dir(folder.path().join("ink")).unwrap();
    std::fs::write(folder.path().join("wren.pub"), KEY).unwrap();
    assert!(said(&folder, &["keys", "add", "wren", "wren.pub"]).1);
    assert!(said(&folder, &["invites", "add"]).1);
    let (status, ended) = said(&folder, &["status", "--json", "--backup.mark=no"]);
    assert!(ended, "{status}");
    let status: serde_json::Value = serde_json::from_str(&status).unwrap();
    assert_eq!(status["running"], false);
    assert_eq!(status["writers"], serde_json::json!({ "here": 1, "gone": 0, "invites": 1, "unread": 0 }));
    assert_eq!(status["backup"], serde_json::json!({ "at": null, "old": true }));
    assert!(said(&folder, &["status"]).0.contains("1 here, 0 gone, 1 invites open"));
}

#[test]
fn status_says_when_there_was_no_room_for_readers() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::create_dir(folder.path().join("ink")).unwrap();
    assert!(said(&folder, &["status"]).0.contains("always had room"));
    let layout = Layout::new(camino::Utf8Path::from_path(folder.path()).unwrap().join("ink"));
    std::fs::create_dir_all(layout.scratch()).unwrap();
    layout.publish_full(&Full { at: jiff::Timestamp::UNIX_EPOCH, all: 1000, one: 998 }).unwrap();
    let said = said(&folder, &["status"]).0;
    assert!(said.contains("last too many 1970-01-01 00:00 UTC: 1000 at once, 998 of them from one address"), "{said}");
}
