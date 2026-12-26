# code

- **parse once.** text from outside becomes a type at the edge (`Path`, `Route`, `Handle`), and inside nothing checks it again. a `String` in a public
  signature is text for people.
- **no fact is read back out of a text.** if code needs to know it, a type carries it. formats go through the crate for that format: `url`, `serde`, `winnow` for lines of a
  protocol, unspliced for html and css. `format!` is for sentences. `rsplit` and its friends are refused, because that is mostly how code begins to read a fact out of a
  text (checked).
- **a list of what a type has comes from the type.** write `Either(Look::VARIANTS)`, not "quiet, plain or mono", which is wrong the day a look is added (checked).
- **a limit is a setting of the host**, or it follows from one, or a protocol names it. no new numbers in the middle of the code.
- **the build gives the same bytes each time.** no `HashMap`, no clock and no environment in the crates that build a site (checked). sort what reaches the output.
- **behaviour lives on the type it is about.** conversions are `From` and `TryFrom`, closed sets are enums.
- **fix the cause.** if one place needs a second patch, its design is wrong.
- no `unsafe` in ink's own crates (checked), and no speed tricks without a measurement.

## files and names

- a rust file has 200 lines at most, docs not counted (checked). split it by what its parts do: `foo.rs` with `foo/`, no `mod.rs`.
- a crate is `crates/<name>`, and its package is `ink-<name>`. `lib.rs` is an index.
- no `build.rs`. generated code is in a folder named `generated/`, and `cargo xtask` writes it.
- names say what a thing does, in one word where that works. `util`, `helper`, `common`, `manager`, `service`, `handler`, `data`, `info`, `types`, `core` and the like are
  refused (checked), because they fit anything.
- public items have one sentence of docs. other comments say why, and there are few.
