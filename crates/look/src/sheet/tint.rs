use model::Tint;
use unspliced::css::Color;

const fn tint(tint: Tint) -> Color {
    let [red, green, blue] = tint.rgb();
    Color::rgb(red, green, blue)
}

const BLACK: Color = tint(Tint::Black);
const GREY: Color = tint(Tint::Grey);
const WHITE: Color = tint(Tint::White);
const RED: Color = tint(Tint::Red);
const ORANGE: Color = tint(Tint::Orange);
const YELLOW: Color = tint(Tint::Yellow);
const GREEN: Color = tint(Tint::Green);
const TEAL: Color = tint(Tint::Teal);
const BLUE: Color = tint(Tint::Blue);
const PURPLE: Color = tint(Tint::Purple);
const PINK: Color = tint(Tint::Pink);

unspliced::css! {
    #[unscoped]
    pub mod sheet;

    .tint-black { background-color: color-mix(in srgb, (BLACK) 30%, var(--bg)); }
    .tint-grey { background-color: color-mix(in srgb, (GREY) 30%, var(--bg)); }
    .tint-white { background-color: color-mix(in srgb, (WHITE) 30%, var(--bg)); }
    .tint-red { background-color: color-mix(in srgb, (RED) 30%, var(--bg)); }
    .tint-orange { background-color: color-mix(in srgb, (ORANGE) 30%, var(--bg)); }
    .tint-yellow { background-color: color-mix(in srgb, (YELLOW) 30%, var(--bg)); }
    .tint-green { background-color: color-mix(in srgb, (GREEN) 30%, var(--bg)); }
    .tint-teal { background-color: color-mix(in srgb, (TEAL) 30%, var(--bg)); }
    .tint-blue { background-color: color-mix(in srgb, (BLUE) 30%, var(--bg)); }
    .tint-purple { background-color: color-mix(in srgb, (PURPLE) 30%, var(--bg)); }
    .tint-pink { background-color: color-mix(in srgb, (PINK) 30%, var(--bg)); }
}
