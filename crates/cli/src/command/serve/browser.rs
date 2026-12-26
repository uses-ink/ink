use std::process::{Command, Stdio};

use model::Absolute;
use show::{Screen, Tone};

/// The program this system opens an address with.
pub struct Browser;

impl Browser {
    #[cfg(target_os = "macos")]
    const OPENER: &'static str = "open";
    #[cfg(not(target_os = "macos"))]
    const OPENER: &'static str = "xdg-open";

    /// Has the reader's browser show `url`; a line says so when the system could not.
    pub fn open(url: &Absolute) {
        let mut command = Command::new(Self::OPENER);
        command.arg(url.to_string()).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        let url = url.to_string();
        std::thread::spawn(move || {
            if !command.status().is_ok_and(|status| status.success()) {
                let screen = Screen::stderr();
                let told = format!("{} could not open a browser: visit {url}", Self::OPENER);
                Screen::print(&format!("  {}\n", screen.tint(Tone::Odd, &told)));
            }
        });
    }
}
