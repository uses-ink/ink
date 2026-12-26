//! What a writer does with plain commands.

use crate::town::Town;

#[test]
fn a_folder_is_listed_read_and_tidied_without_another_program() {
    let town = Town::new();
    let none = town.ssh("wren", &["ls"], b"");
    assert!(none.ok() && none.out.is_empty() && none.err.contains("nothing is in it yet"), "{}{}", none.out, none.err);
    for name in ["hi.md", "/notes/my first.md"] {
        assert!(town.ssh("wren", &[name], b"Hi.\n").ok());
    }
    assert_eq!(town.ssh("wren", &["ls"], b"").out, "hi.md\nnotes/\n");
    assert_eq!(town.ssh("wren", &["ls", "notes"], b"").out, "my first.md\n");
    assert_eq!(town.ssh("wren", &["ls", "hi.md"], b"").out, "hi.md\n");
    assert_eq!(town.ssh("wren", &["cat", "notes/my first.md"], b"").out, "Hi.\n");
    let gone = town.ssh("wren", &["rm", "notes/my first.md"], b"");
    assert!(gone.ok() && gone.err.starts_with("\n  - notes/my first.md  removed\n"), "{}", gone.err);
    assert!(!town.has("wren", "/notes/my-first/"));
    for (words, says) in [
        (&["rm", "gone.md"][..], "gone.md is not there"),
        (&["cat", "gone.md"], "gone.md is not there"),
        (&["ls", "gone"], "gone is not there"),
        (&["cat", "notes"], "notes is a folder"),
        (&["rm", "-x", "notes"], "does not know that flag"),
        (&["rm", "/"], "your whole folder"),
        (&["mv", "gone.md", "b.md"], "gone.md is not there"),
        (&["mv", "hi.md"], "what and where to"),
        (&["mv", "notes", "notes/sub"], "a folder cannot go into itself"),
        (&["mv", "notes", "notes/a/b"], "a folder cannot go into itself"),
        (&["mv", "notes", "notes"], "a folder cannot go into itself"),
        (&["cat"], "which file?"),
    ] {
        let done = town.ssh("wren", words, b"");
        assert!(!done.ok() && done.out.is_empty() && done.err.contains(says), "{words:?}: {}{}", done.out, done.err);
    }
    assert_eq!(town.ssh("wren", &["ls"], b"").out, "hi.md\nnotes/\n", "none of that deleted anything");
}

#[test]
fn looking_for_a_theme_leads_to_the_file_that_sets_it() {
    let town = Town::new();
    for word in ["settings", "look", "theme", "config"] {
        let done = town.ssh("wren", &[word], b"");
        assert!(done.ok() && done.out.contains("_ink.toml") && done.out.contains("crayon"), "{word}: {}", done.out);
    }
    assert!(town.ssh("wren", &["look"], b"").out.contains("echo 'look = \"crayon\"'"));
    assert!(town.ssh("wren", &["_ink.toml"], b"look = \"mono\"\n").ok());
    let written = town.ssh("wren", &["look"], b"").out;
    assert!(written.contains("cat _ink.toml") && !written.contains("echo"), "{written}");
}

#[test]
fn a_command_ink_does_not_know_is_no_file() {
    let town = Town::new();
    for words in [&["statz"][..], &["key", "lime"], &["my", "first.md"]] {
        let done = town.ssh("wren", words, b"# hi\n");
        assert!(!done.ok() && !done.err.is_empty(), "{words:?}: {}", done.err);
    }
    assert!(town.folder("wren").is_empty());
}

#[test]
fn help_shows_every_command_and_where_the_docs_are() {
    let help = Town::new().ssh("wren", &["help"], b"");
    assert!(help.ok(), "{}", help.err);
    insta::assert_snapshot!(help.out);
}

#[test]
fn help_with_a_word_says_what_that_one_takes_and_no_more() {
    let town = Town::new();
    let said = town.ssh("wren", &["help", "rename"], b"");
    assert!(said.ok() && said.out.contains("mv a.md b.md") && said.out.contains("mv a.md notes/"), "{}", said.out);
    assert!(!said.out.contains("status") && !said.out.contains("rsync"), "{}", said.out);
    assert_eq!(town.ssh("wren", &["mv", "--help"], b"").out, said.out);
    assert!(town.ssh("wren", &["help", "me"], b"").out.contains("status"));
}

#[test]
fn a_word_mistyped_is_told_what_was_meant() {
    let town = Town::new();
    let done = town.ssh("wren", &["lst"], b"");
    assert_eq!(
        done.err,
        "\n  \u{d7} there is no lst here, did you mean ls?\n\n  ssh localhost help  all you can do\n\n"
    );
    // ssh hands the words on without the quotes of one's own shell.
    let halved = town.ssh("wren", &["mv", "a.md", "new name.md"], b"");
    assert!(halved.err.contains("quotes twice, like '\"new name.md\"'"), "{}", halved.err);
    let spaced = town.ssh("wren", &["my", "first.md"], b"");
    assert!(spaced.err.contains("\"/my first.md\""), "{}", spaced.err);
    for (words, says) in [
        (&["edit", "hi.md"][..], "there is no edit here"),
        (&["chek"], "did you mean status?"),
        (&["hi"], "a file has an ending, like hi.md"),
    ] {
        let done = town.ssh("wren", words, b"Hi.\n");
        assert!(!done.ok() && done.err.contains(says), "{words:?}: {}", done.err);
    }
}

#[test]
fn a_file_alone_ends_in_its_address_or_in_why_it_has_none() {
    let town = Town::new();
    let sent = town.ssh("wren", &["hi.md"], b"Hi.\n");
    assert!(sent.ok() && sent.err.contains("\nhttp://wren.localhost/hi/ in "), "{}", sent.err);
    let broken = town.ssh("wren", &["bad.md"], b"---\ntitle: [\n---\nHi.\n");
    assert!(!broken.ok(), "a script hears it");
    assert!(broken.err.ends_with("\u{d7} bad.md is not on your site\n"), "{}", broken.err);
    assert!(town.has("wren", "/hi/"));
}

#[test]
fn what_people_read_is_coloured_unless_they_say_no_and_what_programs_read_never_is() {
    let town = Town::new();
    assert!(town.ssh("wren", &["hi.md"], b"Hi.\n").ok());
    for word in ["help", "status", "keys", "nonsense"] {
        // As the clients of a town ask for it.
        let done = town.ssh("wren", &[word], b"");
        assert!(!(done.out + &done.err).contains('\u{1b}'), "{word}");
    }
    town.runtime.block_on(async {
        let caller = crate::caller::wren(&town).await;
        for (word, coloured) in [("help", true), ("status", true), ("ls", false), ("cat hi.md", false)] {
            let mut channel = caller.channel_open_session().await.unwrap();
            channel.exec(true, word).await.unwrap();
            let mut said = Vec::new();
            while let Some(message) = channel.wait().await {
                match message {
                    russh::ChannelMsg::Data { data: bytes } | russh::ChannelMsg::ExtendedData { data: bytes, .. } => {
                        said.extend_from_slice(&bytes);
                    }
                    russh::ChannelMsg::Close => break,
                    _ => {}
                }
            }
            assert_eq!(said.contains(&0x1b), coloured, "{word}: {}", String::from_utf8_lossy(&said));
        }
    });
}
