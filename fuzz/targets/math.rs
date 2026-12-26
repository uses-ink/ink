#![no_main]
//! Any text as a formula in every language: it is read, or refused at a place in it.

use libfuzzer_sys::fuzz_target;
use math::read;
use model::math::Notation;
use strum::VariantArray as _;

fuzz_target!(|text: &str| {
    for notation in Notation::VARIANTS {
        if let Err(fault) = read(*notation, text, 32) {
            assert!(text.get(fault.at.clone()).is_some(), "{notation} {:?}", fault.at);
        }
    }
});
