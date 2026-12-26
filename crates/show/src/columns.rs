use crate::grid;
use crate::screen::Screen;
use crate::words::Line;

/// Rows under each other, each column as wide as its widest cell and two blanks from the next.
#[derive(Debug, Clone, Default)]
pub struct Columns<const N: usize>(pub Vec<[Line; N]>);

/// The same, however many columns there are.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Rows(pub Vec<Vec<Line>>);

impl<const N: usize> Columns<N> {
    /// Rows without a tone.
    pub fn plain(rows: impl IntoIterator<Item = [String; N]>) -> Self {
        Self(rows.into_iter().map(|row| row.map(Line::from)).collect())
    }

    /// They, as this screen shows them, however wide they are.
    #[must_use]
    pub fn draw(&self, screen: &Screen) -> String {
        let rows = Rows::from(self.clone()).laid(usize::MAX);
        rows.iter().flatten().flat_map(|line| [line.draw(screen), "\n".to_owned()]).collect()
    }
}

impl<const N: usize> From<Columns<N>> for Rows {
    fn from(columns: Columns<N>) -> Self {
        Self(columns.0.into_iter().map(Vec::from).collect())
    }
}

impl Rows {
    /// The least of a cell that is worth showing when it is cut.
    const SEEN: usize = 12;

    /// The columns its rows take side by side with no letter left out.
    pub(crate) fn wants(&self) -> usize {
        Self::side(&Self::wide(&self.0, Line::least))
    }

    /// The columns that columns so wide take side by side.
    fn side(wide: &[usize]) -> usize {
        wide.iter().sum::<usize>() + usize::from(grid::EDGE) * wide.len().saturating_sub(1)
    }

    /// The lines of each row: one, its cells side by side, if that goes into so much room, or else the last cell under the
    /// others.
    pub fn laid(&self, room: usize) -> Vec<Vec<Line>> {
        let wide = Self::wide(&self.0, Line::width);
        if Self::side(&wide) <= room {
            return self.0.iter().map(|row| vec![Self::beside(row, &wide)]).collect();
        }
        self.0.iter().map(|row| Self::stacked(row)).collect()
    }

    /// A line for each row and no more: a name too long for it is cut in the middle, and so is the last cell, which is
    /// left out where too little of it would be seen.
    pub fn spared(&self, room: usize) -> Vec<Vec<Line>> {
        let short = |rows: &[Vec<Line>]| {
            let short = |row: &Vec<Line>| row.iter().take(row.len().saturating_sub(1)).cloned().collect::<Vec<_>>();
            Self::wide(&rows.iter().map(short).collect::<Vec<_>>(), Line::width)
        };
        let gap = usize::from(grid::EDGE);
        let wide = short(&self.0);
        let rest: usize = wide.iter().skip(1).map(|wide| wide + gap).sum();
        let mut rows = self.0.clone();
        for name in rows.iter_mut().filter_map(|row| row.first_mut()) {
            *name = name.cut(room.saturating_sub(rest));
        }
        let wide = short(&rows);
        let left = room.saturating_sub(wide.iter().map(|wide| wide + gap).sum());
        let lay = |mut row: Vec<Line>| {
            if let Some(last) = row.last_mut() {
                if last.width() > left && left < Self::SEEN {
                    row.pop();
                } else {
                    *last = last.cut(left);
                }
            }
            let columns = wide.iter().copied().chain([0]).collect::<Vec<_>>();
            vec![Self::beside(&row, &columns)]
        };
        rows.into_iter().map(lay).collect()
    }

    /// The lines of each row by itself: a row that is too long breaks, and the others stay side by side.
    pub fn each(&self, room: usize) -> Vec<Vec<Line>> {
        // The narrowest stay side by side, as many as fit: each is measured once, however many there are.
        let widths: Vec<Vec<usize>> = self.0.iter().map(|row| row.iter().map(Line::width).collect()).collect();
        let mut narrowest: Vec<usize> = (0..widths.len()).collect();
        narrowest.sort_by_key(|nth| widths.get(*nth).map_or(0, |row| row.iter().sum::<usize>()));
        let mut wide: Vec<usize> = Vec::new();
        let mut fits = vec![false; widths.len()];
        for nth in narrowest {
            let Some(row) = widths.get(nth) else { continue };
            let mut with = wide.clone();
            with.resize(row.len().max(with.len()), 0);
            with.iter_mut().zip(row).for_each(|(most, cell)| *most = (*cell).max(*most));
            if Self::side(&with) > room {
                break;
            }
            wide = with;
            if let Some(fits) = fits.get_mut(nth) {
                *fits = true;
            }
        }
        let lay = |(row, fits): (&Vec<Line>, &bool)| {
            if *fits {
                return vec![Self::beside(row, &wide)];
            }
            let mut lines = Self::stacked(row);
            // A row to pick is told by where it starts: a name takes one line, however long it is.
            if let Some(first) = lines.first_mut().filter(|_| row.len() > 1) {
                *first = first.cut(room);
            }
            lines
        };
        self.0.iter().zip(&fits).map(lay).collect()
    }

    /// How wide each column is, as `measure` takes a cell.
    fn wide<'r>(rows: impl IntoIterator<Item = &'r Vec<Line>>, measure: fn(&Line) -> usize) -> Vec<usize> {
        let mut wide = Vec::new();
        for row in rows {
            wide.resize(row.len().max(wide.len()), 0);
            wide.iter_mut().zip(row).for_each(|(wide, cell)| *wide = measure(cell).max(*wide));
        }
        wide
    }

    fn beside(row: &[Line], wide: &[usize]) -> Line {
        // A column is only filled up to one that has something in it.
        let mut gap = 0;
        let mut line = Line::default();
        for (cell, wide) in row.iter().zip(wide) {
            if cell.width() > 0 {
                line = if gap > 0 { line.and(" ".repeat(gap)) } else { line }.then(cell.clone());
                gap = 0;
            }
            // Nothing comes after the last, however wide it is.
            gap += wide.saturating_sub(cell.width()) + 2;
        }
        line
    }

    fn stacked(row: &[Line]) -> Vec<Line> {
        let Some((last, others)) = row.split_last() else { return Vec::new() };
        let others = others.iter().filter(|cell| cell.width() > 0).cloned();
        let first = others.reduce(|line, cell| line.and("  ").then(cell));
        let edge = if first.is_some() { "  " } else { "" };
        let last = Some(last).filter(|cell| cell.width() > 0).map(|cell| Line::from(edge).then(cell.clone()));
        let lines: Vec<Line> = first.into_iter().chain(last).collect();
        if lines.is_empty() { vec![Line::default()] } else { lines }
    }
}

#[cfg(test)]
mod tests {
    use super::{Columns, Rows};
    use crate::{Line, Screen, Tone};

    #[test]
    fn what_is_typed_is_never_cut_and_a_row_to_pick_takes_one_line_for_its_name() {
        let rows = Rows::from(Columns::plain([["rsync -r ./blog/ localhost:/".into(), "all of it".into()]]));
        let drawn = |rows: Vec<Vec<Line>>| rows[0][0].draw(&Screen::plain());
        assert_eq!(drawn(rows.laid(20)), "rsync -r ./blog/ localhost:/");
        assert_eq!(drawn(rows.each(20)), "rsync -r \u{2026}ocalhost:/");
    }

    #[test]
    fn columns_line_up_and_no_row_ends_in_blanks() {
        let rows = [["a", "one", ""], ["bcd", "", "x"], ["\u{4e16}", "three", "y"]];
        let columns = Columns::plain(rows.map(|row| row.map(str::to_owned)));
        assert_eq!(columns.draw(&Screen::plain()), "a    one\nbcd         x\n\u{4e16}   three  y\n");
    }

    #[test]
    fn a_row_that_is_too_long_breaks_alone() {
        let rows = [["1", "now", "+ a.md"], ["2", "then", "+ a-very-long-name.md"], ["3", "ago", "- b.md"]];
        let rows = super::Rows::from(Columns::plain(rows.map(|row| row.map(str::to_owned))));
        let laid = rows.each(20);
        assert_eq!(laid.iter().map(Vec::len).collect::<Vec<_>>(), [1, 2, 1]);
        assert_eq!(laid[0][0].draw(&Screen::plain()), "1  now  + a.md");
    }

    #[test]
    fn the_last_column_goes_where_there_is_no_room_for_it() {
        let rows = [["a.md", "post", "/a/"], ["b.md", "draft", "/drafts/0123456789/"]];
        let rows = super::Rows::from(Columns::plain(rows.map(|row| row.map(str::to_owned))));
        assert_eq!(rows.spared(40)[0][0].draw(&Screen::plain()), "a.md  post   /a/");
        assert_eq!(rows.spared(20)[0][0].draw(&Screen::plain()), "a.md  post   /a/");
        assert_eq!(rows.spared(20)[1][0].draw(&Screen::plain()), "b.md  draft");
        assert_eq!(rows.spared(28)[1][0].draw(&Screen::plain()), "b.md  draft  /drafts\u{2026}456789/");
    }

    #[test]
    fn a_long_name_is_cut_in_the_middle_to_one_line() {
        let rows = [["2026-05-05-a-very-long-name-of-a-post.md", "post", "/a-very-long-name-of-a-post/"]];
        let rows = super::Rows::from(Columns::plain(rows.map(|row| row.map(str::to_owned))));
        let laid = rows.spared(24);
        assert_eq!(laid[0].len(), 1);
        assert_eq!(laid[0][0].draw(&Screen::plain()), "2026-05-\u{2026}a-post.md  post");
    }

    #[test]
    fn colour_takes_no_room() {
        let columns = Columns(vec![[Tone::Good.say("ab").into(), "c".into()], ["a".into(), Line::from("d").and("e")]]);
        let drawn = columns.draw(&Screen::new(true, 80));
        assert!(drawn.contains('\u{1b}'), "{drawn:?}");
        assert_eq!(anstream::adapter::strip_str(&drawn).to_string(), "ab  c\na   de\n");
    }
}
