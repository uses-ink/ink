# traps in tests

- tests that start a server take a second or two, and much longer while something else compiles. when only those time out, look at the load first, then
  try `NEXTEST_TEST_THREADS=6 cargo xtask check`.
- `.cargo/config.toml` sets `PROPTEST_CASES`, and that wins over `ProptestConfig`. for a long run, start the test binary yourself.
- a dev-dependency can switch on features for the whole workspace. divan's defaults turned on `wrap_help` in clap, and `--help` looked different in tests alone. take those
  with `default-features = false`.
- `insta_cmd::get_cargo_bin` runs `cargo metadata` each time (0.3 s a test). use `env!("CARGO_BIN_EXE_ink")`.
- a test under `nice` cannot raise its own priority again, only lower it.
- `pulldown-latex` 0.8.0 is only used to compare with, and it overflows its stack on 10 kB of `\hat \hat` and panics on `\begin{alignat}{40000}`. keep what you
  feed it tame.
