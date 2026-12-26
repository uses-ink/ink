use unspliced::css::Num;
use unspliced::svg::ViewBox;
use unspliced::{Halt, Out, Renderable, html};

use crate::sheet::class;

/// One letter of a drawing in a terminal, as a stroke that meets those of the letters around it.
pub struct Cell(pub char);

impl Cell {
    /// As wide and as high as a letter is on its line.
    const VIEW: ViewBox = ViewBox::new(Num::whole(10), Num::whole(26));

    /// Its path; none for a blank, or for what is a letter like others.
    const fn path(&self) -> Option<&'static str> {
        Some(match self.0 {
            '╭' => "M5 26Q5 13 10 13",
            '╮' => "M0 13Q5 13 5 26",
            '╯' => "M5 0Q5 13 0 13",
            '╰' => "M5 0Q5 13 10 13",
            '─' => "M0 13H10",
            '│' => "M5 0V26",
            '┬' => "M0 13H10M5 13V26",
            '├' => "M5 0V26M5 13H10",
            '┤' => "M5 0V26M0 13H5",
            '╴' => "M0 13H5",
            '╶' => "M5 13H10",
            '•' => "M5 8.5V11.5",
            '‿' => "M1 16.5Q5 22 9 16.5",
            '^' => "M2 11.5Q5 4 8 11.5",
            _ => return None,
        })
    }
}

impl Renderable for Cell {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        let Some(path) = self.path() else { return self.0.render_to(out) };
        html! { svg.class::CELL viewBox=(Self::VIEW) preserveAspectRatio="none" aria-hidden="true" { path d=(path); } }
            .render_to(out)
    }
}

#[cfg(test)]
mod tests {
    use show::Guy;

    use super::Cell;

    #[test]
    fn every_letter_of_the_guy_who_signs_people_up_is_drawn() {
        for guy in [Guy::Waving, Guy::Cheering] {
            let bare: Vec<char> = guy.drawn().concat().chars().filter(|&one| Cell(one).path().is_none()).collect();
            assert!(bare.iter().all(|one| *one == ' '), "{guy:?}: {bare:?}");
        }
    }
}
