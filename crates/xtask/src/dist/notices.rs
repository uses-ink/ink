//! The licences that travel with a program: those of its crates, of what is built into it, and of the libraries of C and Rust.

use std::fmt::Write as _;
use std::io::{Error, Result};
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;

use super::platform::{Platform, Program};
use crate::step::Step;
use crate::tool::Tool;

#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Package>,
}

/// A crate as cargo knows it.
#[derive(Deserialize)]
struct Package {
    name: String,
    version: String,
    manifest_path: PathBuf,
    /// Where it is from; nowhere for one of ink's.
    source: Option<String>,
    /// The library that is not of Rust and that it brings, if any.
    links: Option<String>,
}

impl Package {
    /// Whether a file of its folder is one that goes along.
    fn brings(&self, file: &str) -> bool {
        let file = file.to_ascii_uppercase();
        file.starts_with("NOTICE") || (self.links.is_some() && file.starts_with("LICENSE"))
    }
}

/// Gathers the licences of what a program is made of.
pub struct Notices<'a> {
    root: &'a Path,
    out: &'a Path,
}

impl<'a> Notices<'a> {
    pub fn of(root: &'a Path, out: &'a Path) -> Self {
        Self { root, out }
    }

    pub fn gather(&self, program: Program, platform: Platform) -> Result<String> {
        let mut text = self.crates(program, platform)?;
        text += &self.holders(program, platform)?;
        Self::grammars(&mut text);
        let apache = self.rust("licenses/Apache-2.0.txt")?;
        let apache = String::from_utf8(apache).map_err(Error::other)?;
        text = text
            + &Self::rule("the standard library of Rust, taken under this licence; the rest it asks for: RUST.html")
            + &apache;
        if platform.build() == "zigbuild" {
            text = text + &Self::rule("zig, whose C functions are linked in") + &Self::zig("../LICENSE")?;
        }
        if platform.musl() {
            text = text + &Self::rule("musl, the C library this is linked with") + &Self::zig("libc/musl/COPYRIGHT")?;
        }
        Ok(text)
    }

    /// One of the files the toolchain brings about the licences of its standard library, which is in every program.
    pub fn rust(&self, file: &str) -> Result<Vec<u8>> {
        let said = Tool(Command::new("rustc").current_dir(self.root).args(["--print", "sysroot"])).said()?;
        let sysroot = String::from_utf8(said).map_err(Error::other)?;
        let path = Path::new(sysroot.trim_end()).join("share/doc/rust").join(file);
        std::fs::read(&path).map_err(|error| Error::other(format!("{}: {error}", path.display())))
    }

    /// Those of the crates, as `cargo about` finds them. What it accepts is what `deny.toml` allows.
    fn crates(&self, program: Program, platform: Platform) -> Result<String> {
        let deny: toml::Table = std::fs::read_to_string(self.root.join("deny.toml"))?.parse().map_err(Error::other)?;
        let allowed = deny.get("licenses").and_then(|licenses| licenses.get("allow")).cloned();
        let allowed = allowed.ok_or_else(|| Error::other("deny.toml allows no licences"))?;
        let mut config = toml::Table::new();
        config.insert("accepted".to_owned(), allowed);
        let private = toml::Table::from_iter([("ignore".to_owned(), true.into())]);
        config.insert("private".to_owned(), private.into());
        config.insert("ignore-build-dependencies".to_owned(), true.into());
        config.insert("ignore-dev-dependencies".to_owned(), true.into());
        let (about, made) = (self.out.join("about.toml"), self.out.join("about.txt"));
        std::fs::write(&about, config.to_string())?;
        let mut cargo = Step::cargo();
        cargo.current_dir(self.root).args(["about", "generate", "--fail", "--locked", "--target"]);
        cargo.arg(platform.to_string()).arg("--config").arg(&about);
        cargo.arg("--manifest-path").arg(self.root.join(program.folder()).join("Cargo.toml"));
        cargo.args(platform.features()).arg("--output-file").arg(&made);
        cargo.arg(self.root.join("crates/xtask/src/dist/notices.hbs"));
        Tool(&mut cargo).shown()?;
        let text = std::fs::read_to_string(&made)?;
        std::fs::remove_file(made)?;
        std::fs::remove_file(about)?;
        Ok(text)
    }

    /// What `cargo about` leaves out: every notice that a crate brings, which its licence asks to pass on, and the licence
    /// itself of a crate that brings a library of somebody else, whose names are in there and not in its manifest.
    fn holders(&self, program: Program, platform: Platform) -> Result<String> {
        let mut cargo = Step::cargo();
        cargo.current_dir(self.root).args(["metadata", "--format-version=1", "--locked", "--filter-platform"]);
        cargo.arg(platform.to_string()).arg("--manifest-path");
        cargo.arg(self.root.join(program.folder()).join("Cargo.toml"));
        let Metadata { packages } = serde_json::from_slice(&Tool(&mut cargo).said()?)?;
        let mut text = String::new();
        for package in packages.iter().filter(|package| package.source.is_some()) {
            let folder = package.manifest_path.parent().unwrap_or(&package.manifest_path);
            let mut files: Vec<_> = std::fs::read_dir(folder)?.collect::<Result<_>>()?;
            files.sort_by_key(std::fs::DirEntry::file_name);
            for file in files.iter().filter(|file| package.brings(&file.file_name().to_string_lossy())) {
                let title = format!("{} {}, {}", package.name, package.version, file.file_name().display());
                text = text + &Self::rule(&title) + &String::from_utf8_lossy(&std::fs::read(file.path())?);
            }
        }
        Ok(text)
    }

    /// Those of the grammars that colour code, which are data in a crate and under licences of their own.
    fn grammars(text: &mut String) {
        for license in two_face::acknowledgement::listing().for_syntaxes() {
            let from = format!("the grammar in {}", license.rel_path.display());
            let _ = writeln!(text, "{}{}", Self::rule(&from), license.text);
        }
    }

    /// One of the licences zig brings the text of, by its path from the folder of zig's libraries.
    fn zig(file: &str) -> Result<String> {
        let said = Tool(Command::new("zig").arg("env")).said()?;
        let said = String::from_utf8(said).map_err(Error::other)?;
        // Zig says it as ZON, one field to a line.
        let mut folder = said.lines().filter_map(|line| line.trim().strip_prefix(".lib_dir = \""));
        let folder = folder.find_map(|rest| rest.strip_suffix("\","));
        let folder = folder.ok_or_else(|| Error::other("zig does not say where its libraries are"))?;
        std::fs::read_to_string(Path::new(folder).join(file))
    }

    fn rule(title: &str) -> String {
        format!("\n{}\n{title}\n\n", "-".repeat(80))
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::Notices;
    use crate::dist::platform::{Platform, Program};

    #[test]
    fn those_who_wrote_what_a_crate_only_wraps_are_named() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).unwrap();
        let text = Notices::of(root, root).holders(Program::Server, Platform::Gnu).unwrap();
        for holder in ["google/brotli", "Eric Young"] {
            assert!(text.contains(holder), "{holder}");
        }
    }
}
