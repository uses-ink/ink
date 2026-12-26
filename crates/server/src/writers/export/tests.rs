use std::collections::BTreeMap;
use std::io::Read as _;

use camino::Utf8PathBuf;
use model::Handle;
use russh::keys::PublicKey;
use strum::VariantArray as _;

use crate::error::Error;
use crate::keys::Account;
use crate::layout::{Layout, Own};
use crate::writers::Writers;

const KEY: &str = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIIqI4910CfGV/VLbLTy6XXLKZwm/HZQSG/N0iAG0D29c";

struct Here {
    _temp: tempfile::TempDir,
    layout: Layout,
    writers: Writers,
    wren: Handle,
}

fn here() -> Here {
    let temp = tempfile::tempdir().unwrap();
    let layout = Layout::new(Utf8PathBuf::from_path_buf(temp.path().join("ink")).unwrap());
    let writers = Writers::new(layout.clone());
    let wren: Handle = "wren".parse().unwrap();
    let key = PublicKey::from_openssh(KEY).unwrap();
    writers.admit(&Account { handle: wren.clone(), key }).unwrap();
    for (path, text) in [(layout.folder(&wren), "hi.md"), (layout.repo(&wren), "HEAD")] {
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(path.join(text), text).unwrap();
    }
    Here { _temp: temp, layout, writers, wren }
}

/// The files of the tar, by path, a link as what it points to.
fn unpacked(tar: &[u8]) -> BTreeMap<String, String> {
    let mut all = BTreeMap::new();
    for entry in tar::Archive::new(tar).entries().unwrap() {
        let mut entry = entry.unwrap();
        let path = entry.path().unwrap().display().to_string();
        let mut text = String::new();
        entry.read_to_string(&mut text).unwrap();
        if let Some(link) = entry.link_name().unwrap() {
            text = format!("-> {}", link.display());
        }
        if !entry.header().entry_type().is_dir() {
            all.insert(path, text);
        }
    }
    all
}

fn export(here: &Here) -> BTreeMap<String, String> {
    let mut tar = Vec::new();
    let mut export = here.writers.export(&here.wren).unwrap();
    export.write(&mut tar).unwrap();
    export.end().unwrap();
    unpacked(&tar)
}

#[test]
fn it_has_what_they_sent_and_pushed_what_is_known_of_them_and_their_keys() {
    let here = here();
    let all = export(&here);
    let names: Vec<_> = all.keys().map(String::as_str).collect();
    assert_eq!(names, ["wren/README", "wren/folder/hi.md", "wren/keys", "wren/repo/HEAD", "wren/who"]);
    assert_eq!(all["wren/folder/hi.md"], "hi.md");
    assert!(all["wren/keys"].starts_with(KEY), "{}", all["wren/keys"]);
}

#[test]
fn a_closed_writer_one_without_a_key_and_one_who_left_can_be_had_and_one_who_never_was_cannot() {
    let here = here();
    here.writers.close(&here.wren).unwrap();
    assert!(export(&here).contains_key("wren/folder/hi.md"));
    here.writers.part(&PublicKey::from_openssh(KEY).unwrap()).map(drop).unwrap();
    let all = export(&here);
    assert!(all.contains_key("wren/folder/hi.md") && !all.contains_key("wren/keys"), "{all:?}");
    here.writers.delete(&here.wren).unwrap();
    assert_eq!(export(&here).keys().collect::<Vec<_>>(), ["wren/README", "wren/who"]);
    let robin: Handle = "robin".parse().unwrap();
    let refused = here.writers.export(&robin).map(drop).unwrap_err();
    assert_eq!(*refused, Error::Nobody { handle: robin });
}

#[test]
fn nobody_waits_while_it_is_written_and_what_goes_meanwhile_is_in_it() {
    let here = here();
    let mut export = here.writers.export(&here.wren).unwrap();
    // The writer's lock is free: each of these would wait for good otherwise.
    here.writers.close(&here.wren).unwrap();
    here.writers.delete(&here.wren).unwrap();
    here.layout.clear().unwrap();
    let mut tar = Vec::new();
    export.write(&mut tar).unwrap();
    export.end().unwrap();
    assert_eq!(unpacked(&tar)["wren/folder/hi.md"], "hi.md");
    assert_eq!(here.layout.scratch().read_dir_utf8().unwrap().filter(left).count(), 0);
}

/// A folder of the kind a snapshot is.
fn left(one: &std::io::Result<camino::Utf8DirEntry>) -> bool {
    let one = one.as_ref().unwrap();
    disk::whole::half(one.file_name()) && one.path().is_dir()
}

#[test]
fn no_link_is_followed() {
    let here = here();
    let secret = here.layout.secret();
    std::fs::write(&secret, "the secret of drafts").unwrap();
    std::os::unix::fs::symlink(&secret, here.layout.folder(&here.wren).join("out")).unwrap();
    assert_eq!(export(&here)["wren/folder/out"], format!("-> {secret}"));
    std::fs::remove_dir_all(here.layout.repo(&here.wren)).unwrap();
    std::os::unix::fs::symlink(here.layout.keys(), here.layout.repo(&here.wren)).unwrap();
    let refused = here.writers.export(&here.wren).map(drop).unwrap_err();
    assert_eq!(*refused, Error::Stray { path: here.layout.repo(&here.wren) });
}

/// What takes this many bytes and no more.
struct Full(usize);

impl std::io::Write for Full {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let taken = bytes.len().min(self.0);
        self.0 -= taken;
        if taken == 0 && !bytes.is_empty() {
            return Err(std::io::ErrorKind::StorageFull.into());
        }
        Ok(taken)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn one_that_stops_halfway_fails() {
    let here = here();
    let stopped = here.writers.export(&here.wren).unwrap().write(Full(1000)).unwrap_err();
    assert_eq!(*stopped, Error::Reply);
}

#[test]
fn a_key_file_nobody_can_tell_the_owner_of_takes_nothing_from_the_export() {
    let here = here();
    std::fs::write(here.layout.keys().join("0".repeat(64)), "no JSON").unwrap();
    assert!(export(&here).contains_key("wren/folder/hi.md"));
}

#[test]
fn what_is_theirs_and_cannot_be_read_makes_it_fail_with_the_rest_written() {
    let here = here();
    let key = here.layout.keys().read_dir_utf8().unwrap().next().unwrap().unwrap();
    std::fs::create_dir_all(here.layout.labels()).unwrap();
    std::fs::write(here.layout.labels().join(key.file_name()), "no JSON").unwrap();
    let mut tar = Vec::new();
    let mut export = here.writers.export(&here.wren).unwrap();
    export.write(&mut tar).unwrap();
    let failed = export.end().unwrap_err();
    assert!(matches!(*failed, Error::Illegible { .. }), "{failed}");
    assert!(unpacked(&tar).contains_key("wren/folder/hi.md"));
}

#[test]
fn the_readme_names_all_that_can_be_beside_it() {
    let readme = include_str!("README");
    for own in Own::VARIANTS.iter().map(AsRef::as_ref).chain([super::Export::KEYS]) {
        assert!(
            readme
                .lines()
                .any(|line| line.split_whitespace().next().is_some_and(|word| word.trim_end_matches('/') == own)),
            "{own}"
        );
    }
}
