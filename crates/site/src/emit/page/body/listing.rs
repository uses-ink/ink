use look::structure;
use model::{Highlight, Piece};
use unspliced::keyword::Role;
use unspliced::{Halt, Out, Renderable, html};

use super::Pieces;
use super::room::Room;

/// A block of code, under what it is called, with the lines its writer points at set apart.
pub struct Listing<'a> {
    pub lang: Option<&'a str>,
    pub title: Option<&'a str>,
    pub highlight: &'a Highlight,
    pub code: &'a [Piece],
    /// What it is called to who cannot see it.
    pub called: &'a str,
}

impl Renderable for Listing<'_> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        let Self { lang, title, highlight, code, called } = *self;
        // A line too long for the page is scrolled to, by keys too.
        let stop = Room::code(code).stop();
        let (role, label) = (stop.and(Some(Role::Group)), stop.and(Some(title.unwrap_or(called))));
        let code = Marked { highlight, code };
        let block = html! { pre tabindex=[stop] role=[role] aria-label=[label] { code "data-lang"=[lang] { (code) } } };
        html! {
            @if let Some(title) = title {
                figure.structure::LISTING { figcaption { (title) } (block) }
            } @else {
                (block)
            }
        }
        .render_to(out)
    }
}

/// Code with some of its lines in `<mark>`.
struct Marked<'a> {
    highlight: &'a Highlight,
    code: &'a [Piece],
}

impl Marked<'_> {
    /// The code a line at a time, each line with its end.
    fn lines(&self) -> Vec<Vec<Piece>> {
        let mut lines = vec![Vec::new()];
        for Piece { token, text } in self.code {
            for part in text.split_inclusive('\n') {
                if let Some(line) = lines.last_mut() {
                    line.push(Piece { token: *token, text: part.to_owned() });
                }
                if part.ends_with('\n') {
                    lines.push(Vec::new());
                }
            }
        }
        lines.retain(|line| !line.is_empty());
        lines
    }
}

impl Renderable for Marked<'_> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        if self.highlight.is_empty() {
            return Pieces(self.code).render_to(out);
        }
        for (n, line) in self.lines().iter().enumerate() {
            if self.highlight.holds(n + 1) {
                html! { mark.structure::LINE { (Pieces(line)) } }.render_to(out)?;
            } else {
                Pieces(line).render_to(out)?;
            }
        }
        Ok(())
    }
}
