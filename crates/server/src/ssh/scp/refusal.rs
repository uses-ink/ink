/// Why something is not taken, in one line that is safe to show.
#[derive(Debug, thiserror::Error)]
pub enum Refusal {
    /// The folder does not take it.
    #[error(transparent)]
    Disk(#[from] disk::Refusal),
    /// Its name is no text.
    #[error("a name is not UTF-8")]
    Text,
    /// It would take the place of everything.
    #[error("that is your whole folder")]
    Root,
    /// A folder was asked for as a file is.
    #[error("{0} is a folder: scp -r fetches it")]
    Folder(String),
    /// It is nothing scp says.
    #[error("ink does not understand this scp")]
    Strange,
}

impl Refusal {
    /// It as an answer of this kind: a one, after which scp goes on, or a two, after which it does not.
    pub fn line(&self, kind: u8) -> Vec<u8> {
        [&[kind], self.to_string().as_bytes(), b"\n"].concat()
    }
}
