//! How a pack is written: from an empty one on, each thing at its end.

use std::fs::File;
use std::io::{BufWriter, ErrorKind, Seek as _, SeekFrom, Write as _};

use camino::Utf8Path;
use exn::ResultExt;

use super::head::Head;
use super::{Pack, Span};
use crate::error::Error;

impl Pack {
    /// An empty pack beside the place of the one in `folder`, instead of any that was left there.
    pub(super) fn beside(folder: &Utf8Path) -> exn::Result<File, Error> {
        let path = folder.join(Self::NEXT);
        let failed = || Error::Write { path: path.clone() };
        match std::fs::remove_file(&path) {
            Err(error) if error.kind() != ErrorKind::NotFound => return Err(error).or_raise(failed),
            _ => {}
        }
        let file = File::options().read(true).write(true).create_new(true).open(&path).or_raise(failed)?;
        Head::room(&file).or_raise(failed)?;
        Ok(file)
    }

    /// Where what is new goes. What a write that failed left there is nobody's.
    pub(super) fn end(mut file: &File) -> std::io::Result<BufWriter<&File>> {
        file.seek(SeekFrom::End(0))?;
        Ok(BufWriter::with_capacity(Self::PIECE, file))
    }

    pub(super) fn add(out: &mut BufWriter<&File>, bytes: &[u8]) -> std::io::Result<Span> {
        let span = Span { at: out.stream_position()?, len: u64::try_from(bytes.len()).unwrap_or(u64::MAX) };
        out.write_all(bytes)?;
        Ok(span)
    }
}
