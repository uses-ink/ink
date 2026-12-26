use card::{Easel, Figure};
use model::{Artifacts, Card, Failed, Hash, Look, Media, Route, Site};
use rayon::prelude::*;

use crate::generated::drawing;

/// The pictures shown beside links to ink's own pages: a title, ink's address and the little guy.
pub struct Previews;

impl Previews {
    /// Draws the ones of the pages with these titles, puts them in the site and says where each is.
    pub fn draw(site: &Site, titles: &[&str], out: &mut Artifacts) -> exn::Result<Vec<Option<Route>>, Failed> {
        let shapes: Vec<(&str, [u8; 3])> = drawing::WAVING
            .strokes
            .iter()
            .map(|stroke| {
                let [_, red, green, blue] = stroke.tone.light().to_be_bytes();
                (stroke.path, [red, green, blue])
            })
            .collect();
        let name = site.settings.address.name();
        let drawn: Vec<Option<Vec<u8>>> = titles
            .par_iter()
            .map_init(Easel::default, |easel, title| {
                easel.draw_beside(&Card::new(title, &name, Look::Crayon), Figure(&shapes))
            })
            .collect();
        let mut place = |png: Vec<u8>| {
            let route = Route::stamped("card", Hash::of(&png).stamp(), "png");
            out.keep(route.clone(), Media::Png, png).map(|()| route)
        };
        drawn.into_iter().map(|png| png.map(&mut place).transpose()).collect()
    }
}
