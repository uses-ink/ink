/// A system a release is made for, by the name rustc has for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::Display, strum::EnumString, strum::VariantArray)]
pub enum Platform {
    #[strum(serialize = "x86_64-unknown-linux-musl")]
    Linux,
    #[strum(serialize = "aarch64-unknown-linux-musl")]
    LinuxArm,
    #[strum(serialize = "x86_64-unknown-linux-gnu")]
    Gnu,
    #[strum(serialize = "aarch64-unknown-linux-gnu")]
    GnuArm,
    #[strum(serialize = "aarch64-apple-darwin")]
    MacArm,
    #[strum(serialize = "x86_64-apple-darwin")]
    Mac,
    #[strum(serialize = "x86_64-pc-windows-msvc")]
    Windows,
    #[strum(serialize = "aarch64-pc-windows-msvc")]
    WindowsArm,
}

/// A program a release holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Program {
    Ink,
    Server,
}

/// The kind of system, which says what is built for it and how it is packed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Family {
    Linux,
    Mac,
    Windows,
}

/// How an archive is packed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Tar,
    Zip,
}

impl Platform {
    fn family(self) -> Family {
        match self {
            Self::Linux | Self::LinuxArm | Self::Gnu | Self::GnuArm => Family::Linux,
            Self::MacArm | Self::Mac => Family::Mac,
            Self::Windows | Self::WindowsArm => Family::Windows,
        }
    }

    /// Those this system makes: a mac's and windows' programs need their makers' libraries.
    pub fn here() -> impl Iterator<Item = Self> {
        let here = if cfg!(target_os = "linux") {
            Family::Linux
        } else if cfg!(target_os = "macos") {
            Family::Mac
        } else {
            Family::Windows
        };
        <Self as strum::VariantArray>::VARIANTS.iter().copied().filter(move |platform| platform.family() == here)
    }

    /// The oldest glibc a program for it runs with: Debian 10 and Red Hat 8 have it.
    const GLIBC: &'static str = "2.28";

    /// `ink` is static, so it runs on any linux. The server is for linux alone, where it takes the system's C library,
    /// which builds a large site in half the time on a small machine.
    pub fn programs(self) -> &'static [Program] {
        match self {
            Self::Gnu | Self::GnuArm => &[Program::Server],
            Self::Linux | Self::LinuxArm | Self::MacArm | Self::Mac | Self::Windows | Self::WindowsArm => {
                &[Program::Ink]
            }
        }
    }

    /// What it is built for, as the compiler is asked: with the oldest glibc, where it takes one.
    pub fn target(self) -> String {
        match self {
            Self::Gnu | Self::GnuArm => format!("{self}.{}", Self::GLIBC),
            _ => self.to_string(),
        }
    }

    /// Those of this machine's processor, which it can run; none but on linux.
    pub fn native() -> Option<[Self; 2]> {
        let linux = [([Self::Gnu, Self::Linux], "x86_64"), ([Self::GnuArm, Self::LinuxArm], "aarch64")];
        let here = linux.into_iter().find(|(_, arch)| *arch == std::env::consts::ARCH);
        here.map(|(platforms, _)| platforms).filter(|_| cfg!(target_os = "linux"))
    }

    /// Whether musl is linked into what is built for it.
    pub fn musl(self) -> bool {
        matches!(self, Self::Linux | Self::LinuxArm)
    }

    /// The folder all of an archive is in, so that unpacking it leaves one thing behind.
    pub fn folder(self, program: Program) -> String {
        format!("{}-{self}", program.name())
    }

    /// The name of the archive of a program for it.
    pub fn archive(self, program: Program) -> String {
        format!("{}{}", self.folder(program), self.format().suffix())
    }

    /// Whether building for it takes an assembler of its own: that of pictures, on x86 linux.
    pub fn assembler(self) -> bool {
        matches!(self, Self::Linux | Self::Gnu)
    }

    /// The cargo command that builds it: a linux program is linked by zig, for any processor from any.
    pub fn build(self) -> &'static str {
        match self.family() {
            Family::Linux => "zigbuild",
            Family::Mac | Family::Windows => "build",
        }
    }

    /// Linux programs shrink pictures faster, to the same bytes, with assembly.
    pub fn features(self) -> &'static [&'static str] {
        match self.family() {
            Family::Linux => &["--features", "asm"],
            Family::Mac | Family::Windows => &[],
        }
    }

    /// What a program's file name ends in.
    pub fn suffix(self) -> &'static str {
        match self.family() {
            Family::Windows => ".exe",
            Family::Linux | Family::Mac => "",
        }
    }

    pub fn format(self) -> Format {
        match self.family() {
            Family::Windows => Format::Zip,
            Family::Linux | Family::Mac => Format::Tar,
        }
    }
}

impl Program {
    /// Its crate.
    pub fn package(self) -> &'static str {
        match self {
            Self::Ink => "ink-cli",
            Self::Server => "ink-server",
        }
    }

    /// The folder of its crate.
    pub fn folder(self) -> &'static str {
        match self {
            Self::Ink => "crates/cli",
            Self::Server => "crates/server",
        }
    }

    /// What it is called when it runs.
    pub fn name(self) -> &'static str {
        match self {
            Self::Ink => "ink",
            Self::Server => "ink-server",
        }
    }
}

#[cfg(test)]
mod tests;
