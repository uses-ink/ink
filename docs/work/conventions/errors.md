# errors and notes

- each crate has one error enum. the variants hold facts (a path, a size), and the text is written in one place.
- the cause of an error goes on with it: `.or_raise(|| Error::Read { path })`, never a cause turned into a string.
- messages are lowercase, without a full stop, and say one thing. the help line says what to do about it.
- each error and each note has a code, listed in [codes](../../reference/codes.md) (checked both ways). tests look at codes, never at the wording.
- a value that is missing is an error. ink does not make one up.
