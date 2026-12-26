use unicode_width::UnicodeWidthStr as _;

use super::{Page, Part, Set, Space, Text};
use crate::bars::Chart;
use crate::columns::Rows;
use crate::guy::Guy;
use crate::words::Line;

/// A piece of a page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    Line(Line),
    Gap,
    /// Where the eye is meant to start: the next line.
    Here,
    Guy(Guy, [Line; Guy::SAYS]),
    Rows {
        rows: Rows,
        /// Whether they belong to the line above them.
        under: bool,
        /// Whether something can be done with each.
        pick: bool,
    },
    /// Rows of one line each that belong to the line above them, whose last cell can be cut or done without.
    Listed {
        rows: Rows,
        /// Whether something can be done with each.
        pick: bool,
    },
    /// Whole lines that another program has drawn.
    Drawn(String),
    Chart(Box<Chart>),
    /// Two pages next to each other.
    Beside([Page; 2]),
}

impl Block {
    pub fn set(&self, space: Space, picks: &mut usize, lines: &mut Vec<Set>) {
        let mut add = |edge, text, pick| lines.push(Set { parts: vec![Part { edge, text }], pick, here: false });
        match self {
            Self::Line(line) => add(Page::EDGE, Text::Line(line.clone()), None),
            Self::Gap => add(0, Text::Line(Line::default()), None),
            // Told by the page, which knows what comes after.
            Self::Here => {}
            Self::Drawn(text) => {
                text.lines().for_each(|line| add(Page::EDGE, Text::Drawn(line.to_owned()), None));
            }
            Self::Guy(guy, says) => {
                let beside = guy.saying(says.clone(), space.blink);
                let room = space.width.saturating_sub(Page::EDGE);
                if !space.few && beside.iter().all(|line| line.width() <= room) {
                    for line in beside {
                        add(Page::EDGE, Text::Line(line), None);
                    }
                } else {
                    let says = says.iter().filter(|line| line.width() > 0);
                    says.for_each(|line| add(Page::EDGE, Text::Line(line.clone()), None));
                }
            }
            Self::Chart(chart) if space.few => {
                add(Page::EDGE, Text::Line(chart.line(space.width.saturating_sub(Page::EDGE))), None);
            }
            Self::Chart(chart) => {
                for line in chart.lines(space.width.saturating_sub(Page::EDGE)) {
                    add(Page::EDGE, Text::Line(line), None);
                }
            }
            Self::Beside(pages) => Self::beside(pages, space, picks, lines),
            Self::Rows { rows, under, pick } => {
                let edge = if *under { 2 * Page::EDGE } else { Page::EDGE };
                let room = space.width.saturating_sub(edge);
                // Where one picks, a long row breaks by itself: the list stays short.
                let laid = if *pick { rows.each(room) } else { rows.laid(room) };
                Self::put(laid, edge, pick.then_some(picks), lines);
            }
            Self::Listed { rows, pick } => {
                let edge = 2 * Page::EDGE;
                let laid = rows.spared(space.width.saturating_sub(edge));
                Self::put(laid, edge, pick.then_some(picks), lines);
            }
        }
    }

    /// The lines of each row, which all pick it where rows are picked from.
    fn put(rows: Vec<Vec<Line>>, edge: usize, mut picks: Option<&mut usize>, lines: &mut Vec<Set>) {
        for row in rows {
            let pick = picks.as_deref_mut().map(|picks| {
                *picks += 1;
                *picks - 1
            });
            let set = |text| Set { parts: vec![Part { edge, text: Text::Line(text) }], pick, here: false };
            lines.extend(row.into_iter().map(set));
        }
    }

    /// The columns it takes where nothing of it is cut or broken; a chart is as wide as it is let be.
    pub fn wants(&self, space: Space) -> usize {
        let edge = Page::EDGE;
        match self {
            Self::Line(line) => edge + line.least(),
            Self::Gap | Self::Here => 0,
            Self::Drawn(text) => {
                let drawn = text.lines().map(|line| anstream::adapter::strip_str(line).to_string().width());
                edge + drawn.max().unwrap_or(0)
            }
            Self::Guy(guy, says) => {
                let beside = guy.saying(says.clone(), space.blink);
                edge + beside.iter().map(Line::width).max().unwrap_or(0)
            }
            Self::Chart(chart) => edge + chart.least(),
            Self::Beside([left, right]) => left.wants(space) + Page::GAP + right.wants(space),
            Self::Rows { rows, under, .. } => rows.wants() + if *under { 2 * edge } else { edge },
            Self::Listed { rows, .. } => rows.wants() + 2 * edge,
        }
    }

    /// Two pages next to each other: in halves, or else the right one as wide as it is and the left one in what remains;
    /// under each other where there is not room for what both take.
    fn beside(pages: &[Page; 2], space: Space, picks: &mut usize, lines: &mut Vec<Set>) {
        let [left, right] = pages;
        // Neither is pressed into less than it takes: a cut name says less, and a broken command cannot be copied.
        let (first, second) = (left.wants(space) + Page::GAP, right.wants(space));
        let fit = space.width >= Page::TWO && first + second <= space.width;
        let half = space.width / 2;
        let at = fit.then(|| {
            let rest = space.width - second;
            if first <= half { half.min(rest) } else { rest }
        });
        let mut both = match at {
            Some(at) => [
                left.set(Space { width: at - Page::GAP, ..space }),
                right.set(Space { width: space.width - at, ..space }),
            ],
            None => [left, right].map(|page| page.set(space)),
        };
        for set in &mut both {
            let last = set.iter().filter_map(|line| line.pick).max();
            set.iter_mut().filter_map(|line| line.pick.as_mut()).for_each(|pick| *pick += *picks);
            *picks += last.map_or(0, |last| last + 1);
        }
        let [mut left, mut right] = both;
        let blank = Set { parts: Vec::new(), pick: None, here: false };
        let Some(at) = at else {
            if !left.is_empty() && !right.is_empty() {
                left.push(blank);
            }
            lines.append(&mut left);
            lines.append(&mut right);
            return;
        };
        right.iter_mut().flat_map(|line| &mut line.parts).for_each(|part| part.edge += at);
        let tall = left.len().max(right.len());
        left.resize(tall, blank.clone());
        right.resize(tall, blank);
        lines.extend(left.into_iter().zip(right).map(|(left, right)| Set {
            parts: left.parts.into_iter().chain(right.parts).collect(),
            pick: left.pick.or(right.pick),
            here: left.here || right.here,
        }));
    }
}
