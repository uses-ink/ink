//! Keeps a fuzzed text from naming the site it is built for: a whole address of its own that a writer types is taken
//! for another's and not followed, which the law on links cannot tell from one ink made.

/// The text with that name turned into one of another site, byte for byte.
pub fn away(text: &[u8]) -> Vec<u8> {
    const OWN: &[u8] = b"wren.uses.ink";
    let mut text = text.to_vec();
    for start in 0..text.len() {
        if let Some(found) = text.get_mut(start..start + OWN.len()).filter(|found| found.eq_ignore_ascii_case(OWN)) {
            found.copy_from_slice(b"wren.uses.inc");
        }
    }
    text
}
