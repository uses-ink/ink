//! Who has a name, and what trying for one leaves.

use super::{Error, account, town};

#[test]
fn a_name_that_is_not_to_be_had_leaves_no_folder_behind() {
    let (temp, writers) = town();
    writers.admit(&account("www", 1)).unwrap_err();
    assert!(!temp.path().join("ink/writers/www").exists());
}

#[test]
fn what_someone_sent_goes_to_nobody_with_the_name_when_nothing_says_whose_it_was() {
    let (_temp, writers) = town();
    let wren: model::Handle = "wren".parse().unwrap();
    std::fs::create_dir_all(writers.layout.folder(&wren)).unwrap();
    let who = Error::Illegible { path: writers.layout.who(&wren) };
    assert_eq!(*writers.free(&wren).unwrap_err(), who);
    assert_eq!(*writers.admit(&account("wren", 1)).unwrap_err(), who);
    assert_eq!(writers.list().unwrap().bad.len(), 1);
    assert_eq!(*writers.layout.peopled().unwrap_err(), Error::Illegible { path: writers.layout.writers() });
}
