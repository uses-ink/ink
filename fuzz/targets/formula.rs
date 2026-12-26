#![no_main]
//! Any formula in a page, in both languages: the page builds and keeps every law, its `MathML` well formed.

use harness::Case;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|formula: &str| {
    let formula = formula.replace('$', "");
    for notation in ["latex", "typst"] {
        let text = format!("---\nmath: {notation}\n---\n\n$$\n{formula}\n$$\n\nand ${formula}$ here\n");
        let _ = Case::new("formula").file("a.md", &text).settle();
    }
});
