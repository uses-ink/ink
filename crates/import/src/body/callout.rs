use pulldown_cmark::{Event, Parser, Tag};

use super::edits::Edits;

/// The kinds markdown has: <https://docs.github.com/en/get-started/writing-on-github/getting-started-with-writing-and-formatting-on-github/basic-writing-and-formatting-syntax#alerts>
const KINDS: [&str; 5] = ["NOTE", "TIP", "IMPORTANT", "WARNING", "CAUTION"];

/// The text with what some programs read after the kind of a quote, `> [!note]- Title`, as its first words: markdown has the kind
/// alone in its line, and only five of them. By <https://help.obsidian.md/callouts> and
/// <https://gohugo.io/render-hooks/blockquotes/#extended-syntax>.
pub fn turned(text: &str) -> String {
    let mut edits = Edits::default();
    for (event, at) in Parser::new(text).into_offset_iter() {
        let Event::Start(Tag::BlockQuote(_)) = event else { continue };
        // Quotes in quotes are each looked at up to the next one, and not to the end of the line.
        let quote = text.get(at.clone()).and_then(|quote| quote.strip_prefix('>')).map(str::trim_start);
        let Some(rest) = quote.filter(|rest| rest.starts_with("[!")).and_then(|rest| rest.lines().next()) else {
            continue;
        };
        let Some((kind, after)) = rest.strip_prefix("[!").and_then(|rest| rest.split_once(']')) else { continue };
        let own = kind.split('|').next().unwrap_or(kind);
        let known = KINDS.into_iter().find(|kind| kind.eq_ignore_ascii_case(own));
        let title = after.trim_start_matches(['+', '-']).trim();
        if known.is_some() && after.trim().is_empty() {
            continue;
        }
        let start = at.end - quote.map_or(0, str::len);
        let end = start + rest.len();
        let begins = text.get(..start).and_then(|before| before.rfind('\n')).map_or(0, |end| end + 1);
        let before = text.get(begins..start).unwrap_or_default().chars();
        let before: String = before.map(|c| if c == '>' || c.is_whitespace() { c } else { ' ' }).collect();
        // One without a title goes by its kind.
        let mut letters = kind.chars();
        let named = || letters.next().into_iter().flat_map(char::to_uppercase).chain(letters).collect::<String>();
        let title = if title.is_empty() && known.is_none() { named() } else { title.to_owned() };
        let first = known.map(|kind| format!("[!{kind}]")).unwrap_or_default();
        let gap = if known.is_some() && !title.is_empty() { format!("\n{before}") } else { String::new() };
        // Marks in it would end the ones around it.
        let title = if title.is_empty() || title.contains('*') { title } else { format!("**{title}**") };
        let below = if title.is_empty() { String::new() } else { format!("{title}\n{}", before.trim_end()) };
        edits.put(start..end, format!("{first}{gap}{below}"));
    }
    edits.made(text)
}
