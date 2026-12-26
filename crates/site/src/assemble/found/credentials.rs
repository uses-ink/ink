use model::{Credential, Diagnostic, Maker, Problem};

#[cfg(test)]
mod tests;

/// How one kind of token is written: the mark it begins with, and what comes after.
struct Shape {
    mark: &'static str,
    maker: Maker,
    /// What may stand after the mark, beside letters and digits.
    also: &'static str,
    least: usize,
    most: usize,
}

/// Access tokens in a text, told by their fixed marks. They stay where they are: a page that explains tokens shows made-up
/// ones. So a maker's own example and what is plainly a blank to fill in are not told of.
pub struct Credentials;

impl Credentials {
    const SHAPES: [Shape; 16] = [
        Shape::new("ghp_", Maker::GitHub, "", 36, 36),
        Shape::new("gho_", Maker::GitHub, "", 36, 36),
        Shape::new("ghu_", Maker::GitHub, "", 36, 36),
        Shape::new("ghs_", Maker::GitHub, "", 36, 36),
        Shape::new("ghr_", Maker::GitHub, "", 36, 36),
        Shape::new("github_pat_", Maker::GitHub, "_", 82, 82),
        Shape::new("glpat-", Maker::GitLab, "_-", 20, 20),
        Shape::new("npm_", Maker::Npm, "", 36, 36),
        Shape::new("AKIA", Maker::Aws, "", 16, 16),
        Shape::new("ASIA", Maker::Aws, "", 16, 16),
        Shape::new("xoxb-", Maker::Slack, "-", 34, 120),
        Shape::new("xoxp-", Maker::Slack, "-", 34, 120),
        Shape::new("xoxa-", Maker::Slack, "-", 34, 120),
        Shape::new("xoxs-", Maker::Slack, "-", 34, 120),
        Shape::new("sk_live_", Maker::Stripe, "", 24, 247),
        Shape::new("rk_live_", Maker::Stripe, "", 24, 247),
    ];
    /// What a blank to fill in has in it, in small letters.
    const BLANKS: [&'static str; 4] = ["example", "xxxx", "123456789", "abcdefgh"];
    /// The least different letters in what was drawn by chance.
    const VARIED: usize = 8;
    /// How many letters a checksum takes, at the end.
    const SUM: usize = 6;
    const DIGITS: &'static [u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

    /// A note on each line of `text` that holds one, about just its letters.
    #[must_use]
    pub fn notes(text: &str) -> Vec<Diagnostic> {
        let mut notes = Vec::new();
        for shape in &Self::SHAPES {
            for (at, _) in text.match_indices(shape.mark) {
                let (Some(above), Some(from)) = (text.get(..at), text.get(at + shape.mark.len()..)) else { continue };
                let body: String = from.chars().take_while(|letter| shape.holds(*letter)).collect();
                // Within a longer word it is no mark: so it is in what is written in base64.
                if above.chars().next_back().is_some_and(Self::word) || !shape.fits(&body) {
                    continue;
                }
                let line = above.matches('\n').count() + 1;
                let start = above.split('\n').next_back().map_or(0, str::len);
                let summed = shape.summed(&body);
                let problem = Problem::Token(Credential { maker: shape.maker, summed });
                notes.push(Diagnostic::on(line, problem).within(start..start + shape.mark.len() + body.len()));
            }
        }
        notes.sort_by_key(|note| (note.line, note.columns.as_ref().map(|columns| columns.start)));
        notes
    }

    fn word(letter: char) -> bool {
        letter.is_ascii_alphanumeric() || letter == '_'
    }
}

impl Shape {
    const fn new(mark: &'static str, maker: Maker, also: &'static str, least: usize, most: usize) -> Self {
        Self { mark, maker, also, least, most }
    }

    fn holds(&self, letter: char) -> bool {
        letter.is_ascii_alphanumeric() || self.also.contains(letter)
    }

    /// Whether what follows the mark is a token of this shape, and not a word in its place.
    fn fits(&self, body: &str) -> bool {
        if !(self.least..=self.most).contains(&body.len()) {
            return false;
        }
        let drawn = match self.maker {
            // The names of an AWS key are in base32.
            Maker::Aws if body.contains(|letter: char| !matches!(letter, 'A'..='Z' | '2'..='7')) => return false,
            // Numbers that say whose it is, and then what only they know.
            Maker::Slack => {
                let mut parts = body.split('-');
                let secret = parts.next_back().unwrap_or_default();
                let numbered = parts.all(|part| part.len() >= 9 && part.bytes().all(|byte| byte.is_ascii_digit()));
                if !numbered || secret.len() < 24 || !body.contains('-') {
                    return false;
                }
                secret
            }
            _ => body,
        };
        let small = drawn.to_ascii_lowercase();
        let varied = drawn.chars().collect::<std::collections::BTreeSet<_>>().len() >= Credentials::VARIED;
        varied && !Credentials::BLANKS.iter().any(|blank| small.contains(blank))
    }

    /// Whether it ends in the checksum of what is before: `GitHub` and npm write one.
    fn summed(&self, body: &str) -> bool {
        let classic = matches!(self.maker, Maker::GitHub | Maker::Npm) && self.also.is_empty();
        let Some((drawn, sum)) = body.len().checked_sub(Credentials::SUM).and_then(|at| body.split_at_checked(at))
        else {
            return false;
        };
        let mut left = crc32fast::hash(drawn.as_bytes()) as usize;
        let mut written = [b'0'; Credentials::SUM];
        for digit in written.iter_mut().rev() {
            *digit = Credentials::DIGITS.get(left % Credentials::DIGITS.len()).copied().unwrap_or_default();
            left /= Credentials::DIGITS.len();
        }
        classic && written == sum.as_bytes()
    }
}
