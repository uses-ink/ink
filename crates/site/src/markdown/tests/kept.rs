use store::Shelf;

use super::*;

/// How many times code was put into the cache, by files that were read one after the other.
fn made(shelf: &Shelf, texts: &[&str]) -> u64 {
    let (address, path) = ("https://wren.uses.ink".parse().unwrap(), "a.md".parse().unwrap());
    for text in texts {
        let _ = MARKDOWN.read(Written { address: &address, path: &path }, text, 1, Title::Opening, shelf);
    }
    shelf.made()
}

#[test]
fn the_code_of_a_file_is_kept_until_some_of_it_changes() {
    let shelf = Shelf::default();
    let (a, b) = ("```sh\nls -l\n```\n", "```sh\ncd a\n```\n");
    assert_eq!(made(&shelf, &[a, &format!("{a}\n{b}"), &format!("{a}\n{a}")]), 3);
    assert_eq!(made(&shelf, &[a, &format!("{a}\n{b}"), &format!("{a}\n{a}")]), 3, "though they begin alike");
    assert_eq!(made(&shelf, &[&format!("other words\n\n{a}")]), 3);
    assert_eq!(made(&shelf, &["```toml\nls -l\n```\n"]), 4, "another language");
    assert_eq!(made(&shelf, &["`ls -l`\n", "no code\n"]), 4);
}
