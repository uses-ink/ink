use model::{Artifacts, Emit, Failed, Report, Site};

/// Every file a reader may take home, as it was sent.
#[derive(Debug, Clone, Copy, Default)]
pub struct Files;

impl Emit for Files {
    fn emit(&self, site: &Site, out: &mut Artifacts, _report: &mut Report) -> exn::Result<(), Failed> {
        for file in &site.files {
            let add = if file.shut { Artifacts::shut } else { Artifacts::put };
            add(out, file.route.clone(), file.media, file.bytes.clone())?;
        }
        Ok(())
    }
}
