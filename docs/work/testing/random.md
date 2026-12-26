# random input

`crates/harness/tests/properties.rs` makes random folders and holds them to the laws. a folder that broke one is kept in `properties.regressions` and tried
first from then on.

`fuzz/` has a target for each thing that reads what strangers send: markdown, settings, formulas, pictures, rsync, scp, sftp, git, http and more. the check only compiles them. to
run one, with nightly and [cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz), from `fuzz/`:

```sh
cargo +nightly fuzz run --features run markdown corpus/markdown ../crates/harness/cases -- -max_total_time=600 -max_len=4096
```

what a fuzzer finds becomes a case before it is fixed.
