use std::error::Error;

use model::Coded;

/// A list of ink's own error types, to tell them from those of other crates in a failure.
pub trait Known {
    /// `error` with its code, when it is of a type in the list.
    fn coded<'e>(error: &'e (dyn Error + Send + Sync + 'static)) -> Option<&'e dyn Coded>;
}

macro_rules! known {
    ($($name:ident)+) => {
        impl<$($name: Coded + 'static),+> Known for ($($name,)+) {
            fn coded<'e>(error: &'e (dyn Error + Send + Sync + 'static)) -> Option<&'e dyn Coded> {
                None$(.or_else(|| error.downcast_ref::<$name>().map(|error| error as &dyn Coded)))+
            }
        }
    };
}

known!(A);
known!(A B);
known!(A B C);
known!(A B C D);
known!(A B C D E);
