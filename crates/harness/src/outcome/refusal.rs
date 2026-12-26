use std::fmt;

use model::Coded;

/// A build that failed, with the stable code of what stopped it.
#[derive(Debug)]
pub struct Refusal {
    code: &'static str,
    text: String,
}

impl Refusal {
    /// The refusal under `error`: the deepest cause with a code, which is where it started.
    pub(crate) fn of<E: Coded + std::error::Error + Send + Sync + 'static>(error: &exn::Exn<E>) -> Self {
        let code = Self::deepest(error.frame()).unwrap_or_else(|| error.code());
        Self { code, text: format!("{error:?}") }
    }

    fn deepest(frame: &exn::Frame) -> Option<&'static str> {
        let error = frame.error();
        let own = || error.downcast_ref::<site::Error>().map(Coded::code);
        let disk = || error.downcast_ref::<disk::Error>().map(Coded::code);
        frame.children().iter().find_map(Self::deepest).or_else(own).or_else(disk)
    }

    /// The code of what stopped the build: `site.settings`, `site.limit.files`.
    #[must_use]
    pub fn code(&self) -> &'static str {
        self.code
    }

    /// Asserts the build stopped for this reason.
    ///
    /// # Panics
    /// When it stopped for another.
    #[track_caller]
    pub fn because(&self, code: &str) {
        assert!(self.code == code, "expected the build to stop with {code}, it stopped with {}\n{self}", self.code);
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}", self.code, self.text)
    }
}
