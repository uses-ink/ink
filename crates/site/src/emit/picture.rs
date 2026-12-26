use std::sync::Arc;

use model::{Artifacts, Emit, Failed, Media, Report, Route, Site};

/// Every picture and its smaller copies, and the cards of pages without one.
#[derive(Debug, Clone, Copy, Default)]
pub struct Pictures;

impl Emit for Pictures {
    fn emit(&self, site: &Site, out: &mut Artifacts, _report: &mut Report) -> exn::Result<(), Failed> {
        for picture in site.pictures.values() {
            let mut put = |route: &Route, media, bytes: &Arc<[u8]>| {
                let add = if picture.shut { Artifacts::shut } else { Artifacts::put };
                add(out, route.clone(), media, bytes.clone())
            };
            put(&picture.route, picture.media, &picture.bytes)?;
            for variant in picture.variants.iter().chain(&picture.mailed) {
                put(&variant.route, variant.media, &variant.bytes)?;
            }
        }
        for card in site.cards.values() {
            out.keep(card.route.clone(), Media::Png, card.bytes.clone())?;
        }
        Ok(())
    }
}
