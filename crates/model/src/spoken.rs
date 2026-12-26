use std::fmt::{self, Display};

/// One of these, as a person says it: `quiet, plain or mono`. What takes one of a few things names them by this, so that
/// it names those there are.
#[derive(Debug, Clone, Copy)]
pub struct Either<'a, T>(pub &'a [T]);

/// All of these, as a person says it: `title, look and math`.
#[derive(Debug, Clone, Copy)]
pub struct Every<'a, T>(pub &'a [T]);

impl<T: Display> Display for Either<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        listed(self.0, "or", f)
    }
}

impl<T: Display> Display for Every<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        listed(self.0, "and", f)
    }
}

fn listed<T: Display>(all: &[T], last: &str, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    for (n, one) in all.iter().enumerate() {
        match n {
            0 => write!(f, "{one}")?,
            n if n + 1 == all.len() => write!(f, " {last} {one}")?,
            _ => write!(f, ", {one}")?,
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Either, Every};

    #[test]
    fn a_few_things_are_said_as_a_person_does() {
        assert_eq!(Either(&["a", "b", "c"]).to_string(), "a, b or c");
        assert_eq!(Every(&["a", "b"]).to_string(), "a and b");
        assert_eq!((Every(&["a"]).to_string(), Either::<&str>(&[]).to_string()), ("a".to_owned(), String::new()));
    }
}
