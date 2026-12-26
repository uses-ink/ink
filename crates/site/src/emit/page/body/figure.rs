use model::{Called, Inline, Link};
use unspliced::{Halt, Out, Renderable, html};

use super::Shown;
use super::inline::Anchored;
use super::shot::Shot;
use crate::emit::flow::Flow;

/// A picture with a title that stands alone in its paragraph: the title is read under it, where a tooltip would hide it
/// from anyone without a mouse.
pub struct Figure<'a> {
    /// The link around it, with its own title and what it is called.
    link: Option<(&'a Link, Option<&'a str>, Option<&'a Called>)>,
    target: &'a Link,
    alt: &'a str,
    caption: &'a str,
    shown: &'a Shown<'a>,
    around: Flow,
}

impl<'a> Figure<'a> {
    /// The figure these make, when they are one such picture, or one in a link.
    pub fn of(inlines: &'a [Inline<Link>], shown: &'a Shown<'a>, around: Flow) -> Option<Self> {
        let [one] = inlines else { return None };
        let (link, one) = match one {
            Inline::Link { target, title, name, text } => match text.as_slice() {
                [inside] => (Some((target, title.as_deref(), name.as_ref())), inside),
                _ => return None,
            },
            picture => (None, picture),
        };
        let Inline::Picture { target, alt, title: Some(caption) } = one else { return None };
        // A picture that is not there is its words, which have no caption to stand under.
        matches!(target, Link::Route(..) | Link::Web(_)).then_some(Self { link, target, alt, caption, shown, around })
    }
}

impl Renderable for Figure<'_> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        let Self { link, target, alt, caption, shown, around } = *self;
        let shot = Shot { target, alt, title: None, shown, linked: link.is_some() };
        html! {
            figure {
                @if let Some((to, title, name)) = link {
                    (Anchored { target: to, title, name, shown, bare: false, text: shot })
                } @else {
                    (shot)
                }
                figcaption dir=[around.turn([caption])] { (caption) }
            }
        }
        .render_to(out)
    }
}
