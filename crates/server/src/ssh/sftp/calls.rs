use disk::Error;
use model::Place;
use russh_sftp::extensions::{self, FsyncExtension, LimitsExtension, PosixRenameExtension};
use russh_sftp::protocol::{
    Attrs, Data, ExtendedReply, File, FileAttributes, Handle, Name, OpenFlags, Packet, SftpHandle, SftpString, Status,
    StatusCode, Version,
};
use russh_sftp::server::{Handler, StatusReply};

use super::attributes::Attributes;
use super::open::Open;
use super::{Reply, Sftp};

#[expect(clippy::unused_async_trait_impl, reason = "the trait asks for futures, and `async fn` is how one is written")]
impl Handler for Sftp {
    type Error = StatusReply;

    fn unimplemented(&self) -> StatusReply {
        StatusCode::OpUnsupported.into()
    }

    #[expect(clippy::disallowed_types, reason = "the trait asks for it; it is not read")]
    async fn init(&mut self, _: u32, _: std::collections::HashMap<String, String>) -> Reply<Version> {
        let mut version = Version::new();
        for name in [extensions::LIMITS, extensions::POSIX_RENAME, extensions::FSYNC] {
            version.extensions.insert(name.to_owned(), "1".to_owned());
        }
        Ok(version)
    }

    async fn open(&mut self, id: u32, name: SftpString, flags: OpenFlags, _: FileAttributes) -> Reply<Handle> {
        let (path, seat) = (Self::path(&name)?, self.seat()?);
        let write = flags.intersects(OpenFlags::WRITE | OpenFlags::APPEND);
        let open = Self::work(|| {
            // A session may last for days, and the host shut them out meanwhile.
            if write {
                self.press.ask(&self.whose);
            }
            if write { Open::file(&self.inbox, &path, flags) } else { self.read_at(&path, flags) }
        });
        let open = open.map_err(|error| if write { self.refuse(&error) } else { self.says(&error) })?;
        self.hold(id, open, seat)
    }

    async fn close(&mut self, id: u32, handle: SftpHandle) -> Reply<Status> {
        let open = self.open.remove(&Self::number(&handle)?);
        match open.ok_or_else(|| StatusCode::Failure.with_message("no such handle"))?.0 {
            Open::Write { draft, gone: false, .. } => {
                let kept = self.changed(id, Self::work(|| draft.keep()))?;
                self.tell(|changes| changes.sent = true);
                Ok(kept)
            }
            // Dropped, it never was.
            Open::Write { .. } => {
                self.counted();
                Ok(Self::fine(id))
            }
            Open::Read { .. } | Open::List(_) => Ok(Self::fine(id)),
            Open::Lost(why) => Err(Open::lost(&why)),
        }
    }

    async fn read(&mut self, id: u32, handle: SftpHandle, offset: u64, len: u32) -> Reply<Data> {
        let open = self.opened(&handle)?;
        let bytes = Self::work(|| open.read(offset, len.min(Self::READ)))?.map_err(|error| self.says(&error))?;
        if bytes.is_empty() { Err(StatusCode::Eof.into()) } else { Ok(Data { id, data: bytes }) }
    }

    async fn write(&mut self, id: u32, handle: SftpHandle, offset: u64, bytes: Vec<u8>) -> Reply<Status> {
        let open = self.opened(&handle)?;
        let done = Self::work(|| open.write(offset, &bytes))?;
        self.written(id, done)
    }

    async fn lstat(&mut self, id: u32, path: SftpString) -> Reply<Attrs> {
        self.look(id, &path)
    }

    async fn stat(&mut self, id: u32, path: SftpString) -> Reply<Attrs> {
        self.look(id, &path)
    }

    async fn fstat(&mut self, id: u32, handle: SftpHandle) -> Reply<Attrs> {
        let found = self.opened(&handle)?.found()?.map_err(|error| self.says(&error))?;
        Ok(Attrs { id, attrs: Attributes::of(&found) })
    }

    /// Permissions mean nothing here, and clients set them after every file. When it last changed is kept: many go by that
    /// to send only what is new.
    async fn setstat(&mut self, id: u32, path: SftpString, attrs: FileAttributes) -> Reply<Status> {
        let place = Self::place(&path)?;
        if let Some(bytes) = attrs.size {
            self.resize(id, &Self::path(&path)?, bytes)?;
        }
        if let (Some(changed), Place::At(path)) = (Attributes::changed(&attrs), &place) {
            self.date(path, changed).map_err(|error| self.says(&error))?;
        }
        Ok(Self::fine(id))
    }

    async fn fsetstat(&mut self, id: u32, handle: SftpHandle, attrs: FileAttributes) -> Reply<Status> {
        let open = self.opened(&handle)?;
        let done = attrs.size.map(|bytes| Self::work(|| open.resize(bytes))).transpose()?;
        // Last, for a new length is a change too.
        let dated = Attributes::changed(&attrs).map_or(Ok(()), |changed| Self::work(|| open.date(changed)));
        if let Some(done) = done {
            self.written(id, done)?;
        }
        dated.map_err(|error| self.says(&error))?;
        Ok(Self::fine(id))
    }

    async fn opendir(&mut self, id: u32, path: SftpString) -> Reply<Handle> {
        let (place, seat) = (Self::place(&path)?, self.seat()?);
        let list = Self::work(|| self.inbox.list(&place)).map_err(|error| self.says(&error))?;
        self.hold(id, Open::List(list.into_iter()), seat)
    }

    async fn readdir(&mut self, id: u32, handle: SftpHandle) -> Reply<Name> {
        let Open::List(left) = self.opened(&handle)? else { return Err(StatusCode::Failure.into()) };
        let names: Vec<_> = left.take(Self::NAMES).collect();
        if names.is_empty() { Err(StatusCode::Eof.into()) } else { Ok(Self::named(id, names)) }
    }

    async fn remove(&mut self, id: u32, name: SftpString) -> Reply<Status> {
        let path = Self::path(&name)?;
        Sftp::remove(self, id, &path)
    }

    /// An empty folder changes no site, so there is nothing to build after this.
    async fn mkdir(&mut self, id: u32, path: SftpString, _: FileAttributes) -> Reply<Status> {
        let path = Self::path(&path)?;
        match Self::work(|| self.inbox.folder(&path).and_then(|()| self.inbox.settle())) {
            Ok(()) => Ok(Self::fine(id)),
            // `scp -r` makes every folder again and goes on when it is there.
            Err(error) if matches!(*error, Error::Exists { .. }) => Err(self.says(&error)),
            Err(error) => Err(self.refuse(&error)),
        }
    }

    async fn rmdir(&mut self, id: u32, path: SftpString) -> Reply<Status> {
        let path = Self::path(&path)?;
        Sftp::rmdir(self, id, &path)
    }

    async fn realpath(&mut self, id: u32, path: SftpString) -> Reply<Name> {
        let full = match Self::place(&path)? {
            Place::Root => "/".to_owned(),
            Place::At(path) => format!("/{path}"),
        };
        Ok(Name { id, files: vec![File::dummy(full)] })
    }

    async fn rename(&mut self, id: u32, from: SftpString, to: SftpString) -> Reply<Status> {
        Sftp::rename(self, id, &from, &to, false)
    }

    async fn extended(&mut self, id: u32, request: String, bytes: Vec<u8>) -> Reply<Packet> {
        let bad = |_| StatusReply::new(StatusCode::BadMessage);
        let mut bytes = bytes.into();
        match request.as_str() {
            extensions::LIMITS => {
                let most = LimitsExtension {
                    max_packet_len: 256 << 10,
                    max_read_len: Self::READ.into(),
                    max_write_len: Self::READ.into(),
                    max_open_handles: self.most as u64,
                };
                let bytes = russh_sftp::ser::to_bytes(&most).map_err(bad)?.to_vec();
                Ok(ExtendedReply { id, data: bytes }.into())
            }
            extensions::POSIX_RENAME => {
                let PosixRenameExtension { oldpath, newpath } = russh_sftp::de::from_bytes(&mut bytes).map_err(bad)?;
                Sftp::rename(self, id, &oldpath, &newpath, true).map(Into::into)
            }
            // A file is safe once it is closed and kept; before that there is nothing to make safe.
            extensions::FSYNC => {
                let FsyncExtension { handle } = russh_sftp::de::from_bytes(&mut bytes).map_err(bad)?;
                self.opened(&handle).map(|_| Self::fine(id).into())
            }
            _ => Err(StatusCode::OpUnsupported.into()),
        }
    }
}
