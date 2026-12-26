use std::io::{Error, ErrorKind, Result};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use disk::{Draft, Inbox};
use model::{Path, Place};
use tokio::io::{AsyncBufReadExt as _, AsyncRead, AsyncReadExt as _, AsyncWrite, AsyncWriteExt as _, BufReader};
use tokio::task::block_in_place;

use super::Target;
use super::line::Line;
use super::refusal::Refusal;

/// The end of an old scp that takes files. Each thing sent is answered: a zero to go on, or a one and a line of
/// what is wrong, which scp shows before it goes on with the next.
pub struct Intake<R, W> {
    inbox: Arc<Inbox>,
    from: BufReader<R>,
    to: W,
    target: Target,
    /// When the next file last changed, if that was said.
    changed: Option<SystemTime>,
    /// The folders being sent, each in the one before it.
    open: Vec<Place>,
    /// The most bytes of a line.
    said: usize,
    /// How many files were kept.
    kept: usize,
    /// How many things were not.
    refused: usize,
}

impl<R: AsyncRead + Unpin, W: AsyncWrite + Unpin> Intake<R, W> {
    /// How many bytes of a file are held at once.
    const PIECE: usize = 64 << 10;

    /// Takes what comes `from` a client into `target` of a writer's folder, in lines of at most `said` bytes and files.
    pub fn new(inbox: Arc<Inbox>, target: Target, said: usize, from: R, to: W) -> Self {
        let from = BufReader::new(from);
        Self { inbox, from, to, target, changed: None, open: Vec::new(), said, kept: 0, refused: 0 }
    }

    /// How many files were kept, and how many things were not.
    pub fn count(&self) -> (usize, usize) {
        (self.kept, self.refused)
    }

    /// Takes everything there is.
    ///
    /// # Errors
    /// When the client is gone, or cannot be understood. What was kept before that stays.
    pub async fn run(&mut self) -> Result<()> {
        let found = block_in_place(|| self.inbox.find(&self.target.place));
        if let (true, Place::At(path)) = (self.target.folder, &self.target.place)
            && let Err(error) = block_in_place(|| self.inbox.folders(path).and_then(|()| self.inbox.settle()))
        {
            return self.give_up(&disk::Refusal::of(&error).into()).await;
        }
        self.target.folder |= found.is_ok_and(|found| found.folder);
        self.go_on().await?;
        while let Some(line) = self.line().await? {
            match Line::read(&line) {
                Some(Line::File { bytes, name }) => self.file(bytes, name).await?,
                Some(Line::Folder { name }) => match self.folder(name) {
                    Ok(place) => {
                        self.changed = None;
                        self.open.push(place);
                        self.go_on().await?;
                    }
                    Err(refusal) => self.refuse(&refusal).await?,
                },
                Some(Line::End) if self.open.pop().is_some() => self.go_on().await?,
                Some(Line::Times { changed }) => {
                    self.changed = UNIX_EPOCH.checked_add(Duration::from_secs(changed));
                    self.go_on().await?;
                }
                Some(Line::Skipped) => self.refused += 1,
                Some(Line::Broken) => {
                    self.refused += 1;
                    return Ok(());
                }
                Some(Line::End) | None => return self.give_up(&Refusal::Strange).await,
            }
        }
        Ok(())
    }

    /// The next line without its end; `None` when there is no more.
    async fn line(&mut self) -> Result<Option<Vec<u8>>> {
        let mut line = Vec::new();
        (&mut self.from).take(self.said as u64).read_until(b'\n', &mut line).await?;
        match line.pop() {
            None => Ok(None),
            Some(b'\n') => Ok(Some(line)),
            Some(_) => Err(Error::new(ErrorKind::InvalidData, "a line that does not end")),
        }
    }

    /// Where something of this name goes. The first one is the target itself, when that is no folder to put it in.
    fn place(&self, name: Option<String>) -> std::result::Result<Place, Refusal> {
        let name = name.ok_or(Refusal::Text)?;
        match self.open.last() {
            // `scp -r notes/.` sends the folder by that name.
            None if name == "." || !self.target.folder => Ok(self.target.place.clone()),
            above => {
                let inside = above.unwrap_or(&self.target.place).inside(&name);
                inside.map(Place::At).map_err(|why| disk::Refusal::Name { name, why }.into())
            }
        }
    }

    fn folder(&self, name: Option<String>) -> std::result::Result<Place, Refusal> {
        let place = self.place(name)?;
        if let Place::At(path) = &place {
            let made = block_in_place(|| self.inbox.folders(path).and_then(|()| self.inbox.settle()));
            made.map_err(|error| disk::Refusal::of(&error))?;
        }
        Ok(place)
    }

    /// Room for the whole file, so that one there is none for is refused before it is sent.
    fn draft(&self, bytes: u64, name: Option<String>) -> std::result::Result<Draft, Refusal> {
        let Place::At(path) = self.place(name)? else { return Err(Refusal::Root) };
        let draft = |path: &Path| {
            let mut draft = self.inbox.draft(path)?;
            draft.resize(bytes)?;
            Ok::<_, exn::Exn<disk::Error>>(draft)
        };
        block_in_place(|| draft(&path)).map_err(|error| disk::Refusal::of(&error).into())
    }

    async fn file(&mut self, bytes: u64, name: Option<String>) -> Result<()> {
        let changed = self.changed.take();
        let mut draft = match self.draft(bytes, name) {
            Ok(draft) => draft,
            Err(refusal) => return self.refuse(&refusal).await,
        };
        self.go_on().await?;
        let (mut piece, mut at, mut wrong) = (Vec::with_capacity(Self::PIECE), 0, None);
        while at < bytes {
            piece.clear();
            let left = (bytes - at).min(Self::PIECE as u64);
            if (&mut self.from).take(left).read_buf(&mut piece).await? == 0 {
                return Err(ErrorKind::UnexpectedEof.into());
            }
            // All of it is read even so: scp asks how it went only at the end.
            if wrong.is_none() {
                wrong = block_in_place(|| draft.write(at, &piece)).err();
            }
            at += piece.len() as u64;
        }
        match self.from.read_u8().await {
            Ok(0) => {}
            // It could not read the file to its end, and filled it up.
            Ok(_) => {
                self.line().await?;
                self.refused += 1;
                return self.go_on().await;
            }
            // All of it is here, and the client is through. What has libssh2 in it, as curl does, says no more after that.
            // A connection that broke is another error: there may have been more to say.
            Err(error) if error.kind() == ErrorKind::UnexpectedEof => {}
            Err(error) => return Err(error),
        }
        let keep = || {
            changed.map(|changed| draft.date(changed)).transpose()?;
            draft.keep()?;
            self.inbox.settle()
        };
        match wrong.map_or_else(|| block_in_place(keep), Err) {
            Ok(()) => {
                self.kept += 1;
                self.go_on().await
            }
            Err(error) => self.refuse(&disk::Refusal::of(&error).into()).await,
        }
    }

    async fn go_on(&mut self) -> Result<()> {
        self.to.write_all(&[0]).await?;
        self.to.flush().await
    }

    async fn refuse(&mut self, refusal: &Refusal) -> Result<()> {
        self.refused += 1;
        self.answer(&refusal.line(1)).await
    }

    /// Says why nothing more is taken.
    async fn give_up(&mut self, refusal: &Refusal) -> Result<()> {
        self.refused += 1;
        self.answer(&refusal.line(2)).await
    }

    async fn answer(&mut self, line: &[u8]) -> Result<()> {
        self.to.write_all(line).await?;
        self.to.flush().await
    }
}
