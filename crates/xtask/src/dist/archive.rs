use std::io::{Error, Result, Seek, Write};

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

    /// Writes an archive of these files, all in `folder`. Nothing of when or by whom is in it, so the same files give the
    /// same bytes.
    pub fn write(self, file: impl Write + Seek, folder: &str, entries: &[Entry]) -> Result<()> {
        match self {
            Self::Tar => {
                let mut tar = tar::Builder::new(GzEncoder::new(file, Compression::best()));
                for entry in entries {
                    let mut header = tar::Header::new_gnu();
                    header.set_size(u64::try_from(entry.bytes.len()).map_err(Error::other)?);
                    header.set_mode(entry.mode);
                    header.set_mtime(0);
                    tar.append_data(&mut header, format!("{folder}/{}", entry.name), entry.bytes.as_slice())?;
                }
                tar.into_inner()?.finish()?;
            }
            Self::Zip => {
                let mut zip = ZipWriter::new(file);
                for entry in entries {
                    let options = SimpleFileOptions::default().unix_permissions(entry.mode);
                    zip.start_file(format!("{folder}/{}", entry.name), options).map_err(Error::other)?;
                    zip.write_all(&entry.bytes)?;
                }
                zip.finish().map_err(Error::other)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Read as _};

    use super::{Entry, Format};

    fn packed(format: Format) -> Vec<u8> {
        let entries = [Entry::program("ink", b"program".to_vec()), Entry::text("man/ink.1", b"page".to_vec())];
        let mut file = Cursor::new(Vec::new());
        format.write(&mut file, "ink-somewhere", &entries).unwrap();
        file.into_inner()
    }

    #[test]
    fn a_tar_is_one_folder_with_its_modes_and_the_same_each_time() {
        let bytes = packed(Format::Tar);
        assert_eq!(bytes, packed(Format::Tar));
        let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(bytes.as_slice()));
        let found: Vec<_> = tar
            .entries()
            .unwrap()
            .map(|entry| {
                let entry = entry.unwrap();
                let header = entry.header();
                let path = entry.path().unwrap().display().to_string();
                (path, header.mode().unwrap(), header.mtime().unwrap(), header.uid().unwrap_or(0))
            })
            .collect();
        let expected = [("ink-somewhere/ink", 0o755), ("ink-somewhere/man/ink.1", 0o644)];
        assert_eq!(found, expected.map(|(path, mode)| (path.to_owned(), mode, 0, 0)));
    }

    #[test]
    fn a_zip_is_one_folder_and_the_same_each_time() {
        let bytes = packed(Format::Zip);
        assert_eq!(bytes, packed(Format::Zip));
        let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        assert_eq!(zip.len(), 2);
        let mut text = String::new();
        zip.by_name("ink-somewhere/man/ink.1").unwrap().read_to_string(&mut text).unwrap();
        assert_eq!(text, "page");
    }
}
