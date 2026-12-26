use std::collections::BTreeMap;

use super::{Entry, Kind};

/// Sorts a list as rsync does, since both sides name files by their place in it, and marks what is there twice.
///
/// Since protocol 29 the files of a folder come before the folders in it, and a folder is compared as if its name
/// ended in a slash.
pub fn sort(list: &mut [Entry], version: i32) {
    if version < 29 {
        list.sort_by(|a, b| a.name.cmp(&b.name));
    } else {
        list.sort_by_cached_key(key);
    }
    let mut seen: BTreeMap<Vec<u8>, usize> = BTreeMap::new();
    for at in 0..list.len() {
        let Some((before, [entry, ..])) = list.split_at_mut_checked(at) else { continue };
        let Some(first) = seen.get(&entry.name).and_then(|first| before.get_mut(*first)) else {
            seen.insert(entry.name.clone(), at);
            continue;
        };
        // A folder stays over anything else, and otherwise the first.
        if entry.kind == Kind::Folder && first.kind != Kind::Folder {
            first.twice = true;
            seen.insert(entry.name.clone(), at);
        } else {
            first.whole |= entry.whole;
            entry.twice = true;
        }
    }
}

/// What an entry is compared by: each part of its name, and before that whether it is a folder.
fn key(entry: &Entry) -> Vec<(bool, Vec<u8>)> {
    if entry.is_top() {
        return Vec::new();
    }
    let folder = |part: &[u8]| (true, [part, b"/"].concat());
    let mut parts: Vec<_> = entry.name.split(|byte| *byte == b'/').map(folder).collect();
    if entry.kind != Kind::Folder
        && let Some((is_folder, name)) = parts.last_mut()
    {
        *is_folder = false;
        name.pop();
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::{Entry, Kind, sort};

    fn sorted(names: &[&str], version: i32) -> Vec<String> {
        let entry = |name: &&str| {
            let kind = if name.ends_with('/') || *name == "." { Kind::Folder } else { Kind::File };
            Entry { name: name.trim_end_matches('/').into(), kind, ..Entry::default() }
        };
        let mut list: Vec<Entry> = names.iter().map(entry).collect();
        sort(&mut list, version);
        list.into_iter().filter(|entry| !entry.twice).map(|entry| String::from_utf8(entry.name).unwrap()).collect()
    }

    #[test]
    fn files_come_before_the_folders_beside_them() {
        let names = ["a/", "a/z", "a/b/", "a/b/c", "a-b/", "a-b/x", "b.md", ".", "a.md"];
        assert_eq!(sorted(&names, 31), [".", "a.md", "b.md", "a-b", "a-b/x", "a", "a/z", "a/b", "a/b/c"]);
        assert_eq!(sorted(&names, 28), [".", "a", "a-b", "a-b/x", "a.md", "a/b", "a/b/c", "a/z", "b.md"]);
    }

    #[test]
    fn what_is_there_twice_counts_once() {
        assert_eq!(sorted(&["a", "b", "a", "a/"], 31), ["b", "a"]);
    }

    /// From two sources, one with all of a folder and one only on the way through it: what is not sent is deleted.
    #[test]
    fn a_folder_sent_whole_by_either_of_two_is_whole() {
        for wholes in [[true, false], [false, true]] {
            let mut list =
                wholes.map(|whole| Entry { name: b"a".into(), kind: Kind::Folder, whole, ..Entry::default() });
            sort(&mut list, 31);
            let kept: Vec<_> = list.iter().filter(|entry| !entry.twice).map(|entry| entry.whole).collect();
            assert_eq!(kept, [true]);
        }
    }
}
