use super::*;

fn of(lang: &str, text: &str, token: Token) -> Vec<String> {
    let pieces = Code::read(lang, text).unwrap();
    assert_eq!(pieces.iter().map(|piece| piece.text.as_str()).collect::<String>(), text, "nothing is lost");
    pieces.into_iter().filter(|piece| piece.token == Some(token)).map(|piece| piece.text.trim().to_owned()).collect()
}

#[test]
fn code_is_cut_into_its_parts() {
    let rust = "// gears\nfn turn(teeth: u32) -> String { format!(\"{teeth}\") }\n";
    assert_eq!(of("rust", rust, Token::Comment), ["// gears"]);
    assert!(of("rs", rust, Token::Function).contains(&"turn".to_owned()));
    assert!(of("Rust", rust, Token::Keyword).contains(&"fn".to_owned()));
    assert_eq!(of("diff", "-a\n+b\n", Token::Inserted), ["+b"]);
    assert_eq!(SCOPES.len(), NAMES.len(), "every name is one the grammars could give");
}

#[test]
fn languages_go_by_the_names_writers_give_them() {
    for lang in [
        "js",
        "javascript",
        "ts",
        "typescript",
        "tsx",
        "jsx",
        "sh",
        "bash",
        "zsh",
        "console",
        "shell",
        "text",
        "txt",
        "plain",
        "python",
        "py",
        "toml",
        "yaml",
        "yml",
        "json",
        "html",
        "css",
        "diff",
        "go",
        "c",
        "cpp",
        "java",
        "kotlin",
        "swift",
        "ruby",
        "nix",
        "zig",
        "typst",
        "dockerfile",
        "makefile",
        "sql",
        "lua",
        "haskell",
        "markdown",
        "xml",
        "ini",
        "fish",
        "elixir",
    ] {
        assert!(Code::grammar(lang).is_some(), "{lang}");
    }
    for (also, name) in ALSO {
        assert!(Code::grammar(name).is_some(), "{also} is {name}");
    }
    assert_eq!(Code::read("rsut", "").unwrap_err(), Near::of("rsut", ["rust"]));
    assert_eq!(Code::read("mermaid", "").unwrap_err(), Near::default());
}

#[test]
fn a_line_that_is_data_is_plain() {
    let long = format!("let a = \"{}\";\nlet b = 1;\n", "x".repeat(Cut::LONGEST));
    assert_eq!(of("rust", &long, Token::String), Vec::<String>::new());
    assert_eq!(of("rust", &long, Token::Constant), ["1"]);
}

#[test]
fn keys_and_marks_on_what_follows_stand_out() {
    assert_eq!(of("json", "{\"a\": \"b\"}\n", Token::Keyword), ["\"a\""]);
    assert_eq!(of("json", "{\"a\": \"b\"}\n", Token::String), ["\"b\""]);
    assert_eq!(of("rust", "#[derive(Debug)]\nstruct A;\n", Token::Function), ["#[derive(Debug)]"]);
    assert_eq!(of("python", "@cache\ndef f(): pass\n", Token::Function), ["@cache", "f"]);
}

#[test]
fn a_command_shows_its_name_its_options_and_its_text() {
    let line = "rsync -e 'ssh -p 2222' --delete ./blog/ localhost:/ # all\necho \"$HOME\" | wc -l\n";
    assert_eq!(of("sh", line, Token::Function), ["rsync", "echo", "wc"]);
    assert_eq!(of("sh", line, Token::Constant), ["-e", "--delete", "$HOME", "-l"]);
    assert_eq!(of("sh", line, Token::String), ["'ssh -p 2222'", "\"", "\""]);
    assert_eq!(of("sh", line, Token::Comment), ["# all"]);
}

#[test]
fn what_a_terminal_prints_is_no_command() {
    let shown = "$ ls -l \\\n  --all\ntotal 0\n-rw if then\n$ echo 'open\n$ pwd\n";
    for lang in ["console", "sh", "shell-session"] {
        assert_eq!(of(lang, shown, Token::Function), ["ls", "echo", "pwd"], "{lang}");
        assert_eq!(of(lang, shown, Token::Constant), ["-l", "--all"], "{lang}");
        assert_eq!(of(lang, shown, Token::Comment), ["$"; 3], "{lang}");
        assert_eq!(of(lang, shown, Token::Keyword), Vec::<String>::new(), "{lang}");
    }
    assert_eq!(of("sh", "$ echo \\\\\n# done\n", Token::Comment), ["$"], "the command ended");
    assert_eq!(of("console", "ls -l\n", Token::Function), ["ls"], "commands alone need no prompt");
}
