mod entries;
mod entry;
mod marks;
mod order;

use tokio::io::AsyncRead;

pub use entry::{Entry, Kind};

use crate::error::{Error, Result};
use crate::order::Order;
use crate::terms::{Able, Terms};
use crate::wire::Reader;
use entries::{Entries, name};

/// Reads the list of all that is sent, in the order both sides count it by.
pub async fn read<R: AsyncRead + Unpin>(
    order: &Order,
    terms: &Terms,
    most: usize,
    from: &mut Reader<R>,
) -> Result<Vec<Entry>> {
    let mut list = Vec::new();
    let mut entries = Entries::new(order.fields, *terms);
    while let Some(entry) = entries.next(from).await? {
        if list.len() >= most {
            exn::bail!(Error::Many { limit: most });
        }
        list.push(entry);
    }
    if !order.fields.numeric {
        for _ in [order.fields.owner, order.fields.group].into_iter().filter(|sent| *sent) {
            names(terms, from).await?;
        }
    }
    if terms.version < 30 {
        let code = from.int().await?;
        from.note(code);
    }
    order::sort(&mut list, terms.version);
    Ok(list)
}

/// Reads past the names of owners or groups.
async fn names<R: AsyncRead + Unpin>(terms: &Terms, from: &mut Reader<R>) -> Result<()> {
    while from.id().await? != 0 {
        name(from).await?;
    }
    if terms.able.contains(Able::ROOTS) { name(from).await } else { Ok(()) }
}
