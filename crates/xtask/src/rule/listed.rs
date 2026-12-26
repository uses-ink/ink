use proc_macro2::{TokenStream, TokenTree};
use strum::VariantArray as _;

use model::math::Notation;
use model::{Change, Key, Look, Media, Special};

use super::Rule;
use crate::repo::Repo;

/// No text in the code names by hand what a type has: a list of settings, looks or kinds of file is said by `Either` or
/// `Every`, and a file whose name means something by `Special`. A list typed twice is wrong once one of them changes.
pub struct Listed;

/// The texts of a source, but those of its docs and tests.
#[derive(Default)]
struct Texts(Vec<String>);

impl Texts {
    fn of(source: &str) -> Vec<String> {
        let mut texts = Self::default();
        if let Ok(tokens) = source.parse() {
            texts.read(tokens);
        }
        texts.0
    }

    fn read(&mut self, tokens: TokenStream) {
        let mut tokens = tokens.into_iter().peekable();
        while let Some(token) = tokens.next() {
            match token {
                TokenTree::Punct(mark) if mark.as_char() == '#' => {
                    let Some(TokenTree::Group(attribute)) = tokens.next_if(|next| matches!(next, TokenTree::Group(_)))
                    else {
                        continue;
                    };
                    let mut words = attribute.stream().into_iter().map(|word| word.to_string());
                    match (words.next().as_deref(), words.next().as_deref()) {
                        (Some("doc"), _) => {}
                        (Some("cfg"), Some("(test)")) => {
                            let ends = |token: &TokenTree| match token {
                                TokenTree::Group(group) => group.delimiter() == proc_macro2::Delimiter::Brace,
                                TokenTree::Punct(mark) => mark.as_char() == ';',
                                _ => false,
                            };
                            let _ = tokens.find(ends);
                        }
                        _ => self.read(attribute.stream()),
                    }
                }
                TokenTree::Group(group) => self.read(group.stream()),
                TokenTree::Literal(literal) => {
                    self.0.extend(syn::parse_str::<syn::LitStr>(&literal.to_string()).ok().map(|text| text.value()));
                }
                _ => {}
            }
        }
    }
}

impl Listed {
    /// How many names of one set beside each other are a list.
    const MANY: usize = 3;
    /// The home of the names of files, and what tests and draws: a case is written by hand.
    const HOMES: [&str; 3] = ["crates/model/src/special.rs", "crates/harness/", "crates/xtask/"];

    fn sets() -> [Vec<String>; 6] {
        fn all<T: ToString>(of: &[T]) -> Vec<String> {
            of.iter().map(ToString::to_string).collect()
        }
        let media = Media::VARIANTS.iter().map(|media| media.name().to_owned()).collect();
        let schemes = all(unspliced::SCHEMES);
        [all(Key::VARIANTS), all(Look::VARIANTS), all(Notation::VARIANTS), all(Change::VARIANTS), media, schemes]
    }

    /// What is wrong with a text, if anything.
    fn wrong(text: &str, sets: &[Vec<String>]) -> Option<String> {
        if let Some(file) = Special::VARIANTS.iter().find(|file| text.contains(&file.to_string())) {
            return Some(format!("names {file} by hand, which is `Special`"));
        }
        let words = text.split(|letter: char| !letter.is_alphanumeric());
        let words: Vec<&str> = words.filter(|word| !matches!(*word, "" | "and" | "or")).collect();
        let listed = words
            .windows(Self::MANY)
            .find(|some| sets.iter().any(|set| some.iter().all(|word| set.iter().any(|name| name == word))))?;
        Some(format!("lists {} by hand, which `Either` or `Every` says", listed.join(", ")))
    }

    fn tests(name: &str) -> bool {
        ["/tests/", "/tests.rs", "/benches/"].iter().any(|part| name.contains(part))
    }
}

impl Rule for Listed {
    const NAME: &'static str = "listed";

    fn breaches(repo: &Repo) -> Vec<(String, String)> {
        let sets = Self::sets();
        let ours = |name: &str| !Self::tests(name) && !Self::HOMES.iter().any(|home| name.starts_with(home));
        let sources = repo.ending(".rs").filter(|(name, _)| name.starts_with("crates/") && ours(name));
        let texts = sources.flat_map(|(name, source)| Texts::of(source).into_iter().map(move |text| (name, text)));
        texts.filter_map(|(name, text)| Some((name.to_owned(), Self::wrong(&text, &sets)?))).collect()
    }
}
