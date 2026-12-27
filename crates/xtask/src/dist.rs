//! The archives of a release, made the same way on a developer's machine and in CI.

mod archive;
#[cfg(test)]
mod flows;
mod folder;
mod need;
mod notices;
mod platform;

use std::io::{Error, Result};
use std::path::{Path, PathBuf};
use std::process::Command;

use camino::Utf8Path;
use serde::Deserialize;
use walkdir::WalkDir;

use crate::at;
use crate::step::Step;
use crate::tool::Tool;
use archive::Entry;
use folder::Folder;
use need::Need;
use notices::Notices;
pub use platform::Platform;
use platform::Program;

/// What goes in `target/dist`: an archive for each program and platform, and their sums.
pub struct Dist<'a> {
    root: &'a Path,
    out: Folder,
}

impl<'a> Dist<'a> {
    /// The folder of the licences of the fonts the programs hold: each text in it goes with them.
    const FONTS: &'static str = "crates/look/fonts";

    pub fn of(root: &'a Path) -> Self {
        Self { root, out: Folder::at(root.join("target").join("dist")) }
    }

    /// Builds and packs each platform, all that this system makes when none is named, then writes the sums of what was made.
    pub fn make(&self, named: &[Platform]) -> Result<Vec<PathBuf>> {
        let platforms = if named.is_empty() { Platform::here().collect() } else { named.to_vec() };
        if platforms.is_empty() {
            return Err(Error::other("this system makes none of the platforms of a release"));
        }
        Need::all(&platforms)?;
        self.out.clear()?;
        let shipped = self.shipped()?;
        let mut made = Vec::new();
        for platform in platforms {
            for &program in platform.programs() {
                made.push(self.pack(program, platform, &shipped)?);
            }
        }
        made.sort();
        self.out.sum(&made)?;
        Ok(made)
    }

    /// Runs the tests of both programs as a release builds them: the server against the oldest glibc, `ink` with musl.
    pub fn prove(&self) -> Result<()> {
        let platforms = Platform::native().ok_or_else(|| Error::other("only linux has both programs"))?;
        let each = self.root.join("crates/xtask/src/dist/each.sh");
        for platform in platforms {
            for program in platform.programs() {
                let mut zig = Command::new("cargo-zigbuild");
                zig.current_dir(self.root).env("CARGO", &each).args([
                    "test",
                    "--locked",
                    "--package",
                    program.package(),
                ]);
                Tool(zig.arg("--target").arg(platform.target())).shown()?;
            }
        }
        Ok(())
    }

    /// The completions and manual pages of `ink`, which are the same for every platform, by their names in an archive.
    fn shipped(&self) -> Result<Vec<(String, Vec<u8>)>> {
        let folder = tempfile::tempdir_in(self.out.path())?;
        let root = Utf8Path::from_path(folder.path()).ok_or_else(|| Error::other("the folder's name is not text"))?;
        ink_cli::ship(root)?;
        let mut files = Vec::new();
        for entry in WalkDir::new(root).sort_by_file_name() {
            let entry = entry?;
            if entry.file_type().is_file() {
                let name = entry.path().strip_prefix(root).map_err(Error::other)?;
                let name: Vec<_> = name.iter().map(|part| part.to_string_lossy()).collect();
                files.push((name.join("/"), read(entry.path())?));
            }
        }
        Ok(files)
    }

    fn pack(&self, program: Program, platform: Platform, shipped: &[(String, Vec<u8>)]) -> Result<PathBuf> {
        let built = self.build(program, platform)?;
        let notices = Notices::of(self.root, self.out.path());
        let file = format!("{}{}", program.name(), platform.suffix());
        let mut entries = vec![Entry::program(file, read(&built)?)];
        for path in self.licences()? {
            let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
            entries.push(Entry::text(name, read(&path)?));
        }
        entries.push(Entry::text("THIRD-PARTY.txt", notices.gather(program, platform)?.into_bytes()));
        entries.push(Entry::text("RUST.html", notices.rust("COPYRIGHT-library.html")?));
        if program == Program::Ink {
            entries.extend(shipped.iter().map(|(name, bytes)| Entry::text(name.clone(), bytes.clone())));
        }
        let folder = platform.folder(program);
        self.out.put(&platform.archive(program), |file| platform.format().write(file, &folder, &entries))
    }

    /// ink's own licence and those of its fonts.
    fn licences(&self) -> Result<Vec<PathBuf>> {
        let mut fonts = Vec::new();
        let folder = self.root.join(Self::FONTS);
        for entry in std::fs::read_dir(&folder).map_err(at(&folder))? {
            let path = entry.map_err(at(&folder))?.path();
            if path.extension().is_some_and(|end| end == "txt") {
                fonts.push(path);
            }
        }
        fonts.sort();
        Ok([self.root.join("LICENSE")].into_iter().chain(fonts).collect())
    }

    /// Where cargo builds, which `CARGO_TARGET_DIR` and a config can move away from the root.
    fn target(&self) -> Result<PathBuf> {
        #[derive(Deserialize)]
        struct Metadata {
            target_directory: PathBuf,
        }
        let mut cargo = Step::cargo();
        cargo.current_dir(self.root).args(["metadata", "--format-version=1", "--no-deps"]);
        let Metadata { target_directory } = serde_json::from_slice(&Tool(&mut cargo).said()?)?;
        Ok(target_directory)
    }

    /// Builds one program, and says where it is. What it is made of is written into it, for whoever looks for known holes.
    fn build(&self, program: Program, platform: Platform) -> Result<PathBuf> {
        let mut cargo = Step::cargo();
        cargo.current_dir(self.root).args(["auditable", platform.build(), "--release", "--locked", "--target"]);
        cargo.arg(platform.target()).args(["--package", program.package()]).args(platform.features());
        Tool(&mut cargo).shown()?;
        let folder = self.target()?.join(platform.to_string()).join("release");
        let built = folder.join(format!("{}{}", program.name(), platform.suffix()));
        listed(&built)?;
        Ok(built)
    }
}

/// Reads a file, and says which when it cannot.
fn read(path: &Path) -> Result<Vec<u8>> {
    std::fs::read(path).map_err(at(path))
}

/// That the list of the crates of a program is in it, for whoever looks for known holes.
fn listed(program: &Path) -> Result<()> {
    let found = auditable_extract::raw_auditable_data(&read(program)?).map(drop);
    found.map_err(|error| Error::other(format!("{} holds no list of its crates: {error:?}", program.display())))
}

#[cfg(test)]
mod tests {
    use super::{Dist, listed};

    #[test]
    fn a_program_built_without_the_list_of_its_crates_is_refused() {
        let plain = std::env::current_exe().unwrap();
        assert!(listed(&plain).unwrap_err().to_string().contains("no list of its crates"));
    }

    #[test]
    fn a_program_is_looked_for_where_cargo_was_told_to_build() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        for (path, text) in [
            ("Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.0.0\"\n[workspace]\n"),
            ("src/lib.rs", ""),
            (".cargo/config.toml", "[build]\ntarget-dir = \"elsewhere\"\n"),
        ] {
            std::fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
            std::fs::write(root.join(path), text).unwrap();
        }
        assert_eq!(Dist::of(&root).target().unwrap(), root.join("elsewhere"));
    }

    #[test]
    fn a_folder_of_licences_that_cannot_be_read_is_named() {
        let temp = tempfile::tempdir().unwrap();
        let error = Dist::of(temp.path()).licences().unwrap_err().to_string();
        assert!(error.contains(Dist::FONTS), "{error}");
    }

    #[test]
    fn every_licence_in_the_fonts_folder_goes_along() {
        let temp = tempfile::tempdir().unwrap();
        let fonts = temp.path().join(Dist::FONTS);
        std::fs::create_dir_all(&fonts).unwrap();
        for name in ["OFL.txt", "New.txt", "a.woff2"] {
            std::fs::write(fonts.join(name), name).unwrap();
        }
        let names: Vec<_> = Dist::of(temp.path()).licences().unwrap();
        let names: Vec<_> = names.iter().filter_map(|path| path.file_name().and_then(|name| name.to_str())).collect();
        assert_eq!(names, ["LICENSE", "New.txt", "OFL.txt"]);
    }
}
