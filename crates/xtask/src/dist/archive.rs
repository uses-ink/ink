use std::fs::File;
use std::io::{Error, Result, Write as _};
use std::path::Path;

use flate2::Compression;
use flate2::write::GzEncoder;
use zip::write::{SimpleFileOptions, ZipWriter};

use super::platform::Format;

/// A file of an archive.
pub struct Entry {
    name: String,
    bytes: Vec<u8>,
    /// What may be done with it on unix.
    mode: u32,
}

impl Entry {
    pub fn program(name: impl Into<String>, bytes: Vec<u8>) -> Self {
        Self { name: name.into(), bytes, mode: 0o755 }
    }

    pub fn text(name: impl Into<String>, bytes: Vec<u8>) -> Self {
        Self { name: name.into(), bytes, mode: 0o644 }
    }
}

impl Format {
    pub fn suffix(self) -> &'static str {
        match self {
            Self::Tar => ".tar.gz",
            Self::Zip => ".zip",
        }
    }

    /// Writes an archive of these files. Nothing of when or by whom is in it, so the same files give the same bytes.
    pub fn write(self, path: &Path, entries: &[Entry]) -> Result<()> {
        let file = File::create(path)?;
        match self {
            Self::Tar => {
                let mut tar = tar::Builder::new(GzEncoder::new(file, Compression::best()));
                for entry in entries {
                    let mut header = tar::Header::new_gnu();
                    header.set_size(u64::try_from(entry.bytes.len()).map_err(Error::other)?);
                    header.set_mode(entry.mode);
                    header.set_mtime(0);
                    tar.append_data(&mut header, &entry.name, entry.bytes.as_slice())?;
                }
                tar.into_inner()?.finish()?;
            }
            Self::Zip => {
                let mut zip = ZipWriter::new(file);
                for entry in entries {
                    let options = SimpleFileOptions::default().unix_permissions(entry.mode);
                    zip.start_file(entry.name.as_str(), options).map_err(Error::other)?;
                    zip.write_all(&entry.bytes)?;
                }
                zip.finish().map_err(Error::other)?;
            }
        }
        Ok(())
    }
}
