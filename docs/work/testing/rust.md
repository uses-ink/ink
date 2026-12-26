# tests in rust

when claims are not enough, `Case::new("name").file("a.md", "hi").build()` gives you the built site to ask. unit tests are for the edges of one function.

- the name of a test is a sentence: `a_dated_name_becomes_a_post`.
- a bug fix starts with a test that fails.
- whatever refuses something has a test that feeds it that.
- wait for what the test is about: a line in the log, a connection that ends. a `sleep` works until a machine is busy.
- snapshots: `INSTA_UPDATE=always cargo nextest run -p <crate>`, then read each line that changed.
