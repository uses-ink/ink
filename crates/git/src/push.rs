mod able;
mod read;

use gix_hash::ObjectId;
use gix_ref::FullName;
use tokio::io::AsyncRead;

use crate::error::{Error, Refusal, Result};
use crate::line::{Lines, Reader};
use crate::{HASH, repo};
use able::{Able, Offer};
use read::Line;

/// What a client asks to have changed.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Push {
    pub changes: Vec<Change>,
    /// What the client can do, of what ink offered.
    able: Vec<Able>,
}

/// One ref to move; `None` is where there is none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub name: FullName,
    pub old: Option<ObjectId>,
    pub new: Option<ObjectId>,
}

impl Push {
    /// What stands for a ref when there is none to put what ink can do on.
    const NONE: &str = "capabilities^{}";

    /// What is said first: where `main` is, and what ink can do.
    pub fn hello(tip: Option<ObjectId>) -> Result<Lines> {
        let name = if tip.is_some() { repo::MAIN } else { Self::NONE };
        let tip = tip.unwrap_or(ObjectId::null(HASH));
        let mut lines = Lines::default();
        lines.text(format!("{tip} {name}\0{Offer}").as_bytes())?;
        lines.end()?;
        Ok(lines)
    }

    /// Reads what is asked, in no more than `most` bytes. A client with nothing to change asks for nothing.
    pub async fn read(from: &mut (impl AsyncRead + Unpin), most: usize) -> Result<Self> {
        let (mut push, mut from) = (Self::default(), Reader::new(from, most));
        while let Some(line) = from.next().await? {
            if let Line::Change(change, able) = Line::read(&line).ok_or(Error::Strange("a change that is none"))? {
                push.changes.push(change);
                push.able.extend(able);
            }
        }
        Ok(push)
    }

    /// Whether a pack comes after what is asked.
    pub fn packed(&self) -> bool {
        self.changes.iter().any(|change| change.new.is_some())
    }

    /// The answer: why the whole push failed, if it did, and what became of each change.
    pub fn answer(&self, whole: Option<&Refusal>, each: &[(Change, Option<Refusal>)]) -> Result<Lines> {
        let mut lines = Lines::default();
        if !self.able.contains(&Able::ReportStatus) {
            return Ok(lines);
        }
        lines.text(whole.map_or_else(|| "unpack ok".to_owned(), |why| format!("unpack {why}")).as_bytes())?;
        for (Change { name, .. }, refused) in each {
            // A name need not be UTF-8, and git looks for the very bytes it sent.
            let name: &[u8] = name.as_bstr();
            let no = |why: &Refusal| [b"ng ", name, b" ", why.to_string().as_bytes()].concat();
            lines.text(&match refused {
                None => [b"ok ", name].concat(),
                // One that says the name again may not fit. One that does not fits wherever the client's own line did.
                Some(why) => {
                    Some(no(why)).filter(|line| line.len() <= Lines::TEXT).unwrap_or_else(|| no(&Refusal::Ref))
                }
            })?;
        }
        lines.end()?;
        if self.able.contains(&Able::SideBand) { lines.banded() } else { Ok(lines) }
    }
}

#[cfg(test)]
mod tests {
    use super::{Able, Push};
    use crate::error::{Error, Refusal};
    use crate::line::Lines;

    const ONE: &str = "1111111111111111111111111111111111111111";
    const NONE: &str = "0000000000000000000000000000000000000000";

    async fn read(lines: &[&str]) -> Result<Push, Error> {
        let mut said = Lines::default();
        for line in lines {
            said.text(line.as_bytes()).unwrap();
        }
        said.end().unwrap();
        Push::read(&mut said.as_bytes(), 1000).await.map_err(|error| (*error).clone())
    }

    #[tokio::test]
    async fn a_push_is_read_and_answered() {
        let first = format!("{NONE} {ONE} refs/heads/main\0 report-status side-band-64k agent=git/2");
        let push = read(&[&format!("shallow {ONE}"), &first, &format!("{ONE} {NONE} refs/heads/b")]).await.unwrap();
        assert_eq!(push.able, [Able::ReportStatus, Able::SideBand]);
        let [main, other] = &push.changes[..] else { panic!("{push:?}") };
        assert!(push.packed());
        assert_eq!((main.old, main.new.map(|id| id.to_string())), (None, Some(ONE.to_owned())));
        assert_eq!((other.new, other.name.as_bstr().to_string()), (None, "refs/heads/b".to_owned()));
        let each = [(main.clone(), None), (other.clone(), Some(Refusal::Ref))];
        let answer = push.answer(None, &each).unwrap();
        let plain = "000eunpack ok\n0017ok refs/heads/main\n0028ng refs/heads/b ink keeps main only\n0000";
        assert_eq!(answer.as_bytes(), format!("{:04x}\x01{plain}0000", plain.len() + 5).as_bytes());
        assert_eq!(read(&[]).await.unwrap(), Push::default());
        let gone = read(&[&format!("{ONE} {NONE} refs/heads/main")]).await.unwrap();
        assert!(!gone.packed(), "nothing comes after what only deletes");
    }

    #[tokio::test]
    async fn a_branch_with_a_name_as_long_as_a_line_is_answered() {
        let ids = format!("{ONE} {NONE} refs/heads/");
        let name = "x".repeat(Lines::TEXT - ids.len() - "\0report-status".len());
        let mut said = Lines::default();
        said.text(format!("{ids}{name}\0report-status").as_bytes()).unwrap();
        said.end().unwrap();
        let push = Push::read(&mut said.as_bytes(), 1 << 20).await.unwrap();
        let answer = push.answer(None, &[(push.changes[0].clone(), Some(Refusal::Branch { name }))]).unwrap();
        assert!(answer.as_bytes().ends_with(b"xx ink keeps main only\n0000"));
    }

    #[test]
    fn what_ink_can_do_stands_behind_the_first_ref() {
        let hello = Push::hello(None).unwrap();
        let said = str::from_utf8(hello.as_bytes()).unwrap();
        let able = "report-status delete-refs side-band-64k ofs-delta no-thin quiet object-format=sha1 agent=ink/";
        assert!(said.contains(&format!("{NONE} capabilities^{{}}\0{able}")), "{said}");
    }

    #[tokio::test]
    async fn what_is_no_change_is_refused() {
        let long = "1".repeat(64);
        let (short, wide) = (format!("{ONE} {ONE}"), format!("{long} {long} refs/heads/main"));
        let (bare, lost) = (format!("{ONE} {ONE} "), format!("{ONE} {ONE} refs/heads/../main"));
        for line in ["x", &short, &wide, &bare, &lost, "push-cert\0x", "shallow 1"] {
            assert!(matches!(read(&[line]).await, Err(Error::Strange(_))), "{line}");
        }
        let many = vec![format!("{ONE} {NONE} refs/heads/a"); 20];
        assert_eq!(read(&many.iter().map(String::as_str).collect::<Vec<_>>()).await, Err(Error::Long));
    }
}
