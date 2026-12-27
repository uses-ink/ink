use model::{Inline, Link};
use unspliced::{Halt, Out, Renderable, html};

use super::Shown;
use super::figure::Figure;
use super::inline::Inlines;
use crate::emit::flow::Flow;

/// The pictures of folders where a line names those, as if each had been named: one below the other, the title of a folder
/// under its last. One that has none is its words.
pub struct Album<'a> {
    line: &'a [Inline<Link>],
    shown: &'a Shown<'a>,
    around: Flow,
}

impl<'a> Album<'a> {
    /// The album this line is, when it is one.
    pub fn of(line: &'a [Inline<Link>], shown: &'a Shown<'a>, around: Flow) -> Option<Self> {
        let album = |inline: &Inline<Link>| matches!(inline, Inline::Picture { target: Link::Album(_), .. });
        line.iter().any(album).then_some(Self { line, shown, around })
    }

    fn each(&self, inline: &Inline<Link>, out: &mut Out<'_>) -> Result<(), Halt> {
        let Inline::Picture { target: Link::Album(routes), alt, title } = inline else {
            let named = matches!(inline, Inline::Picture { alt, .. } if !alt.trim().is_empty());
            let line = std::slice::from_ref(inline);
            return html! { @if named { p { (Inlines(line, self.shown)) } } }.render_to(out);
        };
        for (n, route) in routes.iter().enumerate() {
            let number = (self.shown.words.photo)(n + 1, routes.len());
            let alt = if alt.trim().is_empty() { number } else { format!("{}, {number}", alt.trim()) };
            let title = title.clone().filter(|_| n + 1 == routes.len());
            let line = [Inline::Picture { target: Link::Route(route.clone(), None), alt, title }];
            html! {
                @if let Some(figure) = Figure::of(&line, self.shown, self.around) { (figure) } @else { p { (Inlines(&line, self.shown)) } }
            }
            .render_to(out)?;
        }
        Ok(())
    }
}

impl Renderable for Album<'_> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        self.line.iter().try_for_each(|inline| self.each(inline, out))
    }
}
