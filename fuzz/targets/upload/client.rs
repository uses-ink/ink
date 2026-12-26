//! The end of rsync that sends, in protocol 27, which frames nothing it says.

use std::collections::BTreeMap;

use md4::{Digest as _, Md4};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _, DuplexStream, ReadHalf};

/// One name of the list.
pub struct Entry {
    /// `None` for a folder.
    pub bytes: Option<Vec<u8>>,
    pub wrong: bool,
}

pub struct Client<'a> {
    pub list: &'a BTreeMap<String, Entry>,
    pub delete: bool,
    pub unread: bool,
    pub cut: Option<u8>,
}

/// What the other end says, out of its frames.
struct Heard {
    from: ReadHalf<DuplexStream>,
    held: Vec<u8>,
}

impl Heard {
    /// The next number, or `None` once it says no more.
    async fn int(&mut self) -> Option<i32> {
        let bytes = self.bytes(4).await?;
        Some(i32::from_le_bytes(bytes.try_into().unwrap()))
    }

    async fn bytes(&mut self, length: usize) -> Option<Vec<u8>> {
        /// What a frame of the bytes of the protocol is marked with.
        const BYTES: u8 = 7;
        while self.held.len() < length {
            let mut head = [0; 4];
            self.from.read_exact(&mut head).await.ok()?;
            let mut frame = vec![0; u32::from_le_bytes([head[0], head[1], head[2], 0]) as usize];
            self.from.read_exact(&mut frame).await.ok()?;
            if head[3] == BYTES {
                self.held.extend(frame);
            }
        }
        Some(self.held.drain(..length).collect())
    }
}

impl Client<'_> {
    /// The version, the rules, and the list.
    fn hello(&self) -> Vec<u8> {
        let mut said = 27i32.to_le_bytes().to_vec();
        if self.delete {
            said.extend(0i32.to_le_bytes());
        }
        let listed = self.list.iter().map(|(name, entry)| {
            let length = entry.bytes.as_ref().map_or(0, Vec::len);
            (name.as_str(), length, if entry.bytes.is_some() { 0o100_644 } else { 0o040_755 })
        });
        for (name, bytes, mode) in [(".", 0, 0o040_755)].into_iter().chain(listed) {
            said.extend([1, u8::try_from(name.len()).unwrap()]);
            said.extend(name.as_bytes());
            for number in [i32::try_from(bytes).unwrap(), 1_700_000_000, mode] {
                said.extend(number.to_le_bytes());
            }
        }
        said.push(0);
        said.extend(i32::from(self.unread).to_le_bytes());
        said
    }

    pub async fn run(&self, near: DuplexStream) {
        let (mut from, mut to) = tokio::io::split(near);
        // It may hang up at any point, which what it did to the folder tells.
        let _ = to.write_all(&self.hello()).await;
        let mut plain = [0; 8];
        if from.read_exact(&mut plain).await.is_err() {
            return;
        }
        let seed = i32::from_le_bytes(plain[4..].try_into().unwrap());
        let mut heard = Heard { from, held: Vec::new() };
        // The list as both count it: by name, the top folder first.
        let names: Vec<&str> = ["."].into_iter().chain(self.list.keys().map(String::as_str)).collect();
        let (mut phases, mut sent) = (0, 0);
        while let Some(at) = heard.int().await {
            if at == -1 {
                phases += 1;
                if phases <= 2 {
                    let _ = to.write_all(&at.to_le_bytes()).await;
                }
                continue;
            }
            let Some(blocks) = heard.bytes(16).await else { break };
            let word = |from: usize| u32::from_le_bytes(blocks[from..from + 4].try_into().unwrap()) as usize;
            if heard.bytes(word(0) * (4 + word(8))).await.is_none() {
                break;
            }
            let entry = &self.list[names[usize::try_from(at).unwrap()]];
            let bytes = entry.bytes.as_ref().unwrap();
            let mut said = at.to_le_bytes().to_vec();
            said.extend(&blocks);
            if !bytes.is_empty() {
                said.extend(i32::try_from(bytes.len()).unwrap().to_le_bytes());
                said.extend(bytes);
            }
            said.extend(0i32.to_le_bytes());
            let sum = Md4::new().chain_update(seed.to_le_bytes()).chain_update(bytes).finalize();
            said.extend(sum.iter().map(|byte| byte ^ u8::from(entry.wrong)));
            if self.cut.is_some_and(|cut| cut % 8 == sent) {
                said.truncate(said.len() / 2);
                let _ = to.write_all(&said).await;
                break;
            }
            sent += 1;
            let _ = to.write_all(&said).await;
        }
        let _ = to.shutdown().await;
    }
}
