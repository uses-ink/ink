//! Folders made for another program, turned into one for ink: names, front matter, links and templates.

mod anchors;
mod body;
mod carried;
mod config;
mod engine;
mod field;
mod front;
mod index;
mod pattern;
mod rule;
mod said;
mod stand;
mod table;
#[cfg(test)]
mod tests;

pub use carried::Carried;
pub use engine::Engine;
