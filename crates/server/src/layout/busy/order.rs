use std::cmp::Reverse;
use std::collections::BTreeSet;

use super::model::State;
use super::work::{Act, Answer, Line};

/// One act, from the line it began at to the one it was answered at, if it was.
struct Span<'a> {
    act: &'a Act,
    from: usize,
    to: Option<(usize, Answer)>,
}

/// Whether what was done to `who` leads from one state to the other, in an order in which nothing comes before what was
/// answered when it began. What was never answered may be done in it or not.
pub fn explains(from: &State, lines: &[Line], who: &str, to: &State) -> bool {
    let spans: Vec<_> = lines
        .iter()
        .enumerate()
        .filter_map(|(at, line)| match line {
            Line::Begun { who: whose, id, act } if whose == who => {
                let end = lines.iter().enumerate().find_map(|(at, line)| match line {
                    Line::Ended { id: ended, answer, .. } if ended == id => Some((at, *answer)),
                    _ => None,
                });
                Some(Span { act, from: at, to: end })
            }
            _ => None,
        })
        .collect();
    let all =
        spans.iter().enumerate().filter(|(_, span)| span.to.is_some()).fold(0_u128, |all, (nth, _)| all | 1 << nth);
    // Their desk is shut some time before they are gone.
    let leaves = |span: &Span| {
        let ends = |span: &Span| span.to.map_or(usize::MAX, |(at, _)| at);
        spans.iter().any(|other| *other.act == Act::Leave && other.from < ends(span) && span.from < ends(other))
    };
    // Who comes after that and before they are gone gets a new one, once for each time they leave.
    let shut: Vec<_> =
        spans.iter().enumerate().filter(|(_, span)| *span.act == Act::Leave).map(|(nth, _)| nth).collect();
    let wanted = to.texts();
    let sends: Vec<(usize, &str)> = spans
        .iter()
        .enumerate()
        .filter_map(|(nth, span)| match span.act {
            Act::Send { text, .. } => Some((nth, text.as_str())),
            _ => None,
        })
        .collect();
    let (mut seen, mut left) = (BTreeSet::new(), vec![(0_u128, from.clone())]);
    while let Some((done, state)) = left.pop() {
        if done & all == all && state.is(to) {
            return true;
        }
        let open = |nth: usize| done & (1 << nth) == 0;
        let ends = spans.iter().enumerate().filter(|(nth, _)| open(*nth)).filter_map(|(_, span)| span.to);
        let first = ends.map(|(at, _)| at).min().unwrap_or(usize::MAX);
        let mut next = Vec::new();
        for (nth, leave) in shut.iter().enumerate().map(|(nth, leave)| (spans.len() + nth, *leave)) {
            if open(nth) && open(leave) && spans[leave].from < first {
                let mut state = state.clone();
                state.again();
                next.push((done | 1 << nth, state));
            }
        }
        let mut free: Vec<_> = spans.iter().enumerate().filter(|(nth, span)| open(*nth) && span.from < first).collect();
        // The last is looked at first, and what was answered first was most likely done first.
        free.sort_by_key(|(_, span)| Reverse(span.to.map_or(usize::MAX, |(at, _)| at)));
        for (nth, span) in free {
            let after = state.after(span.act, span.to.map(|(_, answer)| answer), leaves(span));
            next.extend(after.into_iter().map(|state| (done | 1 << nth, state)));
        }
        // What nothing says any more is never said again, for no two send the same.
        next.retain(|(done, state)| {
            let texts = state.texts();
            wanted.iter().all(|text| {
                texts.contains(text) || sends.iter().any(|(nth, sent)| sent == text && done & (1 << nth) == 0)
            })
        });
        left.extend(next.into_iter().filter(|next| seen.insert(next.clone())));
    }
    false
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{Act, Answer, Line, State, explains};

    fn state(files: &[(&str, &str)], before: &[&[(&str, &str)]]) -> State {
        let folder = |files: &[(&str, &str)]| -> BTreeMap<String, String> {
            files.iter().map(|(path, text)| ((*path).to_owned(), (*text).to_owned())).collect()
        };
        let before = before.iter().map(|files| folder(files)).collect();
        State { gone: None, files: folder(files), before, raised: false, due: true }
    }

    fn begun(id: &str, text: &str) -> Line {
        let act = Act::Send { path: "a".to_owned(), text: text.to_owned() };
        Line::Begun { who: "wren".to_owned(), id: id.to_owned(), act }
    }

    fn ended(id: &str) -> Line {
        Line::Ended { who: "wren".to_owned(), id: id.to_owned(), answer: Answer::Done, why: String::new() }
    }

    #[test]
    fn what_was_answered_is_there_and_what_was_not_may_be() {
        let (from, to) = (state(&[], &[]), |text| state(&[("a", text)], &[&[]]));
        let one_then_two = [begun("1", "one"), ended("1"), begun("2", "two"), ended("2")];
        assert!(explains(&from, &one_then_two, "wren", &to("two")));
        assert!(!explains(&from, &one_then_two, "wren", &to("one")), "the second was answered later");
        assert!(!explains(&from, &one_then_two, "wren", &from), "both were answered");
        assert!(!explains(&from, &one_then_two, "robin", &to("two")), "they are another's");
        let at_once = [begun("1", "one"), begun("2", "two"), ended("2"), ended("1")];
        assert!(["one", "two"].iter().all(|text| explains(&from, &at_once, "wren", &to(text))));
        let cut = [begun("1", "one"), ended("1"), begun("2", "two")];
        assert!(["one", "two"].iter().all(|text| explains(&from, &cut, "wren", &to(text))));
        let undue = State { due: false, ..to("two") };
        assert!(!explains(&from, &one_then_two, "wren", &undue), "nobody would build it");
    }
}
