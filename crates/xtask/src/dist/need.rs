use std::io::{Error, Result};
use std::process::Command;

use super::platform::Platform;
use crate::step::Step;
use crate::tool::Tool;

/// A program of somebody else that a release is made with.
pub struct Need {
    /// What it is asked, which only one that is there answers: a cargo command when it begins with `cargo`.
    words: &'static [&'static str],
    /// Where to have it from.
    from: &'static str,
}

impl Need {
    const ABOUT: Self = Self { words: &["cargo", "about", "--version"], from: "cargo binstall cargo-about" };
    const AUDITABLE: Self =
        Self { words: &["cargo", "auditable", "--version"], from: "cargo binstall cargo-auditable" };
    const NASM: Self = Self { words: &["nasm", "-v"], from: "your system's package nasm" };
    const ZIG: Self = Self { words: &["zig", "version"], from: "https://ziglang.org/download" };
    const ZIGBUILD: Self = Self { words: &["cargo", "zigbuild", "--help"], from: "cargo binstall cargo-zigbuild" };

    /// What it takes to make these.
    fn of(platforms: &[Platform]) -> Vec<&'static Self> {
        let mut needs = vec![&Self::ABOUT, &Self::AUDITABLE];
        if platforms.iter().any(|platform| platform.build() == "zigbuild") {
            needs.extend([&Self::ZIG, &Self::ZIGBUILD]);
        }
        if platforms.iter().any(|platform| platform.assembler()) {
            needs.push(&Self::NASM);
        }
        needs
    }

    /// Fails before anything is built, naming all that is not there.
    pub fn all(platforms: &[Platform]) -> Result<()> {
        Self::missing(&Self::of(platforms))
    }

    fn missing(needs: &[&Self]) -> Result<()> {
        let missing: Vec<_> = needs.iter().filter(|need| !need.there()).map(ToString::to_string).collect();
        if missing.is_empty() {
            return Ok(());
        }
        Err(Error::other(format!("a release is made with programs that are not here:\n{}", missing.join("\n"))))
    }

    fn there(&self) -> bool {
        let Some((&first, rest)) = self.words.split_first() else { return true };
        let mut command = if first == "cargo" { Step::cargo() } else { Command::new(first) };
        Tool(command.args(rest)).said().is_ok()
    }
}

impl std::fmt::Display for Need {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = self.words.split_last().map_or(self.words, |(_, name)| name).join(" ");
        write!(f, "  {name}, from {}", self.from)
    }
}

#[cfg(test)]
mod tests {
    use super::Need;
    use crate::dist::platform::Platform;

    #[test]
    fn what_is_missing_is_named_with_where_to_have_it() {
        let gone = Need { words: &["no-such-program", "version"], from: "nowhere at all" };
        let said = Need::missing(&[&gone]).unwrap_err().to_string();
        assert!(said.ends_with("\n  no-such-program, from nowhere at all"), "{said}");
    }

    #[test]
    fn linux_is_linked_by_zig_and_a_mac_is_not() {
        let named = |platform| Need::of(&[platform]).iter().map(ToString::to_string).collect::<String>();
        assert!(named(Platform::Linux).contains("zigbuild") && named(Platform::Linux).contains("nasm"));
        assert!(!named(Platform::LinuxArm).contains("nasm"));
        assert!(!named(Platform::Mac).contains("zig") && named(Platform::Mac).contains("cargo auditable"));
    }
}
