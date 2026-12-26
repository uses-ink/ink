//! A one-time word is a secret: no log has it.

use std::io::Write as _;
use std::sync::{Mutex, PoisonError};

use crate::device::{status, word};
use crate::town::Town;

/// All that is written to any log, by either way there is to write one.
static WRITTEN: Mutex<Vec<u8>> = Mutex::new(Vec::new());

struct Written;

impl Written {
    fn keep(bytes: &[u8]) {
        WRITTEN.lock().unwrap_or_else(PoisonError::into_inner).write_all(bytes).unwrap();
    }
}

impl std::io::Write for Written {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        Self::keep(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl log::Log for Written {
    fn enabled(&self, _: &log::Metadata<'_>) -> bool {
        true
    }

    fn log(&self, record: &log::Record<'_>) {
        Self::keep(format!("{}\n", record.args()).as_bytes());
    }

    fn flush(&self) {}
}

#[test]
fn the_word_is_in_no_log_however_much_is_logged() {
    log::set_logger(&Written).unwrap();
    log::set_max_level(log::LevelFilter::Trace);
    let traced = tracing_subscriber::fmt().with_max_level(tracing::Level::TRACE).with_writer(|| Written).finish();
    tracing::subscriber::set_global_default(traced).unwrap();
    let town = Town::new();
    let word = word(&town, "wren");
    assert!(!status(&town, "mira", "55555-55555").ok());
    assert!(status(&town, "phone", &word).ok());
    log::info!("the end");
    let written = String::from_utf8_lossy(&WRITTEN.lock().unwrap_or_else(PoisonError::into_inner)).into_owned();
    assert!(written.contains("the end") && written.contains("a writer let in a computer"));
    for told in [word.clone(), word.replace('-', ""), "55555-55555".to_owned()] {
        assert!(!written.contains(&told), "{told}");
    }
}
