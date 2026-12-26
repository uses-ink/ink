//! Parts as short text, so that a test says on one line what a formula is read as.

use std::fmt::{Display, Formatter, Result, Write as _};

use model::Align;
use model::math::{Cell, Fraction, Grid, Part, Place, Role, Script, Sign, Slant, Style};
use unspliced::context::Math;
use unspliced::{Renderable, math};

/// Parts, a space between two.
pub struct Shown<'a>(pub &'a [Part]);

impl Display for Shown<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        for (at, part) in self.0.iter().enumerate() {
            if at > 0 {
                f.write_char(' ')?;
            }
            One(part).fmt(f)?;
        }
        Ok(())
    }
}

/// A length or a colour as CSS has it.
fn css(value: &impl Renderable<Math>) -> String {
    math! { mrow { (value) } }.to_string().replace("<mrow>", "").replace("</mrow>", "")
}

struct One<'a>(&'a Part);

impl Display for One<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self.0 {
            Part::Name(text, Slant::Usual) | Part::Number(text) => f.write_str(text),
            Part::Name(text, Slant::Upright) => write!(f, "up:{text}"),
            Part::Name(text, Slant::Function) => write!(f, "fn:{text}"),
            Part::Words(text) => write!(f, "\"{}\"", text.replace('\u{a0}', "~")),
            Part::Sign(sign) => sign_of(sign, f),
            Part::Space(width) => write!(f, "room:{}", css(width)),
            Part::Strut(strut) => {
                f.write_str("strut")?;
                [strut.height, strut.depth].iter().try_for_each(|length| match length {
                    Some(length) => write!(f, ":{}", css(length)),
                    None => f.write_char(':'),
                })
            }
            Part::Row(parts) => write!(f, "[{}]", Shown(parts)),
            Part::Fraction(fraction) => {
                let Fraction { over, under, bar } = &**fraction;
                match bar {
                    None => f.write_str("frac")?,
                    Some(bar) if bar.dim().num().thousandths() == 0 => f.write_str("stack")?,
                    Some(bar) => write!(f, "frac:{}", css(bar))?,
                }
                write!(f, "({}, {})", One(over), One(under))
            }
            Part::Root { of, degree: None } => write!(f, "root({})", One(of)),
            Part::Root { of, degree: Some(degree) } => write!(f, "root({}, {})", One(of), One(degree)),
            Part::Script(script) => script_of(script, f),
            Part::Table(grid, rows) => table_of(*grid, rows, f),
            Part::Styled(style, parts) => match style {
                Style::Ink(color) => write!(f, "ink:{}({})", css(color), Shown(parts)),
                Style::Paper(color) => write!(f, "paper:{}({})", css(color), Shown(parts)),
                Style::Struck(strike) => write!(f, "struck:{strike:?}({})", Shown(parts)),
                Style::Framed => write!(f, "framed({})", Shown(parts)),
                Style::Overlined => write!(f, "over({})", Shown(parts)),
                Style::Underlined => write!(f, "under({})", Shown(parts)),
                Style::Sized { display, level } => {
                    write!(f, "{}:{level}({})", if *display { "large" } else { "small" }, Shown(parts))
                }
            },
        }
    }
}

fn sign_of(sign: &Sign, f: &mut Formatter<'_>) -> Result {
    let Sign { text, role, stretchy, size } = sign;
    f.write_str(match role {
        Role::Binary => "bin:",
        Role::Relation => "rel:",
        Role::Large => "large:",
        Role::Small => "small:",
        Role::Open => "open:",
        Role::Close => "close:",
        Role::Plain => "",
    })?;
    f.write_str(text)?;
    match (stretchy, size) {
        (_, Some(size)) => write!(f, "!{}", css(&**size)),
        (true, None) => f.write_char('!'),
        (false, None) => Ok(()),
    }
}

fn script_of(script: &Script, f: &mut Formatter<'_>) -> Result {
    let Script { of, low, high, place } = script;
    f.write_str(match place {
        Place::Beside => "beside(",
        Place::Around => "around(",
        Place::Movable => "movable(",
    })?;
    One(of).fmt(f)?;
    low.iter().try_for_each(|low| write!(f, " _{}", One(low)))?;
    high.iter().try_for_each(|high| write!(f, " ^{}", One(high)))?;
    f.write_char(')')
}

fn table_of(grid: Grid, rows: &[Vec<Cell>], f: &mut Formatter<'_>) -> Result {
    write!(f, "{}(", format!("{grid:?}").to_lowercase())?;
    for (at, row) in rows.iter().enumerate() {
        f.write_str(if at > 0 { " ; " } else { "" })?;
        for (at, cell) in row.iter().enumerate() {
            f.write_str(if at > 0 { " & " } else { "" })?;
            f.write_str(match cell.align {
                Align::None => "",
                Align::Left => "<",
                Align::Center => "=",
                Align::Right => ">",
            })?;
            let lines = cell.lines;
            for (drawn, mark) in [(lines.above, '¯'), (lines.start, '['), (lines.end, ']'), (lines.below, '_')] {
                if drawn {
                    f.write_char(mark)?;
                }
            }
            Shown(&cell.parts).fmt(f)?;
        }
    }
    f.write_char(')')
}
