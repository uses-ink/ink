use super::Rule;
use crate::repo::Repo;

/// No em dashes anywhere, and no arrows in prose.
pub struct Prose;

impl Rule for Prose {
    const NAME: &'static str = "prose";

    fn breaches(repo: &Repo) -> Vec<(String, String)> {
        let dash = |c: char| c == '\u{2014}';
        let arrow = |c: char| ('\u{2190}'..='\u{21ff}').contains(&c);
        let find = |(name, text): (&str, &str), arrows: bool| {
            let bad = |line: &str| line.contains(dash) || (arrows && line.contains(arrow));
            let lines = text.lines().enumerate().filter(|(_, line)| bad(line));
            lines.map(|(n, _)| (format!("{name}:{}", n + 1), "an em dash or an arrow".to_owned())).collect::<Vec<_>>()
        };
        let docs = repo.ending(".md").flat_map(|file| find(file, true));
        docs.chain(repo.ending(".rs").flat_map(|file| find(file, false))).collect()
    }
}
