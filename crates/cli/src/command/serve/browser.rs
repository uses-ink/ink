use std::process::{Command, Stdio};

use model::Absolute;
use show::{Screen, Tone};

/// The program this system opens an address with.
pub struct Browser;

impl Browser {
    /// The program, and what comes before the address.
    const OPENER: (&'static str, &'static [&'static str]) = if cfg!(target_os = "macos") {
        ("open", &[])
    } else if cfg!(windows) {
        // Not `cmd /c start`, which would read a `&` in the address as its own.
        ("rundll32", &["url.dll,FileProtocolHandler"])
    } else {
        ("xdg-open", &[])
    };

    /// Has the reader's browser show `url`; a line says so when the system could not.
    pub fn open(url: &Absolute) {
        let (opener, before) = Self::OPENER;
        let mut command = Command::new(opener);
        command.args(before).arg(url.to_string()).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        let url = url.to_string();
        std::thread::spawn(move || {
            if !command.status().is_ok_and(|status| status.success()) {
                let screen = Screen::stderr();
                let told = format!("{opener} could not open a browser: visit {url}");
                Screen::print(&format!("  {}\n", screen.tint(Tone::Odd, &told)));
            }
        });
    }
}
