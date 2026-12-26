#[rustfmt::skip]
pub mod drawing;

/// The hand that moves the little guy, and what copies a command.
pub const SCRIPT: &str = include_str!("generated/page.js");
