use crate::{Artifacts, Report, Route, Site, Size};

/// An emitter that could not write one of its files; the build stops and the previous site stays.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Failed {
    /// The file could not be written; the cause says why.
    #[error("could not write {route}")]
    Write {
        /// The file.
        route: Route,
    },
    /// Two emitters want one address.
    #[error("two files want the address {route}")]
    Taken {
        /// The address.
        route: Route,
    },
    /// The site is larger than the host allows.
    #[error("the site is larger than {limit}")]
    Full {
        /// The host's limit.
        limit: Size,
    },
}

/// Something that turns a site into files: pages, a feed, a sitemap, pictures.
///
/// A set of emitters is a tuple, so a host composes its own and the build is statically dispatched:
/// `(Pages, Feed, Sitemap)`.
pub trait Emit {
    /// Adds this emitter's files to `out`, reporting what it left out.
    ///
    /// # Errors
    /// When it cannot write a file at all.
    fn emit(&self, site: &Site, out: &mut Artifacts, report: &mut Report) -> exn::Result<(), Failed>;
}

macro_rules! tuple {
    ($($name:ident),+) => {
        impl<$($name: Emit),+> Emit for ($($name,)+) {
            #[expect(non_snake_case, reason = "the tuple's type names double as its bindings")]
            fn emit(&self, site: &Site, out: &mut Artifacts, report: &mut Report) -> exn::Result<(), Failed> {
                let ($($name,)+) = self;
                $($name.emit(site, out, report)?;)+
                Ok(())
            }
        }
    };
}

tuple!(A);
tuple!(A, B);
tuple!(A, B, C);
tuple!(A, B, C, D);
tuple!(A, B, C, D, E);
tuple!(A, B, C, D, E, F);
tuple!(A, B, C, D, E, F, G);
tuple!(A, B, C, D, E, F, G, H);
tuple!(A, B, C, D, E, F, G, H, I);
tuple!(A, B, C, D, E, F, G, H, I, J);
tuple!(A, B, C, D, E, F, G, H, I, J, K);
tuple!(A, B, C, D, E, F, G, H, I, J, K, L);
