use std::num::NonZeroUsize;

use model::Place;

use super::{Ask, Denied, Numbers, Scp, Verb, Wish};
use crate::ssh::scp::Target;

#[test]
fn a_command_is_a_file_to_write_or_a_thing_not_done() {
    let pipe = |text: &str| Ask::Pipe(text.parse().unwrap());
    assert_eq!(Ask::read(b""), Ask::Status);
    assert_eq!(Ask::read(b"hi.md"), pipe("hi.md"));
    assert_eq!(Ask::read(b" /notes/my first.md "), pipe("notes/my first.md"));
    assert_eq!(Ask::read(b"../../etc/passwd"), pipe("etc/passwd"));
    assert_eq!(Ask::read(b"/rm x.md"), pipe("rm x.md"));
    assert_eq!(Ask::read(b"/LICENSE"), pipe("LICENSE"));
    assert_eq!(Ask::read(b"status"), Ask::Status);
    assert_eq!(Ask::read(b"help"), Ask::Help(None));
    assert_eq!(Ask::read(b"help delete"), Ask::Help(Some(Verb::Remove)));
    for asked in ["ls --help", "rm --help", "cat -h", "keys --help", "leave -h", "undo --help", "mv --help"] {
        let word = asked.split(' ').next().unwrap().parse().ok();
        assert_eq!(Ask::read(asked.as_bytes()), Ask::Help(word), "{asked}");
    }
    assert_eq!(Ask::read(b"ls -h"), Ask::List { place: Place::Root, long: false });
    for word in ["settings", "look", "theme", "config"] {
        assert_eq!(Ask::read(word.as_bytes()), Ask::Settings, "{word}");
    }
    let at = |path: &str| Place::At(path.parse().unwrap());
    let list = |place, long| Ask::List { place, long };
    assert_eq!(Ask::read(b"ls"), list(Place::Root, false));
    assert_eq!(Ask::read(b"ls /"), list(Place::Root, false));
    assert_eq!(Ask::read(b"ls -la"), list(Place::Root, true));
    assert_eq!(Ask::read(b"ls  my notes/"), list(at("my notes"), false));
    assert_eq!(Ask::read(b"cat hi.md"), Ask::Read("hi.md".parse().unwrap()));
    assert_eq!(Ask::read(b"rm my first.md"), Ask::Remove("my first.md".parse().unwrap()));
    assert_eq!(Ask::read(b"leave"), Ask::Leave(None));
    assert_eq!(Ask::read(b"leave wren"), Ask::Leave(Some("wren".parse().unwrap())));
    for (typed, meant) in [("lst", "ls"), ("chek", "status"), ("lst notes", "ls")] {
        let Ask::No(Denied::Unknown(guess)) = Ask::read(typed.as_bytes()) else { panic!("{typed}") };
        assert_eq!(guess.near.name(), Some(meant), "{typed}");
    }
    for bare in ["LICENSE", "scp"] {
        assert_eq!(Ask::read(bare.as_bytes()), Ask::No(Denied::Bare(bare.to_owned())));
    }
    for spaced in ["my first.md", "notes on rust.md"] {
        assert_eq!(
            Ask::read(spaced.as_bytes()),
            Ask::No(Denied::Spaced(Verb::meant(spaced.split(' ').next().unwrap()), spaced.to_owned()))
        );
    }
    for wrong in ["leave me.md", "leave of absence.md"] {
        assert_eq!(Ask::read(wrong.as_bytes()), Ask::No(Denied::Leave), "{wrong}");
    }
    let folder = |path: &str| Ask::Scp(Scp::Take(Target { place: Place::At(path.parse().unwrap()), folder: true }));
    assert_eq!(Ask::read(b"scp -r -t -- 'my notes/'"), folder("my notes"));
    assert_eq!(Ask::read(b"scp -d -t my\\ notes"), folder("my notes"));
    for push in [&b"git-receive-pack '/'"[..], b"git-receive-pack ''", b"git-receive-pack '~/'"] {
        assert_eq!(Ask::read(push), Ask::Push);
    }
    let words = |words: &[&str]| Ask::Rsync(words.iter().map(|&word| word.to_owned()).collect());
    assert_eq!(Ask::read(b"rsync --server -r . my\\ notes/"), words(&["--server", "-r", ".", "my notes/"]));
    for no in [
        &b"notes/"[..],
        b"/",
        b"a\\b.md",
        b"rm /",
        b"rm",
        b"rm -x notes",
        b"rm -",
        b"cat -n hi.md",
        b"cat",
        b"undo hi.md",
        b"mv a.md",
        b"mv a.md b.md c.md",
        b"mv 'a.md b.md",
        b"mv / b.md",
        b"cat ..",
        b"a\nb",
        b"\xff",
        b"scp -t 'a",
        b"rsync 'a",
        b"git-receive-pack '/a'",
        b"git-upload-pack '/'",
        b"git-lfs-authenticate '/' upload",
        b"git-lfs-transfer '/' upload",
    ] {
        assert!(matches!(Ask::read(no), Ask::No(_)), "{}", no.escape_ascii());
    }
}

/// Ansible waits for its program to end, and ink would wait for the file.
#[test]
fn a_program_with_flags_is_no_file() {
    for program in [
        "/bin/sh -c 'echo ~ && sleep 0'",
        "/usr/bin/python3 -u x.py",
        "/usr/bin/python3 --version",
        "/bin/bash -l",
        "/bin/tar -xf a.zip",
    ] {
        assert_eq!(Ask::read(program.as_bytes()), Ask::No(Denied::Program), "{program}");
    }
    for file in ["/notes - first.md", "/a.md", "/my first-draft.md", "/notes -v2.md", "/my -first.MD", "/a --b/c.md"] {
        assert!(matches!(Ask::read(file.as_bytes()), Ask::Pipe(_)), "{file}");
    }
}

#[test]
fn a_file_or_folder_is_moved_or_deleted_as_people_type_it() {
    let gone = |path: &str| Ask::Remove(path.parse().unwrap());
    for typed in ["rm notes", "rm notes/", "rm -rf notes", "rm -r -f notes/", "delete notes"] {
        assert_eq!(Ask::read(typed.as_bytes()), gone("notes"), "{typed}");
    }
    assert_eq!(Ask::read(b"rm /-rf"), gone("-rf"), "a slash makes any name a name");
    let moved =
        |from: &str, to: &str, inside| Ask::Move { from: from.parse().unwrap(), to: Place::typed(to).unwrap(), inside };
    assert_eq!(Ask::read(b"mv a.md b.md"), moved("a.md", "b.md", false));
    assert_eq!(Ask::read(b"mv 'my first.md' notes/"), moved("my first.md", "notes", true));
    assert_eq!(Ask::read(b"rename a.md /"), moved("a.md", "/", true));
}

#[test]
fn a_word_people_try_first_is_the_one_they_mean() {
    for (typed, ask) in [
        ("--help", Ask::Help(None)),
        ("help me", Ask::Help(None)),
        ("dir", Ask::read(b"ls")),
        ("revert", Ask::Undo(NonZeroUsize::MIN)),
        ("undo 3", Ask::Undo(NonZeroUsize::new(3).unwrap())),
        ("log", Ask::History),
        ("views", Ask::Stats(Numbers::default())),
        ("warnings", Ask::Status),
        ("check", Ask::Status),
        ("invite", Ask::Invites),
        ("key", Ask::Key(Wish::List)),
        ("key list", Ask::Key(Wish::List)),
    ] {
        assert_eq!(Ask::read(typed.as_bytes()), ask, "{typed}");
    }
    assert_eq!(Ask::read(b"undo it"), Ask::No(Denied::Steps));
    assert_eq!(Verb::Undo.to_string(), "undo");
}

#[test]
fn the_docs_name_no_command_that_is_not_there() {
    let docs = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../home/words/docs");
    let within = |folder: &std::path::Path| std::fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().path());
    let (groups, mut pages): (Vec<_>, Vec<_>) = within(&docs).partition(|path| path.is_dir());
    pages.extend(groups.iter().flat_map(|group| within(group)));
    let texts: Vec<String> = pages.iter().map(|page| std::fs::read_to_string(page).unwrap()).collect();
    let after = texts.iter().flat_map(|text| text.split("{{ ssh }} ").skip(1));
    let commands: Vec<&str> = after.filter_map(|rest| rest.split(['`', '\n']).next()).collect();
    assert!(commands.len() > 10, "{commands:?}");
    for command in commands {
        // The shell at home takes the quotes off.
        let asked = Ask::read(command.trim_matches('"').as_bytes());
        assert!(
            !matches!(asked, Ask::No(Denied::Unknown(_) | Denied::Spaced(..) | Denied::Bare(_))),
            "{command}: {asked:?}"
        );
    }
}

#[test]
fn one_with_git_lfs_is_told_the_two_ways_out() {
    let Ask::No(why) = Ask::read(b"git-lfs-authenticate '/' upload") else { panic!("it is refused") };
    let why = why.to_string();
    for way in
        ["git lfs migrate export --include=\"*\" --everything", "git add --renormalize .", "git push --no-verify"]
    {
        assert!(why.contains(way), "{why}");
    }
}
