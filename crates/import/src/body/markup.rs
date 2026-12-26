mod around;
mod film;
mod flow;
pub mod hidden;
mod part;
mod prefix;
mod table;
mod words;

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use html5gum::{DefaultEmitter, HtmlString, Spanned, Token, Tokenizer};
use pulldown_cmark::{Event, Parser, Tag, TagEnd};
use site::Markdown;

use super::edits::Edits;
pub use around::{Around, Near};
use flow::Flow;
pub use flow::said;
use part::Part;

/// What a tag of HTML says beside its name.
type Given = BTreeMap<HtmlString, Spanned<HtmlString>>;

/// The parts of a piece of HTML, each with the bytes it is on.
pub fn tokens(html: &str) -> impl Iterator<Item = Token<usize>> {
    let mut emitter = DefaultEmitter::new_with_span();
    // What is in a script is no tag, whatever it looks like.
    emitter.naively_switch_states(true);
    Tokenizer::new_with_emitter(html, emitter).map(|Ok(token)| token)
}

/// The text with HTML written as markdown, where markdown has a way to say it. What has none stays, for the report of a build to
/// point at. What hides words stays too, by which they are held back.
pub fn turned(text: &str) -> (String, BTreeSet<String>) {
    let mut held = BTreeSet::new();
    if !text.contains('<') {
        return (text.to_owned(), held);
    }
    let mut edits = Edits::default();
    let mut line = Line { text, open: Vec::new() };
    let mut block = String::new();
    let mut code = false;
    for (event, at) in Parser::new_ext(text, Markdown::options()).into_offset_iter() {
        match event {
            Event::Start(Tag::HtmlBlock) => block.clear(),
            Event::Start(Tag::CodeBlock(_)) => code = true,
            Event::End(TagEnd::CodeBlock) => code = false,
            // One over several paragraphs is none to markdown, and was meant for one.
            Event::Text(_) if !code && opens(text, at.clone()) => {
                held.insert("<!-- -->".to_owned());
            }
            // It has no mark of a quote around it, which the text has.
            Event::Html(html) => block.push_str(&html),
            Event::End(TagEnd::HtmlBlock) => {
                held.extend(hidden::all(&block));
                apart(text, at, &Flow::of(&block), &block, &mut edits);
            }
            Event::InlineHtml(html) => {
                held.extend(hidden::all(&html));
                line.tag(at, &mut edits);
            }
            Event::End(TagEnd::Paragraph | TagEnd::Heading(_) | TagEnd::TableCell | TagEnd::Item) => line.open.clear(),
            _ => {}
        }
    }
    (edits.made(text), held)
}

/// Whether a comment opens in these words, by its own sign.
fn opens(text: &str, at: Range<usize>) -> bool {
    let comment = "<!--";
    let typed = |place: &usize| text.get(..*place).is_some_and(|before| !before.ends_with('\\'));
    let signs = text.get(at.clone()).unwrap_or_default().match_indices('<').map(|(sign, _)| at.start + sign);
    signs.filter(typed).any(|place| text.get(place..).is_some_and(|rest| rest.starts_with(comment)))
}

/// Puts a block of HTML as markdown in its place, apart from what is above and below it.
fn apart(text: &str, at: Range<usize>, new: &str, html: &str, edits: &mut Edits) {
    let whole = text.get(at.clone()).unwrap_or_default();
    let at = at.start..at.start + whole.trim_end().len();
    if new == html.trim() {
        return;
    }
    let before = text.get(..at.start).unwrap_or_default();
    let begins = before.rfind('\n').map_or(0, |end| end + 1);
    // A block in a list or a quote has what goes on with it before each line.
    let first = before.get(begins..).unwrap_or_default();
    let rest: String = first.chars().map(|c| if c == '>' || c.is_whitespace() { c } else { ' ' }).collect();
    let bare = |line: &str| line.trim_matches(['>', ' ', '\t', '\r']).is_empty();
    let above = before.get(..begins).and_then(|above| above.lines().next_back()).is_none_or(bare);
    let below = text.get(at.end..).and_then(|below| below.lines().nth(1)).is_none_or(bare);
    let gap = format!("\n{rest}");
    let (above, below) = (above || !bare(first) || new.is_empty(), below || new.is_empty());
    let line = |line: &str| if line.is_empty() { rest.trim_end().to_owned() } else { [&rest, line].concat() };
    let new = new.split('\n').enumerate().map(|(at, one)| if at == 0 { one.to_owned() } else { line(one) });
    let new = new.collect::<Vec<_>>().join("\n");
    edits.put(at, format!("{}{new}{}", if above { "" } else { &gap }, if below { "" } else { &gap }));
}

/// A line of text with tags in it.
struct Line<'a> {
    text: &'a str,
    /// Those not closed yet, each with where it is.
    open: Vec<(HtmlString, Around, Range<usize>)>,
}

impl Line<'_> {
    fn tag(&mut self, at: Range<usize>, edits: &mut Edits) {
        let text = self.text;
        // What is in one that is read whole is read with it.
        let whole = self.open.last().filter(|(_, around, _)| matches!(around, Around::Whole));
        let whole = whole.map(|(name, ..)| name.clone());
        match text.get(at.clone()).and_then(|html| tokens(html).next()) {
            Some(Token::StartTag(_)) if whole.is_some() => {}
            Some(Token::EndTag(tag)) if whole.is_some_and(|name| name != tag.name) => {}
            Some(Token::StartTag(tag)) => match Part::of(&tag.name, &tag.attributes) {
                Part::Around(around) => self.open.push((tag.name, around, at)),
                Part::Film(_) | Part::Shut => self.open.push((tag.name, Around::Whole, at)),
                Part::Unseen(words) => edits.put(at, words),
                Part::Picture(picture) => {
                    edits.put(at, picture);
                }
                part if part.vanishes() => edits.put(at.clone(), part.gap(text, &at)),
                _ => {}
            },
            Some(Token::EndTag(tag)) => {
                let Some(open) = self.open.iter().rposition(|(name, ..)| *name == tag.name) else {
                    let part = Part::of(&tag.name, &Given::new());
                    if part.vanishes() {
                        edits.put(at.clone(), part.gap(text, &at));
                    }
                    return;
                };
                let Some((_, around, start)) = self.open.drain(open..).next() else { return };
                let Some(inside) = text.get(start.end..at.start) else { return };
                match around {
                    Around::Link(to) if inside.trim().is_empty() => edits.put(start.start..at.end, to.bare()),
                    Around::Whole => {
                        let whole = start.start..at.end;
                        edits.put(whole.clone(), Flow::of(text.get(whole).unwrap_or_default()));
                    }
                    Around::Code => {
                        // Tags in it are left out, and what stands for a sign is that sign.
                        let words: String = tokens(inside).filter_map(|token| said(&token)).collect();
                        edits.put(start.start..at.end, Around::Code.wrap(&words, Near::default()));
                    }
                    around => {
                        let before = text.get(..start.start).and_then(Near::last);
                        let near = Near(before, text.get(at.end..).and_then(Near::next));
                        let (open, close) = around.sides(inside, near);
                        edits.put(start.start..start.end + open.at, open.text);
                        edits.put(start.end + close.at..at.end, close.text);
                    }
                }
            }
            _ => {}
        }
    }
}
