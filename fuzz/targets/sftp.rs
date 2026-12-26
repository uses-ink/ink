#![no_main]
//! Any calls of sftp, well framed or not: each has one answer, the folder keeps to its room, and what is said is safe
//! to show. Of calls that are well framed, the folder afterwards is what a plain model says of the answers.

#![expect(clippy::unwrap_used, clippy::indexing_slicing, reason = "a target: a panic is what it finds")]

#[expect(dead_code, clippy::unwrap_used, reason = "a target uses what it needs of it, and may panic")]
mod within;

#[path = "sftp/model.rs"]
mod model_of;
#[expect(dead_code, clippy::unwrap_used, reason = "a target uses what it needs of it, and may panic")]
mod plain;
mod press;

use std::sync::LazyLock;

use ink_server::fuzz;
use libfuzzer_sys::arbitrary::{self, Arbitrary};
use libfuzzer_sys::fuzz_target;
use model::Handle;
use model_of::{Answer, Model};
use plain::Plain;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::runtime::{Builder, Runtime};
use within::{ROOM, Within, plain};

static RUNTIME: LazyLock<Runtime> =
    LazyLock::new(|| Builder::new_multi_thread().worker_threads(1).enable_all().build().unwrap());

/// Names that are likely to meet each other, and some that lead out.
const NAMES: [&str; 12] =
    [".", "/", "a.md", "b.md", "d", "d/a.md", "d/e", "../out", "/../../x", "a\\b", "\u{1b}]0;x", ""];

#[derive(Debug, Arbitrary)]
enum Name {
    Known(u8),
    Any(Vec<u8>),
}

#[derive(Debug, Arbitrary)]
enum Op {
    Open(Name, u8),
    Close(u8),
    Read(u8, u64, u32),
    Write(u8, u16, Vec<u8>),
    Stat(Name, bool),
    Fstat(u8),
    Setstat(Name, Option<u16>),
    Fsetstat(u8, Option<u16>),
    Opendir(Name),
    Readdir(u8),
    Remove(Name),
    Mkdir(Name),
    Rmdir(Name),
    Realpath(Name),
    Rename(Name, Name),
    Posix(Name, Name),
    Fsync(u8),
    /// A packet of any kind, with anything in it.
    Raw(u8, Vec<u8>),
}

impl Name {
    fn bytes(&self) -> &[u8] {
        match self {
            Self::Known(at) => NAMES[usize::from(*at) % NAMES.len()].as_bytes(),
            Self::Any(bytes) => bytes,
        }
    }
}

#[derive(Default)]
struct Packet(Vec<u8>);

impl Packet {
    fn byte(mut self, byte: u8) -> Self {
        self.0.push(byte);
        self
    }

    fn word(mut self, word: u32) -> Self {
        self.0.extend(word.to_be_bytes());
        self
    }

    fn long(mut self, long: u64) -> Self {
        self.0.extend(long.to_be_bytes());
        self
    }

    fn text(self, text: &[u8]) -> Self {
        let mut packet = self.word(u32::try_from(text.len()).unwrap());
        packet.0.extend(text);
        packet
    }

    fn name(self, name: &Name) -> Self {
        self.text(name.bytes())
    }

    fn handle(self, number: u8) -> Self {
        self.text(&u32::from(number % 8).to_be_bytes())
    }

    fn attrs(self, size: Option<u16>) -> Self {
        match size {
            Some(size) => self.word(1).long(size.into()),
            None => self.word(0),
        }
    }
}

impl Op {
    fn packet(&self, id: u32) -> Vec<u8> {
        let head = |kind: u8| Packet::default().byte(kind).word(id);
        let packet = match self {
            Self::Open(name, flags) => head(3).name(name).word(u32::from(*flags & 0x3f)).attrs(None),
            Self::Close(number) => head(4).handle(*number),
            Self::Read(number, at, length) => head(5).handle(*number).long(*at).word(*length),
            Self::Write(number, at, bytes) => head(6).handle(*number).long((*at).into()).text(bytes),
            Self::Stat(name, link) => head(if *link { 7 } else { 17 }).name(name),
            Self::Fstat(number) => head(8).handle(*number),
            Self::Setstat(name, size) => head(9).name(name).attrs(*size),
            Self::Fsetstat(number, size) => head(10).handle(*number).attrs(*size),
            Self::Opendir(name) => head(11).name(name),
            Self::Readdir(number) => head(12).handle(*number),
            Self::Remove(name) => head(13).name(name),
            Self::Mkdir(name) => head(14).name(name).attrs(None),
            Self::Rmdir(name) => head(15).name(name),
            Self::Realpath(name) => head(16).name(name),
            Self::Rename(from, to) => head(18).name(from).name(to),
            Self::Posix(from, to) => head(200).text(b"posix-rename@openssh.com").name(from).name(to),
            Self::Fsync(number) => head(200).text(b"fsync@openssh.com").handle(*number),
            Self::Raw(kind, bytes) => {
                let mut packet = head(*kind);
                packet.0.extend(bytes);
                packet
            }
        };
        Packet::default().text(&packet.0).0
    }
}

fuzz_target!(|ops: Vec<Op>| {
    let within = Within::new();
    let files = within.path("ink/writers/wren/folder");
    let before = Plain::seeded(files.as_std_path());
    let press = press::of(&within);
    let handle: Handle = "wren".parse().unwrap();
    let packets: Vec<Vec<u8>> = ops.iter().take(64).zip(0..).map(|(op, id)| op.packet(id)).collect();
    let asked = packets.len();
    let (near, far) = tokio::io::duplex(1 << 16);
    let (answers, told) = RUNTIME.block_on(async {
        let (mut from, mut to) = tokio::io::split(near);
        let send = async move {
            // It may hang up on a packet it cannot take.
            let _ = to.write_all(&packets.concat()).await;
            let _ = to.shutdown().await;
        };
        let hear = async move {
            let mut answers = Vec::new();
            from.read_to_end(&mut answers).await.unwrap();
            answers
        };
        let ((), answers, told) = tokio::join!(send, hear, fuzz::sftp(&press, &handle, far));
        (answers, told.unwrap())
    });
    plain(&told.replace('\n', " "));
    let mut left = &answers[..];
    let mut heard = Vec::new();
    while let Some((length, rest)) = left.split_first_chunk::<4>() {
        let (answer, rest) = rest.split_at(u32::from_be_bytes(*length) as usize);
        left = rest;
        heard.push(Answer::read(answer));
    }
    assert_eq!(heard.len(), asked, "every call has one answer");
    within.check("ink/writers/wren/folder", &["ink"]);
    // Anything may be in a packet written by hand, so its answer says nothing a model can go by.
    if ops.iter().take(64).any(|op| matches!(op, Op::Raw(..))) {
        return;
    }
    let mut model = Model::new(before);
    for (id, answer) in (0..).zip(heard) {
        model.take(&ops[id], &answer);
    }
    model.check(files.as_std_path(), &press.desk(&handle).unwrap().inbox);
});
