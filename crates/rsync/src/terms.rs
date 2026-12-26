use bitflags::bitflags;
use tokio::io::{AsyncRead, AsyncWrite};

use crate::error::{Error, Result};
use crate::order::Order;
use crate::sum::Sum;
use crate::token::Squeeze;
use crate::wire::{Reader, Writer};

/// What both sides agree on before anything is sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Terms {
    /// The protocol both speak.
    pub version: i32,
    /// How files and blocks are summed up.
    pub sum: Sum,
    /// What goes into every sum, so that nobody can plan for two files that share one.
    pub seed: i32,
    /// How the bytes sent are compressed.
    pub squeeze: Squeeze,
    /// What the client can do of what ink asked for.
    pub able: Able,
}

bitflags! {
    /// What this side asks for, of what the client says it can do.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Able: u32 {
        /// The end of the list tells of files that could not be read.
        const ENDS = 1 << 3;
        /// The seed goes before the bytes of a block.
        const SEEDS = 1 << 5;
        /// The marks of an entry of the list are a number, and what sums to use is talked over.
        const MARKS = 1 << 7;
        /// The names of the owner and group with number 0 are sent.
        const ROOTS = 1 << 8;
    }
}

impl Able {
    /// What the letters of a client come to.
    pub fn read(letters: &str) -> Self {
        let each = [('f', Self::ENDS), ('C', Self::SEEDS), ('v', Self::MARKS), ('u', Self::ROOTS)];
        each.into_iter().filter(|(letter, _)| letters.contains(*letter)).map(|(_, able)| able).collect()
    }
}

impl Terms {
    /// The protocols ink speaks.
    const LEAST: i32 = 27;
    const MOST: i32 = 31;

    /// Comes to terms with a client.
    pub async fn agree<R, W>(order: &Order, seed: i32, from: &mut Reader<R>, to: &mut Writer<W>) -> Result<Self>
    where
        R: AsyncRead + Unpin,
        W: AsyncWrite + Unpin,
    {
        to.int(Self::MOST).await?;
        to.flush().await?;
        let theirs = from.int().await?;
        if theirs < Self::LEAST {
            exn::bail!(Error::Old { theirs, least: Self::LEAST });
        }
        let version = theirs.min(Self::MOST);
        from.speak(version);
        to.speak(version);
        let able = if version < 30 { Able::empty() } else { order.able };
        if version >= 30 {
            to.small(able.bits()).await?;
        }
        let talks = able.contains(Able::MARKS);
        if talks {
            to.text(&Self::names(&Sum::OFFERED)).await?;
            if order.squeezed {
                to.text(&Self::names(&Squeeze::OFFERED)).await?;
            }
            to.flush().await?;
        }
        let sum = match version {
            _ if talks => Self::pick(&from.text().await?)?,
            30.. => Sum::Md5,
            _ => Sum::Old,
        };
        let squeeze = match order.squeezed {
            false => Squeeze::None,
            true if talks => Self::pick(&from.text().await?)?,
            true => Squeeze::Zlib,
        };
        let squeeze = if order.loose { Squeeze::None } else { squeeze };
        to.int(seed).await?;
        // Later versions send even the list in frames.
        to.frame().await?;
        if version >= 30 {
            from.frame();
        }
        Ok(Self { version, sum, seed, squeeze, able })
    }

    fn names<T: Copy + Into<&'static str>>(all: &[T]) -> String {
        let names: Vec<&str> = all.iter().map(|one| (*one).into()).collect();
        names.join(" ")
    }

    /// The first a client names that ink knows: a client goes by its own order.
    fn pick<T: std::str::FromStr>(names: &[u8]) -> Result<T> {
        let names = str::from_utf8(names).map_err(|_| Error::Strange("names that are not UTF-8"))?;
        let known = names.split(' ').find_map(|name| name.parse().ok());
        Ok(known.ok_or_else(|| Error::Offers { offers: names.to_owned() })?)
    }
}
