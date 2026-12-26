use model::Card;
use parley::{Layout, PositionedLayoutItem};
use vello_cpu::kurbo::{Affine, BezPath, Shape as _};
use vello_cpu::peniko::Color;
use vello_cpu::{Glyph, Pixmap, RasterizerSettings, RenderContext, Resources, TargetInit};

use crate::Figure;

/// What a card is painted on, which the next one is painted on as well.
pub struct Board {
    painter: RenderContext,
    resources: Resources,
    pixels: Pixmap,
}

impl Default for Board {
    fn default() -> Self {
        let (width, height) = Card::SIZE;
        Self {
            painter: RenderContext::new(width, height),
            resources: Resources::new(),
            pixels: Pixmap::new(width, height),
        }
    }
}

impl Board {
    /// Takes what is there off it.
    pub fn clear(&mut self) {
        self.painter.reset();
    }

    /// Paints a figure so `tall` in the lower right corner, and says how much of the width it takes from the words.
    pub fn stand(&mut self, figure: Figure<'_>, tall: f64, edge: u16) -> f32 {
        let shapes: Vec<(BezPath, [u8; 3])> =
            figure.0.iter().filter_map(|(path, colour)| Some((BezPath::from_svg(path).ok()?, *colour))).collect();
        let Some(around) = shapes.iter().map(|(path, _)| path.bounding_box()).reduce(|all, one| all.union(one)) else {
            return 0.0;
        };
        let scale = tall / around.height();
        let (width, height) = Card::SIZE;
        let (edge, width, height) = (f64::from(edge), f64::from(width), f64::from(height));
        let corner = (width - edge - around.width() * scale, height - edge / 2.0 - tall);
        let place = Affine::translate(corner) * Affine::scale(scale) * Affine::translate((-around.x0, -around.y0));
        self.painter.set_transform(place);
        for (path, colour) in &shapes {
            self.painter.set_paint(Self::colour(*colour));
            self.painter.fill_path(path);
        }
        self.painter.reset_transform();
        #[expect(clippy::cast_possible_truncation, reason = "a part of the width of a card")]
        let taken = (around.width() * scale + edge / 2.0) as f32;
        taken
    }

    /// Paints words, from here on to the right and down; `None` when it cannot.
    pub fn write(&mut self, words: &Layout<()>, colour: [u8; 3], (left, top): (f32, f32)) -> Option<()> {
        self.painter.set_transform(Affine::translate((f64::from(left), f64::from(top))));
        self.painter.set_paint(Self::colour(colour));
        for item in words.lines().flat_map(|line| line.items()) {
            let PositionedLayoutItem::GlyphRun(run) = item else { continue };
            let glyphs = run.positioned_glyphs().map(|glyph| Glyph { id: glyph.id, x: glyph.x, y: glyph.y });
            let set = run.run();
            self.painter
                .glyph_run(&mut self.resources, set.font())
                .font_size(set.font_size())
                .hint(false)
                .normalized_coords(bytemuck::cast_slice(set.normalized_coords()))
                .fill_glyphs(glyphs)
                .ok()?;
        }
        Some(())
    }

    /// All of it on this ground, or on none.
    pub fn on(&mut self, ground: Option<[u8; 3]>) -> &Pixmap {
        self.painter.flush();
        let ground = ground.map_or(Color::TRANSPARENT, Self::colour);
        let settings = RasterizerSettings { target_init: TargetInit::Clear(ground), ..RasterizerSettings::default() };
        self.painter.render_with(&mut self.pixels, &mut self.resources, settings);
        &self.pixels
    }

    const fn colour([red, green, blue]: [u8; 3]) -> Color {
        Color::from_rgb8(red, green, blue)
    }
}
