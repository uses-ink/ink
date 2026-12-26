use model::math::{Notation, Part};

use crate::read;

const DEPTH: usize = 32;

fn deepest<'a>(parts: impl IntoIterator<Item = &'a Part>) -> usize {
    parts.into_iter().map(depth).max().unwrap_or_default()
}

fn depth(part: &Part) -> usize {
    1 + match part {
        Part::Name(..) | Part::Number(_) | Part::Words(_) | Part::Sign(_) | Part::Space(_) | Part::Strut(_) => 0,
        Part::Row(parts) | Part::Styled(_, parts) => deepest(parts),
        Part::Fraction(fraction) => deepest([&fraction.over, &fraction.under]),
        Part::Root { of, degree } => deepest([Some(&**of), degree.as_deref()].into_iter().flatten()),
        Part::Script(script) => {
            deepest([Some(&script.of), script.low.as_ref(), script.high.as_ref()].into_iter().flatten())
        }
        Part::Table(_, rows) => deepest(rows.iter().flatten().flat_map(|cell| &cell.parts)),
    }
}

/// Operators that lean left, in brackets that nest: each alone may go to the limit, and they may not multiply.
#[test]
fn brackets_full_of_operators_go_no_deeper_than_either() {
    let mut read_some = 0;
    for operators in [1, 5, 15, 30] {
        for levels in 1..=20 {
            for (before, open, close, after) in
                [("a/", "a^(", ")", ""), ("", "(", ")", "/a"), ("", "a/(", ")", "/a"), ("a/", "sqrt(", ")", "/a")]
            {
                let (before, after) = (before.repeat(operators), after.repeat(operators));
                let text =
                    [[&before, open].concat().repeat(levels), "x".into(), [close, &after].concat().repeat(levels)];
                if let Ok(parts) = read(Notation::Typst, &text.concat(), DEPTH) {
                    read_some += 1;
                    let deep = deepest(&parts);
                    assert!(deep <= 4 * DEPTH, "{operators} of {before}{open}{close}{after} by {levels}: {deep} deep");
                }
            }
        }
    }
    assert!(read_some > 20, "only {read_some} were read");
}
