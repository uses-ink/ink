//! The steps that were said, held against the commit that was packed.

use std::collections::BTreeSet;

use serde_json::Value;

use super::grammar::Made;
use super::{FILE_BYTES, FILES};

pub fn check(out: &[u8], made: &Made) {
    let (mut files, mut gone, mut left) = (Vec::new(), BTreeSet::new(), out);
    let (mut refused, mut ended) = (false, false);
    while let Some(end) = left.iter().position(|&byte| byte == b'\n') {
        let step: Value = serde_json::from_slice(&left[..end]).unwrap();
        left = &left[end + 1..];
        assert!(!ended && !refused, "a step after the last: {step}");
        if let Some(file) = step.get("file") {
            let bytes = usize::try_from(file["bytes"].as_u64().unwrap()).unwrap();
            files.push((file["name"].as_str().unwrap().to_owned(), left[..bytes].to_vec()));
            left = &left[bytes..];
        } else if let Some(one) = step.get("gone") {
            gone.insert(one["name"].as_str().unwrap().to_owned());
        }
        refused = step.get("refused").is_some();
        ended = step == "end";
    }
    assert!(left.is_empty() && (ended || refused), "cut short: {}", out.escape_ascii());
    if refused {
        assert!(files.is_empty() && gone.is_empty(), "refused after a part was said: {}", out.escape_ascii());
        assert!(!made.sound, "a right push is refused: {}", out.escape_ascii());
        return;
    }
    // A lie may go unnoticed where nothing is made of it; what is said is right all the same.
    // A commit that the grammar did not make, or made and then changed: what it holds is not known here.
    let Some(new) = &made.new else { return };
    assert!(new.entries <= FILES, "more was read than a commit may hold");
    let mut wanted = new.files.clone();
    wanted.retain(|(_, bytes)| bytes.len() as u64 <= FILE_BYTES && !lfs(bytes));
    wanted.sort();
    files.sort();
    assert!(files == wanted, "said {files:?}\nfor {wanted:?}");
    let names: BTreeSet<&str> = new.files.iter().map(|(name, _)| name.as_str()).collect();
    if made.old.is_some() && made.before.is_none() {
        return;
    }
    let old = made.before.iter().flat_map(|old| &old.files).map(|(name, _)| name.as_str());
    let missed: BTreeSet<String> = old.filter(|name| !names.contains(name)).map(str::to_owned).collect();
    assert_eq!(gone, missed);
}

/// A pointer of Git LFS, which is not kept.
fn lfs(bytes: &[u8]) -> bool {
    bytes.len() < 1024 && bytes.starts_with(b"version https://git-lfs.github.com/spec/")
}
