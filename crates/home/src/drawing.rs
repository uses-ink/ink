use unspliced::css::{Color, Num, Prop, Value};
use unspliced::keyword::PreserveAspectRatio;
use unspliced::svg::ViewBox;
use unspliced::{Class, Id, Render, Url, html};

use crate::sheet::class;

/// One thing drawn by hand, as `cargo xtask draw` keeps it.
#[derive(Debug, Clone, Copy)]
pub struct Drawing {
    /// The part of the paper it is on.
    pub view: ViewBox,
    /// Whether it is crayon, with the paper showing through.
    pub grain: bool,
    /// What it is made of, the first at the back.
    pub strokes: &'static [Stroke],
}

/// One move of the hand.
#[derive(Debug, Clone, Copy)]
pub struct Stroke {
    /// Its path, as SVG writes it.
    pub path: &'static str,
    /// Its colour.
    pub tone: Tone,
    /// How wide the line is; none for a filled shape.
    pub width: Option<Num>,
    /// Whether it is the ground the little guy stands on.
    pub ground: bool,
}

/// A colour of the page, which knows light from dark; `sheet/page.rs` declares each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Ink,
    Sheet,
    Soft,
    Sun,
    Lead,
    Bubble,
    Sky,
    Tomato,
    Grass,
    Good,
}

/// The grain of a crayon, once on each page that draws with one.
const GRAIN: Id = Id::new("crayon");

impl Drawing {
    /// Itself on a page, `class` saying how large and where.
    pub fn shown(&'static self, class: Class) -> impl Render {
        self.fitted(class, PreserveAspectRatio::XMidYMidMeet)
    }

    /// Itself behind or under something, pulled to its size.
    pub fn stretched(&'static self, class: Class) -> impl Render {
        self.fitted(class, PreserveAspectRatio::None)
    }

    fn fitted(&'static self, class: Class, fit: PreserveAspectRatio) -> impl Render {
        let filter = self.grain.then(|| Url::to(GRAIN).value());
        html! {
            svg class=(class) viewBox=(self.view) preserveAspectRatio=(fit) aria-hidden="true" {
                g filter=[filter] {
                    @for Stroke { path, tone, width, .. } in self.strokes {
                        @if let Some(width) = width {
                            path d=(*path) fill="none" stroke=(tone.paint()) stroke-width=(*width) vector-effect="non-scaling-stroke";
                        } @else {
                            path d=(*path) fill=(tone.paint());
                        }
                    }
                }
            }
        }
    }
}

impl Drawing {
    /// Itself as a picture file, on the paper of the crayon look, in the colours that `shade` gives its tones.
    pub fn file(&self, shade: fn(Tone) -> u32) -> String {
        html! {
            svg xmlns viewBox=(self.view) {
                rect width="100%" height="100%" fill=(Color::hex(shade(Tone::Sheet)));
                @for Stroke { path, tone, width, .. } in self.strokes {
                    @let colour = Color::hex(shade(*tone));
                    @if let Some(width) = width {
                        path d=(*path) fill="none" stroke=(colour) stroke-width=(*width);
                    } @else {
                        path d=(*path) fill=(colour);
                    }
                }
            }
        }
        .html()
    }
}

impl Tone {
    /// What it is on light paper, for a picture that no sheet reaches.
    pub const fn light(self) -> u32 {
        match self {
            Self::Ink | Self::Lead => 0x2a_25_21,
            Self::Sheet => 0xfb_f7_ee,
            Self::Soft => 0x6e_65_5b,
            Self::Sun => 0xf6_c4_3d,
            Self::Bubble => 0xf3_9b_c2,
            Self::Sky => 0x73_bd_f0,
            Self::Tomato => 0xee_6a_50,
            Self::Grass => 0x7f_cb_79,
            Self::Good => 0x2b_75_30,
        }
    }

    /// What it is on dark paper.
    pub const fn dark(self) -> u32 {
        match self {
            Self::Ink | Self::Lead => 0xef_ea_e0,
            Self::Sheet => 0x1d_1a_17,
            Self::Soft => 0xaa_a3_97,
            Self::Sun => 0xf2_d3_6b,
            Self::Bubble => 0xf2_a9_c9,
            Self::Sky => 0x8c_ca_f2,
            Self::Tomato => 0xf0_8a_74,
            Self::Grass | Self::Good => 0x9a_d6_94,
        }
    }

    /// Its variable, as a paint.
    fn paint(self) -> Value<'static> {
        Value::Var(match self {
            Self::Ink => Prop::custom("--ink"),
            Self::Sheet => Prop::custom("--sheet"),
            Self::Soft => Prop::custom("--soft"),
            Self::Sun => Prop::custom("--sun"),
            Self::Lead => Prop::custom("--lead"),
            Self::Bubble => Prop::custom("--bubble"),
            Self::Sky => Prop::custom("--sky"),
            Self::Tomato => Prop::custom("--tomato"),
            Self::Grass => Prop::custom("--grass"),
            Self::Good => Prop::custom("--good"),
        })
    }
}

/// The little guy: still until the script wakes him.
#[derive(Debug, Clone, Copy)]
pub struct Guy {
    /// What the script calls him.
    pub name: &'static str,
    /// His pose, as `rig.js` names it.
    pub pose: &'static str,
    /// The same pose, drawn.
    pub drawing: &'static Drawing,
    /// Whether he stands on some ground of his own.
    pub ground: bool,
}

impl Guy {
    /// Himself on a page, `class` saying how large and where.
    pub fn shown(self, class: Class) -> impl Render {
        let Self { name, pose, drawing, ground } = self;
        let footing = if ground { "own" } else { "none" };
        html! {
            svg class=(class) viewBox=(drawing.view) aria-hidden="true" data-guy=(name) data-rig=(pose) data-ground=(footing) {
                g {
                    @for Stroke { path, tone, .. } in drawing.strokes.iter().filter(move |stroke| ground || !stroke.ground) {
                        path d=(*path) fill=(tone.paint());
                    }
                }
            }
        }
    }
}

/// What lets the paper show through a crayon.
pub fn grain() -> impl Render {
    html! {
        svg.class::GRAIN width="0" height="0" aria-hidden="true" {
            filter id=(GRAIN) x="-10%" y="-10%" width="120%" height="120%" {
                feTurbulence type="fractalNoise" baseFrequency="1.1" numOctaves="2" seed="4" result="grain";
                feColorMatrix in="grain" type="matrix" result="wax" values="0 0 0 0 0  0 0 0 0 0  0 0 0 0 0  3.6 0 0 0 -0.95";
                feComposite in="SourceGraphic" in2="wax" operator="in" result="waxy";
                feTurbulence type="fractalNoise" baseFrequency="0.035" numOctaves="2" seed="9" result="warp";
                feDisplacementMap in="waxy" in2="warp" scale="2.5" xChannelSelector="R" yChannelSelector="G";
            }
        }
    }
}
