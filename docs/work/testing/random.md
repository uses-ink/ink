# random input

`crates/harness/tests/properties.rs` makes random folders and holds them to the laws. a folder that broke one is kept in `properties.regressions` and tried
first from then on.

`fuzz/` has a target for each thing that reads what strangers send: markdown, settings, formulas, pictures, rsync, scp, sftp, git, http and more. the check only compiles them. to
run them, with nightly and [cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz):

```sh
cargo xtask fuzz                          # all, five minutes each, one for each core
cargo xtask fuzz --minutes 10 markdown    # one
```

each goes on where it stopped the last time. how long an input gets, and what it begins from, is in `fuzz/Cargo.toml`.

what a fuzzer finds becomes a case before it is fixed.
