//! Every `cases/**/*.case` file is one test: `cargo nextest run -p ink-harness -E 'test(links)'`.

use camino::Utf8Path;
use ink_harness::Script;

#[expect(clippy::unnecessary_wraps, reason = "datatest-stable calls a function returning its Result")]
fn case(path: &Utf8Path) -> datatest_stable::Result<()> {
    Script::load(Utf8Path::new("cases"), path).run();
    Ok(())
}

datatest_stable::harness! {
    { test = case, root = "cases", pattern = r"\.case$" },
}
