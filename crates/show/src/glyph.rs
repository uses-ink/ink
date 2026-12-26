//! The signs ink draws with, each for one thing.

/// This row, or type here.
pub const PICK: &str = "\u{203a}";
/// The way to what is before.
pub const BACK: &str = "\u{2039}";
/// It worked.
pub const DONE: &str = "\u{2713}";
/// It did not.
pub const WRONG: &str = "\u{d7}";
/// Cut, or yours to fill in.
pub const MORE: &str = "\u{2026}";
/// What is said of the line above.
pub const NOTE: &str = "\u{2570}";
/// The line under the tabs.
pub const RULE: &str = "\u{2500}";
/// Where one is on it.
pub const HERE: &str = "\u{2501}";
/// Between two panes.
pub const SIDE: &str = "\u{2502}";
/// Where that meets the line above them.
pub const MEET: &str = "\u{252c}";
/// The same, where the line is thick.
pub const MEET_HERE: &str = "\u{252f}";

/// What stands for one of these signs where there are few letters beyond those of a keyboard.
#[must_use]
pub fn plain(sign: &str) -> &str {
    match sign {
        PICK => ">",
        BACK => "<",
        DONE | MEET | MEET_HERE => "+",
        WRONG => "x",
        MORE => "...",
        NOTE => "`",
        RULE => "-",
        HERE => "=",
        SIDE => "|",
        other => other,
    }
}
