//! A folder of which only some is left, as after a restore by hand.

use camino::Utf8PathBuf;

use super::{Layout, TWO, number};

#[test]
fn what_is_left_of_a_folder_is_not_called_new() {
    for left in ["host_key", "secret", "keys", "labels", "invites", "names", "blocked", "writers"] {
        let temp = tempfile::tempdir().unwrap();
        let root = Utf8PathBuf::from_path_buf(temp.path().join("ink")).unwrap();
        std::fs::create_dir_all(&root).unwrap();
        if ["host_key", "secret"].contains(&left) {
            std::fs::write(root.join(left), "{}").unwrap();
        } else {
            std::fs::create_dir(root.join(left)).unwrap();
        }
        std::fs::write(root.join("list"), "wren\n").unwrap();
        let layout = Layout::new(root);
        TWO.bring(&layout).unwrap();
        assert!(
            !layout.root().join("list").exists(),
            "{left}: stamped {} with what is of layout 1 in it",
            number(&layout)
        );
    }
}
