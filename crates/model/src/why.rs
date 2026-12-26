use std::error::Error;
use std::fmt;

use exn::{Exn, Frame};

use crate::Visible;

/// What failed and why, in one line for a log: each error with its causes after it, nearest first, then where in the
/// source the innermost was found. What strangers wrote in it steers no terminal and starts no line of its own.
pub struct Why<'a>(&'a Frame);

impl<'a> Why<'a> {
    /// Of an error with its causes.
    #[must_use]
    pub fn of<E: Error + Send + Sync + 'static>(error: &'a Exn<E>) -> Self {
        Self(error.frame())
    }

    fn tell(frame: &Frame, over: &str, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let said = Visible::of(&frame.error().to_string()).replace('\n', " ");
        // An error passed up as it was found says the same thing twice.
        let new = said != over;
        if new {
            f.write_str(if over.is_empty() { "" } else { ": " })?;
            f.write_str(&said)?;
        }
        match frame.children() {
            // The place in ink's code is for a log; `{:#}` leaves it out, for who can do nothing with it.
            [] if f.alternate() => Ok(()),
            [] => write!(f, " (at {})", frame.location()),
            [cause] => Self::tell(cause, &said, f),
            causes => {
                for (n, cause) in causes.iter().enumerate() {
                    f.write_str(if n == 0 { ": " } else { "; " })?;
                    Self::tell(cause, "", f)?;
                }
                Ok(())
            }
        }
    }
}

impl fmt::Display for Why<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Self::tell(self.0, "", f)
    }
}

#[cfg(test)]
mod tests {
    use exn::{Exn, IteratorExt as _, ResultExt as _};

    use super::Why;

    #[derive(Debug, thiserror::Error)]
    #[error("{0}")]
    struct Said(&'static str);

    #[test]
    fn a_failure_is_one_line_with_every_cause_and_a_place() {
        let inner = Err::<(), _>(Said("the disk\nis \u{1b}[31mfull")).or_raise(|| Said("a.md was not written"));
        let error = inner.or_raise(|| Said("a.md was not written")).or_raise(|| Said("no site")).unwrap_err();
        let said = Why::of(&error).to_string();
        let (told, place) = said.split_once(" (at ").unwrap();
        assert_eq!(told, "no site: a.md was not written: the disk is \\u{1b}[31mfull");
        assert!(place.contains("why.rs:"), "{said}");
        assert_eq!(format!("{:#}", Why::of(&error)), told, "with no place, for a host");
    }

    #[test]
    fn causes_side_by_side_are_all_told() {
        let causes = [Exn::new(Said("one")), Exn::new(Said("two"))];
        let said = Why::of(&causes.into_iter().raise(Said("both"))).to_string();
        assert!(said.starts_with("both: one (at ") && said.contains("; two (at "), "{said}");
    }
}
