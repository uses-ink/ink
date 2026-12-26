//! A newcomer's commands: a site started, what publishes it, and what a shell is shipped.

use std::process::Command;

use insta_cmd::assert_cmd_snapshot;

use crate::Place;
use crate::preview::Preview;

#[test]
fn a_new_site() {
    let place = Place::new();
    assert_cmd_snapshot!("new-taken", place.ink(&["new", "notes"]));
    let done = place.ink(&["new", "blog"]).output().unwrap();
    let said = String::from_utf8_lossy(&done.stderr);
    assert!(done.status.success() && !said.contains("lang"), "{said}");
    let spoken = place.ink(&["new", "blog-de"]).env("LANG", "de_AT.UTF-8").output().unwrap();
    let said = String::from_utf8_lossy(&spoken.stderr);
    let told = "lang = \"de-AT\", from this computer: change it in _ink.toml if you write in another\n";
    assert!(spoken.status.success() && said.contains(told), "{said}");
    let hint = "say which language you write in";
    for (folder, silent) in [("blog", true), ("blog-de", false)] {
        let done = place.ink(&["check", folder, "--cache", "cache"]).output().unwrap();
        let said = String::from_utf8_lossy(&done.stderr);
        assert!(done.status.success() && said.contains(hint) == silent, "{folder}: {said}");
    }
    // As it comes, and with every line of its settings taken: neither has anything to say.
    let settings = place.path().join("blog").join("_ink.toml");
    let taken: String = std::fs::read_to_string(&settings)
        .unwrap()
        .lines()
        .map(|line| match line.strip_prefix("# ").filter(|line| line.contains(" = ")) {
            Some(set) => format!("{set}\n"),
            None => format!("{line}\n"),
        })
        .collect();
    for text in [None, Some(taken)] {
        if let Some(text) = text {
            std::fs::write(&settings, text).unwrap();
        }
        let done = place.ink(&["check", "blog", "--cache", "cache", "--json"]).output().unwrap();
        let said = String::from_utf8_lossy(&done.stdout);
        assert!(done.status.success() && said.contains(r#""route":"/hello/""#), "{said}");
        assert!(!said.contains(r#""code""#), "{said}");
    }
}

/// Every command printed runs as it stands, whatever the folder is called.
#[test]
fn a_folder_of_any_name_is_quoted_where_it_is_printed() {
    let place = Place::new();
    for (words, printed) in [
        (&["new", "my blog"][..], "ink serve 'my blog'"),
        (&["new", "--", "-dash"], "ink serve ./-dash"),
        (&["new", "it's"], r#"ink check "it's""#),
    ] {
        let done = place.ink(words).output().unwrap();
        let said = String::from_utf8_lossy(&done.stderr);
        assert!(done.status.success() && said.contains(printed), "{words:?}: {said}");
    }
    let done = place.ink(&["check", "no such", "--cache", "cache"]).output().unwrap();
    let said = String::from_utf8_lossy(&done.stderr);
    assert!(done.status.code() == Some(2) && said.contains("ink new 'no such'"), "{said}");
}

// Only unix takes a colon into a name, which rsync would read as a host.
#[cfg(unix)]
#[test]
fn a_folder_with_a_colon_is_not_taken_for_a_host() {
    let place = Place::new();
    std::fs::write(place.path().join("notes/_ink.toml"), "server = \"uses.ink\"\n").unwrap();
    std::fs::rename(place.path().join("notes"), place.path().join("a:b")).unwrap();
    let done = place.ink(&["check", "a:b", "--cache", "cache"]).output().unwrap();
    let said = String::from_utf8_lossy(&done.stderr);
    assert!(said.contains("rsync -r ./a:b/ uses.ink:/"), "{said}");
}

#[test]
fn check_ends_in_how_to_publish_when_something_says_where() {
    let place = Place::new();
    let said = |folder: &str| {
        let done = place.ink(&["check", folder, "--cache", "cache"]).output().unwrap();
        String::from_utf8_lossy(&done.stderr).into_owned()
    };
    let nowhere = said("notes");
    assert!(!nowhere.contains("publish it") && nowhere.contains("with the limits of uses.ink"), "{nowhere}");
    let git = |words: &[&str]| {
        let done = Command::new("git").arg("-C").arg(place.path().join("notes")).args(words).output().unwrap();
        assert!(done.status.success(), "git {words:?}: {}", String::from_utf8_lossy(&done.stderr));
    };
    git(&["init", "--quiet"]);
    git(&["remote", "add", "origin", "nas:/"]);
    assert!(!said("notes").contains("publish it"), "a remote of another name is not believed");
    git(&["remote", "add", "ink", "ssh://localhost:2301/"]);
    let by_git = said("notes");
    assert!(by_git.contains("your git remote ink sends this folder to localhost:2301\n"), "{by_git}");
    assert!(by_git.contains("rsync -e 'ssh -p 2301' -r --exclude .git notes/ localhost:/  publish it"), "{by_git}");
    std::fs::create_dir(place.path().join("notes/walks")).unwrap();
    std::fs::write(place.path().join("notes/walks/lake.md"), "# Lake\n").unwrap();
    assert!(!said("notes/walks").contains("publish it"), "a part of a repository is not the site");
    std::fs::write(place.path().join("notes/_ink.toml"), "server = \"evil.example\"\n").unwrap();
    let by_settings = said("notes");
    let told = "_ink.toml sends this folder to evil.example\n    rsync -r --exclude .git notes/ evil.example:/";
    assert!(by_settings.contains(told), "the settings come first, and are named: {by_settings}");
    assert!(by_settings.contains("with ink's default limits; evil.example may have others"), "{by_settings}");
    std::fs::write(place.path().join("notes/broken.md"), "---\ntitle: [\n---\n").unwrap();
    assert!(!said("notes").contains("publish it"), "a writing is left out, which comes first");
}

#[test]
fn a_repository_somebody_sent_has_nothing_read_that_could_go_on_forever() {
    let place = Place::new();
    let git = place.path().join("notes/.git");
    let pipe = |at: &std::path::Path| assert!(Command::new("mkfifo").arg(at).status().unwrap().success());
    let check = || Preview::start(place.ink(&["check", "notes", "--cache", "cache"]));
    let init = Command::new("git").args(["init", "--quiet"]).arg(place.path().join("notes")).status().unwrap();
    assert!(init.success());
    pipe(&git.join("pipe"));
    std::fs::write(git.join("config"), "[include]\npath = pipe\n[remote \"ink\"]\nurl = nas.test:/\n").unwrap();
    Preview::until(&check().err, "publish it");

    std::fs::remove_file(git.join("config")).unwrap();
    pipe(&git.join("config"));
    Preview::until(&check().err, "with the limits of uses.ink");

    std::fs::remove_dir_all(&git).unwrap();
    pipe(&git);
    Preview::until(&check().err, "with the limits of uses.ink");
}

#[test]
fn a_config_behind_a_link_or_too_large_to_be_written_by_hand_is_not_read() {
    let place = Place::new();
    let git = place.path().join("notes/.git");
    let check = || Preview::start(place.ink(&["check", "notes", "--cache", "cache"]));
    let init = Command::new("git").args(["init", "--quiet"]).arg(place.path().join("notes")).status().unwrap();
    assert!(init.success());
    let remote = "[remote \"ink\"]\nurl = nas.test:/\n";
    std::fs::write(git.join("config"), format!("{remote}{}", "#\n".repeat(1 << 20))).unwrap();
    Preview::until(&check().err, "with the limits of uses.ink");

    std::fs::write(place.path().join("elsewhere"), remote).unwrap();
    std::fs::remove_file(git.join("config")).unwrap();
    std::os::unix::fs::symlink(place.path().join("elsewhere"), git.join("config")).unwrap();
    Preview::until(&check().err, "with the limits of uses.ink");
}

#[test]
fn a_folder_named_by_nothing_is_a_mistake_in_the_command() {
    let place = Place::new();
    for words in [&["new", ""][..], &["check", ""], &["import", "", "blog"]] {
        let done = place.ink(words).output().unwrap();
        let said = String::from_utf8_lossy(&done.stderr);
        assert!(done.status.code() == Some(2) && said.contains("value is required"), "{words:?}: {said}");
    }
}

#[test]
fn completions_and_manual_pages_leave_out_what_a_server_runs() {
    let place = Place::new();
    let said = |words: &[&str]| {
        let done = place.ink(words).output().unwrap();
        assert!(done.status.success(), "{words:?}");
        String::from_utf8(done.stdout).unwrap()
    };
    for shell in ["bash", "zsh", "fish", "nushell", "elvish", "powershell"] {
        let made = said(&["completions", shell]);
        assert!(made.contains("explain") && !made.contains("unpack"), "{shell}: {made}");
    }
    for command in ["new", "build", "check", "serve", "import", "explain", "completions", "man"] {
        let help = said(&[command, "--help"]);
        // Nothing renders them here: a terminal and a manual page show the signs.
        assert!(!help.split("Install them").next().unwrap().contains('`'), "{command}: {help}");
    }
    let page = said(&["man"]);
    assert!(page.contains(".TH ink 1") && !page.contains("unpack"), "{page}");
    said(&["man", "pages"]);
    assert!(place.path().join("pages/ink-check.1").is_file());
    assert!(!place.path().join("pages/ink-unpack.1").exists());
}

#[test]
fn a_build_with_an_account_says_what_the_host_has_to_answer() {
    let place = Place::new();
    let built = || {
        let words = ["build", "notes", "--address", "https://wren.example", "--cache", "cache"];
        let done = place.ink(&words).output().unwrap();
        assert!(done.status.success(), "{done:?}");
        String::from_utf8_lossy(&done.stderr).into_owned() + &String::from_utf8_lossy(&done.stdout)
    };
    assert!(!built().contains("webfinger"));
    std::fs::write(place.path().join("notes/_ink.toml"), "me = [\"@bo@social.example\"]\n").unwrap();
    let said = built();
    let to = "https://social.example/.well-known/webfinger?resource=acct%3Abo%40social.example";
    assert!(said.contains("a search for @bo@wren.example") && said.contains(to), "{said}");
}
