use std::collections::{BTreeMap, BTreeSet, VecDeque, btree_map::Entry};

use model::{Cite, Diagnostic, Doc, Footnote, Problem, Turn};
use unicase::UniCase;

use super::frame::Block;
use crate::markdown::{Ref, Spot};

/// The label of a footnote, as a citation holds it until the document is whole. Only then is it known which
/// citations are on the page, and so which footnotes get a number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Label(usize);

/// The footnotes of a document while it is read.
#[derive(Default)]
pub struct Footnotes {
    /// By text, in any case: `[^Gear]` cites `[^gear]`, as pulldown-cmark reads them.
    labels: BTreeMap<UniCase<String>, Label>,
    written: BTreeMap<Label, Written>,
    twice: Vec<Diagnostic>,
    /// Those cited where no citation can stand.
    lost: BTreeSet<Label>,
    /// Where the text has what may be a citation of a footnote no one wrote, by label as written.
    maybe: BTreeMap<String, VecDeque<Spot>>,
    /// The last bracket that opened in the text and what followed it so far.
    bracket: Option<(Spot, String)>,
}

/// A footnote's text, and where it is.
struct Written {
    label: String,
    spot: Spot,
    blocks: Vec<Block>,
}

impl Footnotes {
    /// The label written like this.
    pub fn label(&mut self, text: &str) -> Label {
        let next = Label(self.labels.len());
        *self.labels.entry(UniCase::new(text.to_owned())).or_insert(next)
    }

    /// A citation of it is left out, so it is not for want of one that it has no number.
    pub fn lose(&mut self, label: Label) {
        self.lost.insert(label);
    }

    /// Looks for what would be a citation if there were a footnote to it. It comes in pieces: `[`, `^`, `label`, `]`.
    pub fn look(&mut self, piece: &str, spot: Spot) {
        match (piece, &mut self.bracket) {
            ("[", bracket) => *bracket = Some((spot, String::new())),
            ("]", bracket) => {
                let Some((start, inside)) = bracket.take() else { return };
                // A label holds no space, so one whose brackets stand on two lines cites nothing.
                if let Some(label) = inside.strip_prefix('^').filter(|_| spot.line == start.line) {
                    let whole = Spot { end: spot.end, ..start };
                    self.maybe.entry(label.to_owned()).or_default().push_back(whole);
                }
            }
            (_, Some((_, inside))) => inside.push_str(piece),
            (_, None) => {}
        }
    }

    /// Keeps a footnote's text; the first of two with one label wins.
    pub fn write(&mut self, label: String, spot: Spot, blocks: Vec<Block>) {
        let key = self.label(&label);
        match self.written.entry(key) {
            Entry::Vacant(free) => {
                free.insert(Written { label, spot, blocks });
            }
            Entry::Occupied(_) => self.twice.push(Diagnostic::on(spot.line, Problem::FootnoteTwice { label })),
        }
    }

    /// The document of these blocks, every citation numbered in reading order, those inside the footnotes after
    /// those in the text. A footnote nothing on the page cites is left out.
    pub fn number(self, blocks: Vec<Block>) -> (Doc<Ref>, Vec<Diagnostic>) {
        let mut numbers = Numbers { written: self.written, cited: BTreeMap::new(), next: VecDeque::new() };
        let mut doc = Doc { blocks: Block::turned(blocks, &mut numbers), notes: Vec::new() };
        while let Some(Written { label, blocks, .. }) = numbers.next.pop_front() {
            doc.notes.push(Footnote { label, blocks: Block::turned(blocks, &mut numbers) });
        }
        let unused = numbers
            .written
            .into_iter()
            .filter(|(label, _)| !self.lost.contains(label))
            .map(|(_, note)| Diagnostic::on(note.spot.line, Problem::FootnoteUnused { label: note.label }));
        let mut maybe = self.maybe;
        let missing = Self::missing(&doc).map(|label| {
            let spot = maybe.get_mut(&label).and_then(VecDeque::pop_front);
            let problem = Problem::FootnoteMissing { label };
            match spot {
                Some(spot) => spot.note(problem),
                None => problem.into(),
            }
        });
        let notes = unused.chain(missing).chain(self.twice).collect();
        (doc, notes)
    }

    /// The labels cited in the text that no footnote has.
    fn missing(doc: &Doc<Ref>) -> impl Iterator<Item = String> + '_ {
        let lines = doc.all().flat_map(model::Block::lines);
        lines.flat_map(model::Inline::deep).flat_map(|inline| match inline {
            model::Inline::Text(text) => Self::unwritten(text).collect(),
            _ => Vec::new(),
        })
    }

    /// Every `[^label]` left in a text. pulldown-cmark makes a citation only of a label some footnote has, and
    /// tells nobody about the others, so one still in the text was never written.
    fn unwritten(text: &str) -> impl Iterator<Item = String> + '_ {
        text.split("[^")
            .skip(1)
            .filter_map(|rest| rest.split_once(']').map(|(label, _)| label))
            .filter(|label| !label.is_empty() && !label.contains(char::is_whitespace))
            .map(str::to_owned)
    }
}

/// Numbers citations as it meets them.
struct Numbers {
    /// The footnotes nothing cited yet.
    written: BTreeMap<Label, Written>,
    /// The last citation of every label cited.
    cited: BTreeMap<Label, Cite>,
    /// The footnotes cited whose own text is still to be numbered, by number.
    next: VecDeque<Written>,
}

impl Turn<Ref, Label> for Numbers {
    type Target = Ref;
    type Note = Cite;

    fn target(&mut self, target: Ref) -> Ref {
        target
    }

    fn note(&mut self, label: Label) -> Cite {
        let number = self.cited.len() + 1;
        let cite = self.cited.entry(label).and_modify(|cite| cite.nth += 1).or_insert(Cite { number, nth: 1 });
        self.next.extend(self.written.remove(&label));
        *cite
    }
}
