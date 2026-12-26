use super::Turn;

/// Who said something and where, or what a block of code is called, as Hexo has it: words, an address, and more words.
#[derive(Debug, Default)]
pub struct Cited {
    name: String,
    link: Option<String>,
    source: String,
}

impl Cited {
    /// Reads `[author[, source]] [link] [title of the link]`: <https://hexo.io/docs/tag-plugins#Block-Quote>
    pub fn of(words: &[&str]) -> Self {
        let link = words.iter().position(|word| word.contains("://"));
        let (before, after) = words.split_at(link.unwrap_or(words.len()));
        let (name, link) = (before.join(" "), link.and_then(|at| words.get(at)).map(|link| (*link).to_owned()));
        let source = after.get(1..).unwrap_or_default().join(" ");
        match name.split_once(',') {
            Some((name, source)) if link.is_none() => {
                Self { name: name.to_owned(), link, source: source.trim().to_owned() }
            }
            _ => Self { name, link, source },
        }
    }

    /// Where it leads, in words.
    fn source(&self) -> Option<String> {
        let words = Some(self.source.as_str()).filter(|words| !words.is_empty());
        match &self.link {
            Some(link) => Some(Turn::link(words.unwrap_or(link), link).text().to_owned()),
            None => words.map(str::to_owned),
        }
    }

    /// The line below what was said; empty when nothing is known.
    pub fn below(&self) -> String {
        let name = (!self.name.is_empty()).then(|| format!("**{}**", self.name));
        name.into_iter().chain(self.source()).collect::<Vec<_>>().join(" ")
    }

    /// The same as a text of its own above something.
    pub fn above(&self) -> String {
        Some(self.below()).filter(|line| !line.is_empty()).map(|line| line + "\n\n").unwrap_or_default()
    }
}
