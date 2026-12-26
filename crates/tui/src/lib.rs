//! Pages one moves around in: what someone presses goes in, and what their terminal is to be sent comes out.
//!
//! It knows nothing of what the pages are about, and reads and writes nothing itself: the terminal is at the other end of an
//! ssh connection.

mod canvas;
mod keys;
mod tui;

pub use keys::{Key, Keys};
pub use tui::{Did, Hint, Reading, Tui, View};
