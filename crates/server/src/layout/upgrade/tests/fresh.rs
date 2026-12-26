//! A folder of which only some is left, as after a restore by hand.

use camino::Utf8PathBuf;

use super::{Error, Layout, TWO, all};

#[test]
fn what_is_left_of_a_folder_is_not_called_new_and_its_number_is_not_guessed() {
    for left in ["host_key", "secret", "keys", "labels", "invites", "names", "blocked", "writers"] {
        let temp = tempfile::tempdir().unwrap();
        let root = Utf8PathBuf::from_path_buf(temp.path().join("ink")).unwrap();
        std::fs::create_dir_all(root.join(left)).unwrap();
        std::fs::write(root.join("list"), "wren\n").unwrap();
        let layout = Layout::new(&root);
        let lost = Error::Illegible { path: root.join("layout") };
        assert_eq!(*TWO.bring(&layout).unwrap_err(), lost, "{left}");
        assert_eq!(*TWO.settled(&layout).unwrap_err(), lost, "{left}");
        assert_eq!(all(&root).into_keys().collect::<Vec<_>>(), ["list"], "{left}");
    }
}
