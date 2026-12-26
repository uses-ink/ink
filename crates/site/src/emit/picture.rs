use model::{Artifacts, Emit, Failed, Media, Report, Site};

/// Every picture and its smaller copies, and the cards of pages without one.
#[derive(Debug, Clone, Copy, Default)]
pub struct Pictures;

impl Emit for Pictures {
    fn emit(&self, site: &Site, out: &mut Artifacts, _report: &mut Report) -> exn::Result<(), Failed> {
        for picture in site.pictures.values() {
            out.put(picture.route.clone(), picture.media, picture.bytes.clone())?;
            for variant in picture.variants.iter().chain(picture.mailed.copy()) {
                out.put(variant.route.clone(), variant.media, variant.bytes.clone())?;
            }
        }
        for card in site.cards.values() {
            out.keep(card.route.clone(), Media::Png, card.bytes.clone())?;
        }
        Ok(())
    }
}
