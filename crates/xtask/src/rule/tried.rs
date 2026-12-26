use heck::ToUpperCamelCase as _;
use model::Code;
use strum::VariantArray as _;

use super::Rule;
use super::codes::Codes;
use crate::repo::Repo;

/// Every code a person may be shown is one some test has seen: in a case, in a reply, or by its variant.
pub struct Tried;

impl Tried {
    /// Codes no test can bring about, and why.
    const BEYOND: &[(&str, &str)] = &[
        ("cli.new", "said around the error of `disk`"),
        ("cli.write", "said around the error of `disk`"),
        ("cli.import", "said around the error of `disk`"),
        ("cli.cache", "said around the error of `store`"),
        ("cli.last", "said around the error of `disk`"),
        ("cli.shrink", "said around the error of `disk`, to the server's log"),
        ("cli.left", "the old site must become impossible to delete between two calls"),
        ("cli.stopped", "a bug in ink"),
        ("cli.watch", "the system must drop a watch"),
        ("site.emit", "a bug in ink"),
        ("disk.crowded", "it takes a hundred thousand files"),
        ("disk.place", "only the root of the disk has no name"),
        ("server.github", "a stranger reads its words, which `ssh/join.rs` tests"),
        ("server.answered", "the host's log says its words, which `ssh/github.rs` tests"),
        ("server.start", "the system must refuse a thread"),
        ("server.measure", "the system must hide how much memory there is"),
        ("server.stdin", "a read of stdin must fail"),
        ("server.worker", "a writer reads that something broke"),
        ("server.resolver", "the system must have no DNS to ask"),
        ("server.slow", "a writer reads its words, which `ssh.rs` tests"),
        ("server.full", "the host's log says its words, which `replies/full.rs` tests"),
        ("server.crash", "a writer reads its words, which `ssh.rs` tests"),
    ];

    /// Whether a test in the file `place` sees the code: `ink.link.missing` is `Code::LinkMissing` everywhere, and
    /// `disk.read` is `Error::Read` in the crate `disk`.
    fn seen(place: &str, text: &str, code: &str) -> bool {
        let named = |name: &str| {
            let ends = |rest: &str| !rest.starts_with(|c: char| c.is_alphanumeric() || c == '.');
            text.match_indices(name).any(|(at, _)| text.get(at + name.len()..).is_some_and(ends))
        };
        let Some((whose, name)) = code.split_once('.') else { return named(code) };
        let (prefix, own) =
            if whose == "ink" { ("Code::", true) } else { ("Error::", place.split('/').any(|p| p == whose)) };
        named(code) || own && named(&format!("{prefix}{}", name.to_upper_camel_case()))
    }

    /// What of a file is test: all of a case, a reply or a file of tests, or the module of them at the end of another.
    fn test<'a>(name: &str, text: &'a str) -> Option<&'a str> {
        let whole = [".case", ".snap", "/tests.rs"].iter().any(|end| name.ends_with(end)) || name.contains("/tests/");
        if whole { Some(text) } else { text.split_once("#[cfg(test)]\nmod tests {").map(|(_, tests)| tests) }
    }
}

impl Rule for Tried {
    const NAME: &'static str = "tried";

    fn breaches(repo: &Repo) -> Vec<(String, String)> {
        // The rules name codes to test themselves, and see none.
        let files = repo.ending("").filter(|(name, _)| !name.starts_with("crates/xtask/"));
        let tests: Vec<_> = files.filter_map(|(name, text)| Some((name, Self::test(name, text)?))).collect();
        let notes = Code::VARIANTS.iter().map(ToString::to_string);
        let codes = notes.chain(Codes::all().into_iter().map(str::to_owned));
        let untried = codes.filter(|code| {
            let beyond = Self::BEYOND.iter().any(|(held, _)| held == code);
            tests.iter().any(|(place, text)| Self::seen(place, text, code)) == beyond
        });
        untried
            .map(|code| (Codes::TABLE.to_owned(), format!("{code} is seen by no test, or needs no excuse")))
            .collect()
    }
}
