# traps in rust and its crates

- clippy differs between nightly and stable, and between x86 and arm. ci uses stable.
- cargo passes `CARGO_PKG_*` on to a cargo it starts, and the build script of `ring` reads them. `xtask` takes them out, or ssh compiles anew each time.
- `mbrotli` needs over 4.5 GB to compile for fuzzing. `fuzz/.cargo/config.toml` turns its optimisation down.
- a tree that only leans left (`a/a/a/a`) can be read without recursion, but dropping it recurses. count operators as nesting.
- `gix_ref` writes a reflog and wants a committer unless `write_reflog` is `Disable`.
- `headers` 0.4.2 panics in debug builds on an etag with a space in it (`If-None-Match: " "`). look at the value before `typed_get`.
- annotate-snippets panics on a range that ends inside a letter, and counts a byte order mark as a column. count on `Blob::text`, never on the bytes that were sent.
- jiff 1.x calls it `to_zoned_datetime`, older docs say `to_zoned`.
- `libc`'s `ioctl` numbers are `u64` with glibc and `i32` with musl. build the tests for musl too.
- `cargo check` for a mac or windows stops at `blake3`'s C. `cargo zigbuild clippy --target ...` brings the headers.
