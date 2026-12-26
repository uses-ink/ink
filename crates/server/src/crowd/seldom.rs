use std::time::Duration;

use tokio::time::Instant;

/// Something that is said when it begins, and while it goes on only now and then: strangers bring it about, and could fill
/// the log.
#[derive(Debug, Default)]
pub struct Seldom(Option<Instant>);

impl Seldom {
    /// How long it is not said again.
    const PAUSE: Duration = Duration::from_mins(1);

    /// Whether it is to be said now.
    pub fn due(&mut self) -> bool {
        let due = self.0.is_none_or(|last| last.elapsed() >= Self::PAUSE);
        if due {
            self.0 = Some(Instant::now());
        }
        due
    }
}

#[cfg(test)]
mod tests {
    use super::Seldom;

    #[tokio::test(start_paused = true)]
    async fn what_goes_on_is_said_once_a_minute() {
        let mut said = Seldom::default();
        assert_eq!([said.due(), said.due()], [true, false]);
        tokio::time::advance(Seldom::PAUSE).await;
        assert_eq!([said.due(), said.due()], [true, false]);
    }
}
