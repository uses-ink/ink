/// What stands before the lines of a block that is in a list or a quote.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Prefix {
    first: String,
    rest: String,
    used: bool,
}

/// Blocks of markdown, one below the other.
#[derive(Debug, Default)]
pub struct Blocks {
    text: String,
    prefixes: Vec<Prefix>,
    /// The lists that are open: the number of the next item, where they have numbers.
    lists: Vec<Option<u64>>,
    /// Whether what came last is in the list that is open.
    listed: bool,
}

impl Blocks {
    /// Adds a block.
    pub fn add(&mut self, block: &str) {
        let begins = self.prefixes.iter().any(|prefix| !prefix.used);
        if !self.text.is_empty() {
            // Items of a list are close to each other, or each would be a paragraph.
            let gap: String = self.prefixes.iter().take_while(|p| p.used).map(|p| p.rest.as_str()).collect();
            self.text.push('\n');
            if !(begins && self.listed) {
                self.text += gap.trim_end();
                self.text.push('\n');
            }
        }
        let rest: String = self.prefixes.iter().map(|prefix| prefix.rest.as_str()).collect();
        for (at, line) in block.lines().enumerate() {
            if at == 0 {
                for prefix in &mut self.prefixes {
                    self.text += if prefix.used { &prefix.rest } else { &prefix.first };
                    prefix.used = true;
                }
            } else {
                self.text.push('\n');
                self.text += if line.is_empty() { rest.trim_end() } else { &rest };
            }
            self.text += line;
        }
        self.listed = !self.lists.is_empty();
    }

    /// Opens a list, counted from a number or not at all.
    pub fn list(&mut self, from: Option<u64>) {
        self.listed &= !self.lists.is_empty();
        self.lists.push(from);
    }

    /// Closes the last list.
    pub fn listed(&mut self) {
        self.lists.pop();
    }

    /// Opens an item.
    pub fn item(&mut self) {
        let first = match self.lists.last_mut() {
            Some(Some(number)) => {
                let first = format!("{number}. ");
                *number += 1;
                first
            }
            _ => "- ".to_owned(),
        };
        self.prefixes.push(Prefix { rest: " ".repeat(first.len()), first, used: false });
    }

    /// Opens a quote.
    pub fn quote(&mut self) {
        self.prefixes.push(Prefix { first: "> ".to_owned(), rest: "> ".to_owned(), used: false });
    }

    /// Closes the last item or quote.
    pub fn close(&mut self) {
        self.prefixes.pop();
    }

    /// How long they are together.
    pub fn len(&self) -> usize {
        self.text.len()
    }

    /// All of them.
    pub fn text(self) -> String {
        self.text
    }
}
