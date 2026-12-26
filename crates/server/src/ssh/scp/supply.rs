#[cfg(test)]
mod tests;

use std::io::{Error, ErrorKind, Result};
use std::os::unix::fs::FileExt as _;
use std::sync::Arc;
use std::time::UNIX_EPOCH;

use disk::{Found, Inbox};
use model::{Handle, Path, Place};
use tokio::io::{AsyncBufReadExt as _, AsyncRead, AsyncReadExt as _, AsyncWrite, AsyncWriteExt as _, BufReader};
use tokio::task::block_in_place;

use super::Fetch;
use super::refusal::Refusal;
use super::star::Stars;

/// The end of an old scp that sends files. The client answers each thing: a zero to go on, or a one and a line of
/// what is wrong, which it has shown already.
///
/// What it does with a name is up to it, and an old one takes any. Each is one part of a [`Path`]: never `..`, and with
/// no slash, no backslash and no line end in it.
pub struct Supply<R, W> {
    inbox: Arc<Inbox>,
    from: BufReader<R>,
    to: W,
    fetch: Fetch,
    stars: Stars,
    /// What the whole folder is called at the client, which takes no empty name.
    whole: Handle,
    /// The most bytes of a line.
    said: usize,
    /// Whether all that was asked for was sent and taken.
    all: bool,
}

/// What is still to be said of what was asked for.
enum Next {
    /// All that is meant by a place the client named.
    Want(Place),
    /// All that is at a place.
    Send(Place),
    /// That a folder ends.
    End,
}

impl<R: AsyncRead + Unpin, W: AsyncWrite + Unpin> Supply<R, W> {
    /// How many bytes of a file are sent at once.
    const PIECE: usize = 64 << 10;

    /// Sends what a client wants to `fetch` from a writer's folder, which is `whole` when all of it is wanted, and
    /// hears lines of at most `said` bytes.
    pub fn new(inbox: Arc<Inbox>, fetch: Fetch, whole: Handle, said: usize, from: R, to: W) -> Self {
        Self { inbox, from: BufReader::new(from), to, fetch, stars: Stars::default(), whole, said, all: true }
    }

    /// Sends everything, and says whether all of it went well.
    ///
    /// # Errors
    /// When the client is gone, or gives up.
    pub async fn run(mut self) -> Result<bool> {
        // It says when it is ready.
        self.heard().await?;
        let mut left: Vec<Next> = std::mem::take(&mut self.fetch.places).into_iter().rev().map(Next::Want).collect();
        while let Some(next) = left.pop() {
            match next {
                Next::End => {
                    self.ask("E").await?;
                }
                Next::Want(place) => {
                    let meant = block_in_place(|| self.stars.meant(&self.inbox, place));
                    left.extend(meant.into_iter().rev().map(Next::Send));
                }
                Next::Send(place) => {
                    if let Some(inside) = self.send(&place).await? {
                        left.push(Next::End);
                        left.extend(inside.into_iter().rev().map(Next::Send));
                    }
                }
            }
        }
        Ok(self.all)
    }

    /// Sends a file, or says that a folder begins and gives what is in it.
    async fn send(&mut self, place: &Place) -> Result<Option<Vec<Place>>> {
        let found = match block_in_place(|| self.inbox.find(place)) {
            Ok(found) if found.folder && !self.fetch.folders => {
                self.refuse(&Refusal::Folder(self.name(place))).await?;
                return Ok(None);
            }
            Ok(found) => found,
            Err(error) => return self.missed(&error).await.map(|()| None),
        };
        match place {
            Place::At(path) if !found.folder => self.file(path).await.map(|()| None),
            _ => {
                let inside = match block_in_place(|| self.inbox.list(place)) {
                    Ok(inside) => inside,
                    Err(error) => return self.missed(&error).await.map(|()| None),
                };
                let name = self.name(place);
                if !self.dated(&found).await? || !self.ask(&format!("D0755 0 {name}")).await? {
                    return Ok(None);
                }
                // A name no writer could have given is none to send.
                let inside = inside.into_iter().filter_map(|(name, _)| place.inside(&name).ok());
                Ok(Some(inside.map(Place::At).collect()))
            }
        }
    }

    async fn file(&mut self, path: &Path) -> Result<()> {
        let file = match block_in_place(|| self.inbox.read(path)) {
            Ok(file) => file,
            Err(error) => return self.missed(&error).await,
        };
        let there = file.metadata()?;
        let found = Found { folder: false, bytes: there.len(), changed: there.modified().ok() };
        if !self.dated(&found).await? || !self.ask(&format!("C0644 {} {}", found.bytes, path.name())).await? {
            return Ok(());
        }
        let (mut piece, mut at) = (vec![0; Self::PIECE], 0);
        while at < found.bytes {
            let left = usize::try_from(found.bytes - at).unwrap_or(usize::MAX).min(Self::PIECE);
            let Some(piece) = piece.get_mut(..left) else { break };
            // It was said how long it is, and a file that is here is replaced and never shortened.
            block_in_place(|| file.read_exact_at(piece, at))?;
            self.to.write_all(piece).await?;
            at += left as u64;
        }
        self.to.write_all(&[0]).await?;
        self.to.flush().await?;
        match self.heard().await {
            // It has all it asked for. What has libssh2 in it, as curl does, leaves without a word.
            Err(error) if error.kind() == ErrorKind::UnexpectedEof => Ok(()),
            heard => heard.map(|_| ()),
        }
    }

    /// Says when the next thing last changed, if that was asked for; `false` when the client does not take it.
    async fn dated(&mut self, found: &Found) -> Result<bool> {
        let since = found.changed.and_then(|at| at.duration_since(UNIX_EPOCH).ok()).map(|since| since.as_secs());
        match since.filter(|_| self.fetch.times) {
            Some(at) => self.ask(&format!("T{at} 0 {at} 0")).await,
            None => Ok(true),
        }
    }

    fn name(&self, place: &Place) -> String {
        match place {
            Place::Root => self.whole.to_string(),
            Place::At(path) => path.name().to_owned(),
        }
    }

    /// Says a line, and gives whether the client goes along with it.
    async fn ask(&mut self, line: &str) -> Result<bool> {
        self.to.write_all(&[line.as_bytes(), b"\n"].concat()).await?;
        self.to.flush().await?;
        self.heard().await
    }

    async fn heard(&mut self) -> Result<bool> {
        let code = self.from.read_u8().await?;
        if code == 0 {
            return Ok(true);
        }
        self.all = false;
        let mut line = Vec::new();
        (&mut self.from).take(self.said as u64).read_until(b'\n', &mut line).await?;
        // Whatever is not a one ends it.
        if code == 1 { Ok(false) } else { Err(Error::new(ErrorKind::ConnectionAborted, "the client gave up")) }
    }

    async fn missed(&mut self, error: &exn::Exn<disk::Error>) -> Result<()> {
        self.refuse(&disk::Refusal::of(error).into()).await
    }

    /// Says why something is not sent. The client shows it, does not answer, and goes on.
    async fn refuse(&mut self, why: &Refusal) -> Result<()> {
        self.all = false;
        self.to.write_all(&why.line(1)).await?;
        self.to.flush().await
    }
}
