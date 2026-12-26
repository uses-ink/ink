use look::structure;
use model::math::{Cell, Fraction, Grid, Part, Place, Role, Script, Sign, Slant, Strike, Style};
use model::{Align, Formula};
use unspliced::context::Math;
use unspliced::keyword::{self, Form};
use unspliced::math::Level;
use unspliced::{Class, Halt, Out, Renderable, html, math};

use super::room::Room;

/// A formula, in the elements browsers have for one, and what it is called to who cannot see it.
#[derive(Clone, Copy)]
pub struct Drawn<'a>(pub &'a Formula, pub &'a str);

impl Renderable for Drawn<'_> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        let Formula { display, parts, .. } = self.0;
        if *display {
            let stop = Room::formula(self.0).stop();
            let (role, label) = (stop.and(Some(keyword::Role::Group)), stop.and(Some(self.1)));
            html! {
                span.structure::FORMULA tabindex=[stop] role=[role] aria-label=[label] {
                    math display="block" { (Parts(parts, true)) }
                }
            }
            .render_to(out)
        } else {
            html! { math { (Parts(parts, false)) } }.render_to(out)
        }
    }
}

/// Parts, and whether they are as large as on a line of their own.
struct Parts<'a>(&'a [Part], bool);

impl Renderable<Math> for Parts<'_> {
    fn render_to(&self, out: &mut Out<'_, Math>) -> Result<(), Halt> {
        self.0.iter().try_for_each(|part| One(part, self.1).render_to(out))
    }
}

/// A part as exactly one element, since a fraction and its like tell theirs apart by their place.
struct One<'a>(&'a Part, bool);

impl Renderable<Math> for One<'_> {
    fn render_to(&self, out: &mut Out<'_, Math>) -> Result<(), Halt> {
        let Self(part, display) = *self;
        match part {
            Part::Name(text, Slant::Upright) => math! { mi mathvariant="normal" { (text.as_str()) } }.render_to(out),
            Part::Name(text, _) => math! { mi { (text.as_str()) } }.render_to(out),
            Part::Number(text) => math! { mn { (text.as_str()) } }.render_to(out),
            Part::Words(text) => math! { mtext { (text.as_str()) } }.render_to(out),
            Part::Sign(sign) => Self::sign(sign, out),
            Part::Space(width) => math! { mspace width=(width); }.render_to(out),
            Part::Strut(strut) => math! { mspace height=[strut.height] depth=[strut.depth]; }.render_to(out),
            Part::Row(parts) => math! { mrow { (Parts(parts, display)) } }.render_to(out),
            Part::Fraction(fraction) => {
                let Fraction { over, under, bar } = &**fraction;
                math! { mfrac linethickness=[*bar] { (One(over, false)) (One(under, false)) } }.render_to(out)
            }
            Part::Root { of, degree: None } => math! { msqrt { (One(of, display)) } }.render_to(out),
            Part::Root { of, degree: Some(degree) } => {
                math! { mroot { (One(of, display)) (One(degree, false)) } }.render_to(out)
            }
            Part::Script(script) => Self::script(script, display, out),
            Part::Table(grid, rows) => Self::table(*grid, rows, out),
            Part::Styled(style, parts) => Self::styled(*style, parts, display, out),
        }
    }
}

impl One<'_> {
    /// Whether browsers make a sign grow when nothing is said: brackets, bars, arrows, accents and braces that lie down.
    fn grows(text: &str) -> bool {
        text.starts_with(|sign| {
            matches!(sign, '(' | ')' | '[' | ']' | '{' | '}' | '|' | '^' | '_' | '~' | '¯' | 'ˆ' | 'ˇ' | 'ˉ' | 'ˍ' | '˜'
                | '\u{300}'..='\u{36f}' | '\u{2016}' | '\u{203e}' | '\u{2190}'..='\u{21ff}' | '\u{2223}' | '\u{2225}'
                | '\u{2308}'..='\u{230b}' | '\u{2322}' | '\u{2323}' | '\u{2329}' | '\u{232a}' | '\u{23b0}'..='\u{23b5}'
                | '\u{23dc}'..='\u{23e1}' | '\u{2758}' | '\u{2772}' | '\u{2773}' | '\u{27e6}'..='\u{27ff}'
                | '\u{2900}'..='\u{2999}' | '\u{29d8}'..='\u{29db}' | '\u{29fc}' | '\u{29fd}' | '\u{2b00}'..='\u{2bff}')
        })
    }

    /// A sign. Where the scripts of a sum go is decided here and not by the browser, and which side a bracket is on is
    /// said when it does not show: a bar alone would have room around it.
    fn sign(sign: &Sign, out: &mut Out<'_, Math>) -> Result<(), Halt> {
        let Sign { text, role, stretchy, size } = sign;
        let still = matches!(role, Role::Large | Role::Small).then_some(false);
        let grows = (*stretchy || Self::grows(text)).then_some(*stretchy);
        let form = match role {
            Role::Open if !text.starts_with(['(', '[', '{', '⌈', '⌊', '⟨', '⟦']) => Some(Form::Prefix),
            Role::Close if !text.starts_with([')', ']', '}', '⌉', '⌋', '⟩', '⟧']) => Some(Form::Postfix),
            _ => None,
        };
        let size = size.as_deref().copied();
        let small = (*role == Role::Small).then_some(false);
        let even = size.is_some().then_some(true);
        math! {
            mo form=[form] stretchy=[grows] symmetric=[even] minsize=[size] maxsize=[size] largeop=[small] movablelimits=[still] { (text.as_str()) }
        }
        .render_to(out)
    }

    fn script(script: &Script, display: bool, out: &mut Out<'_, Math>) -> Result<(), Halt> {
        let Script { of, low, high, place } = script;
        let around = *place == Place::Around || *place == Place::Movable && display;
        let of = One(of, display);
        let small = |part| One(part, false);
        match (low.as_ref().map(small), high.as_ref().map(small), around) {
            (Some(low), Some(high), true) => math! { munderover { (of) (low) (high) } }.render_to(out),
            (Some(low), Some(high), false) => math! { msubsup { (of) (low) (high) } }.render_to(out),
            (Some(low), None, true) => math! { munder { (of) (low) } }.render_to(out),
            (Some(low), None, false) => math! { msub { (of) (low) } }.render_to(out),
            (None, Some(high), true) => math! { mover { (of) (high) } }.render_to(out),
            (None, Some(high), false) => math! { msup { (of) (high) } }.render_to(out),
            (None, None, _) => of.render_to(out),
        }
    }

    fn table(grid: Grid, rows: &[Vec<Cell>], out: &mut Out<'_, Math>) -> Result<(), Halt> {
        let (class, display) = match grid {
            Grid::Loose => (None, None),
            Grid::Pairs => (Some(structure::PAIRS), Some(true)),
            Grid::Wide | Grid::Lines => (None, Some(true)),
            Grid::Tight => (Some(structure::TIGHT), None),
        };
        math! {
            mtable class=(class) displaystyle=[display] {
                @for row in rows {
                    mtr { @for cell in row { mtd class=(Self::classes(cell)) { (Parts(&cell.parts, display == Some(true))) } } }
                }
            }
        }
        .render_to(out)
    }

    fn classes(cell: &Cell) -> [Option<Class>; 5] {
        let align = match cell.align {
            Align::None => None,
            Align::Left => Some(structure::LEFT),
            Align::Center => Some(structure::CENTER),
            Align::Right => Some(structure::RIGHT),
        };
        let lines = cell.lines;
        [
            align,
            lines.start.then_some(structure::LINE_START),
            lines.end.then_some(structure::LINE_END),
            lines.above.then_some(structure::LINE_ABOVE),
            lines.below.then_some(structure::LINE_BELOW),
        ]
    }

    fn styled(style: Style, parts: &[Part], display: bool, out: &mut Out<'_, Math>) -> Result<(), Halt> {
        let display = if let Style::Sized { display, .. } = style { display } else { display };
        let parts = Parts(parts, display);
        match style {
            Style::Ink(color) => math! { mstyle mathcolor=(color) { (parts) } }.render_to(out),
            Style::Paper(color) => math! { mstyle mathbackground=(color) { (parts) } }.render_to(out),
            Style::Struck(Strike::Up) => math! { mrow.structure::STRUCK_UP { (parts) } }.render_to(out),
            Style::Struck(Strike::Down) => math! { mrow.structure::STRUCK_DOWN { (parts) } }.render_to(out),
            Style::Struck(Strike::Cross) => {
                math! { mrow.structure::STRUCK_UP { mrow.structure::STRUCK_DOWN { (parts) } } }.render_to(out)
            }
            Style::Framed => math! { mrow.structure::FRAMED { (parts) } }.render_to(out),
            Style::Overlined => math! { mrow.structure::LINE_ABOVE { (parts) } }.render_to(out),
            Style::Underlined => math! { mrow.structure::LINE_BELOW { (parts) } }.render_to(out),
            Style::Sized { display, level } => {
                math! { mstyle displaystyle=(display) scriptlevel=(Level::At(level)) { (parts) } }.render_to(out)
            }
        }
    }
}
