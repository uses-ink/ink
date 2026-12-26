# testing

```sh
cargo nextest run -p <crate>    # while you work
cargo xtask check               # everything, before you send it
```

a test gets 5 seconds (30 for those with random folders) and then it fails. one that is slow is a bug, so please do not raise the number.

- [cases](cases.md): a folder, and what has to be true of its site. most tests are one.
- [rust](rust.md): when a case is not enough.
- [random](random.md): random folders, and fuzzing.
- [browser](browser.md): two checks in chromium.
