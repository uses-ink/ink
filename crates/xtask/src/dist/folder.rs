use std::fmt::Write as _;
use std::io::{Error, ErrorKind, Result};
use std::path::{Path, PathBuf};

use sha2::{Digest as _, Sha256};
use strum::VariantArray as _;
use tempfile::NamedTempFile;

use super::platform::Platform;
use crate::at;

/// `target/dist`, where the archives of a release and their sums are.
pub struct Folder(PathBuf);

impl Folder {
    const SUMS: &'static str = "SHA256SUMS";

    pub fn at(path: PathBuf) -> Self {
        Self(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    /// Takes away what an earlier run made, so that no archive stays beside sums that do not know it.
    pub fn clear(&self) -> Result<()> {
        std::fs::create_dir_all(&self.0).map_err(at(&self.0))?;
        let archives = Platform::VARIANTS
            .iter()
            .flat_map(|platform| platform.programs().iter().map(|&program| platform.archive(program)));
        for name in archives.chain([Self::SUMS.to_owned()]) {
            let path = self.0.join(name);
            match std::fs::remove_file(&path) {
                Err(error) if error.kind() != ErrorKind::NotFound => return Err(at(&path)(error)),
                _ => {}
            }
        }
        Ok(())
    }

    /// Writes a file that has its name only once it is whole.
    pub fn put(&self, name: &str, write: impl FnOnce(&mut std::fs::File) -> Result<()>) -> Result<PathBuf> {
        let mut file = NamedTempFile::new_in(&self.0)?;
        write(file.as_file_mut())?;
        // A temporary file is its owner's alone, and these are for whoever downloads or serves them.
        #[cfg(unix)]
        file.as_file().set_permissions(std::os::unix::fs::PermissionsExt::from_mode(0o644))?;
        let path = self.0.join(name);
        file.persist(&path)?;
        Ok(path)
    }

    /// Writes the sums as `sha256sum -c` reads them.
    pub fn sum(&self, made: &[PathBuf]) -> Result<()> {
        let mut lines = String::new();
        for path in made {
            let name = path.file_name().and_then(|name| name.to_str());
            let name = name.ok_or_else(|| Error::other(format!("{} has no name to sum", path.display())))?;
            for byte in Sha256::digest(super::read(path)?) {
                let _ = write!(lines, "{byte:02x}");
            }
            let _ = writeln!(lines, "  {name}");
        }
        self.put(Self::SUMS, |file| std::io::Write::write_all(file, lines.as_bytes())).map(drop)
    }
}

#[cfg(test)]
mod tests {
    use super::Folder;
    use crate::dist::platform::{Platform, Program};

    #[test]
    fn what_an_earlier_run_made_goes_and_nothing_else() {
        let temp = tempfile::tempdir().unwrap();
        let folder = Folder::at(temp.path().to_owned());
        let old = [Platform::Linux.archive(Program::Ink), Platform::Windows.archive(Program::Ink), "SHA256SUMS".into()];
        for name in old.iter().map(String::as_str).chain(["mine.tar.gz"]) {
            std::fs::write(temp.path().join(name), "x").unwrap();
        }
        folder.clear().unwrap();
        assert!(old.iter().all(|name| !temp.path().join(name).exists()));
        assert!(temp.path().join("mine.tar.gz").exists());
    }

    #[cfg(unix)]
    #[test]
    fn all_may_read_an_archive_and_the_sums() {
        use std::os::unix::fs::PermissionsExt as _;

        let temp = tempfile::tempdir().unwrap();
        let folder = Folder::at(temp.path().to_owned());
        let archive = folder.put("a", |_| Ok(())).unwrap();
        folder.sum(std::slice::from_ref(&archive)).unwrap();
        for path in [archive, temp.path().join("SHA256SUMS")] {
            let mode = std::fs::metadata(&path).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o644, "{}", path.display());
        }
    }

    #[test]
    fn a_file_that_was_not_written_whole_has_no_name() {
        let temp = tempfile::tempdir().unwrap();
        let folder = Folder::at(temp.path().to_owned());
        assert!(folder.put("a", |_| Err(std::io::Error::other("stopped"))).is_err());
        assert_eq!(std::fs::read_dir(temp.path()).unwrap().count(), 0);
    }

    #[test]
    fn the_sums_are_those_sha256sum_reads() {
        let temp = tempfile::tempdir().unwrap();
        let folder = Folder::at(temp.path().to_owned());
        let made = folder.put("a", |file| std::io::Write::write_all(file, b"a")).unwrap();
        folder.sum(&[made]).unwrap();
        let sums = std::fs::read_to_string(temp.path().join("SHA256SUMS")).unwrap();
        assert_eq!(sums, "ca978112ca1bbdcafac231b39a23dc4da786eff8147c4e72b9807785afee48bb  a\n");
    }
}
