use std::time::Duration;

use exn::ResultExt;
use tokio::io::AsyncBufRead;
use tokio::time::{Instant, timeout};

use crate::error::{Error, Result};
use crate::step::Step;

/// What the process that reads a push says, for as long as it is listened to: a small pack can hold work for days, and
/// each step of it comes soon enough.
pub struct Steps<R> {
    from: R,
    /// The most bytes of a file.
    most: u64,
    /// How much longer it is waited for, all steps together. What this side does with them takes nothing of it.
    left: Duration,
}

impl<R: AsyncBufRead + Unpin> Steps<R> {
    pub fn new(from: R, most: u64, left: Duration) -> Self {
        Self { from, most, left }
    }

    /// The first step, which comes once the client sent all: that has a clock of its own.
    pub async fn first(&mut self) -> Result<Step> {
        Step::read(&mut self.from, Step::LINE).await
    }

    /// The next step.
    pub async fn next(&mut self) -> Result<Step> {
        Self::within(&mut self.left, Step::read(&mut self.from, Step::LINE)).await
    }

    /// The bytes of the file that was just said.
    pub async fn bytes(&mut self, bytes: u64) -> Result<Vec<u8>> {
        Self::within(&mut self.left, Step::bytes(&mut self.from, bytes, self.most)).await
    }

    async fn within<T>(left: &mut Duration, said: impl Future<Output = Result<T>>) -> Result<T> {
        let start = Instant::now();
        let said = timeout(*left, said).await.or_raise(|| Error::Crash)?;
        *left = left.saturating_sub(start.elapsed());
        said
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use tokio::io::{AsyncWriteExt as _, BufReader};
    use tokio::time::sleep;

    use super::Steps;
    use crate::error::Error;
    use crate::step::Step;

    #[tokio::test(start_paused = true)]
    async fn many_steps_that_each_come_in_time_are_not_listened_to_for_ever() {
        let (mut process, from) = tokio::io::duplex(99);
        let steady = async move {
            while process.write_all(b"\"whole\"\n").await.is_ok() {
                sleep(Duration::from_secs(8)).await;
            }
        };
        let mut steps = Steps::new(BufReader::new(from), 9, Duration::from_secs(20));
        let heard = async {
            let mut heard = 0;
            loop {
                match steps.next().await {
                    Ok(_) => heard += 1,
                    Err(error) => return (heard, (*error).clone()),
                }
            }
        };
        let heard = tokio::select! { heard = heard => heard, () = steady => unreachable!() };
        assert_eq!(heard, (3, Error::Crash));
    }

    #[tokio::test(start_paused = true)]
    async fn what_this_side_takes_its_time_with_is_not_the_process_being_slow() {
        let mut steps = Steps::new(&b"\"whole\"\n\"whole\"\n\"end\"\n"[..], 9, Duration::from_secs(20));
        while steps.next().await.unwrap() != Step::End {
            sleep(Duration::from_secs(15)).await;
        }
    }
}
