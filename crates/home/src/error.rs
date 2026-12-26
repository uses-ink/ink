/// Why ink's own site was not built: a bug in ink, whose own pages these are.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// A page of the docs asks for something no server has.
    #[error("{file} of ink's own docs cannot be filled in")]
    Told {
        /// Which.
        file: String,
    },
    /// The pages could not be made.
    #[error("ink's own site could not be built")]
    Site,
}
