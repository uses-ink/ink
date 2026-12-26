mod heard;

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use tokio::sync::MutexGuard;
use tokio::time::{Instant, sleep_until};

pub use heard::Heard;
use heard::Pulse;

/// Where uploads of one writer that cannot go on side by side take their turn. A newer one takes over from one whose
/// client has been silent for long: most often it is the same writer, whose connection dropped, who tries again.
#[derive(Debug, Default)]
pub struct Lane {
    turn: tokio::sync::Mutex<()>,
    holder: Mutex<Option<Arc<Pulse>>>,
}

/// The turn of one upload, until dropped.
#[derive(Debug)]
pub struct Pass<'a> {
    pulse: Arc<Pulse>,
    _turn: MutexGuard<'a, ()>,
}

impl Lane {
    /// The turn, when nobody has it.
    pub fn try_enter(&self) -> Option<Pass<'_>> {
        self.turn.try_lock().ok().map(|turn| self.pass(turn))
    }

    /// The turn, once whoever has it is done, or has waited on a silent client for `silence`: that one is cut off then,
    /// and what it had taken whole stays.
    pub async fn enter(&self, silence: Duration) -> Pass<'_> {
        loop {
            let holder = self.holder.lock().unwrap_or_else(PoisonError::into_inner).clone();
            let holder = holder.filter(|holder| !holder.is_cut());
            let since = holder.as_ref().and_then(|holder| holder.silent_since());
            if let Some(holder) = holder.filter(|_| since.is_some_and(|since| since.elapsed() >= silence)) {
                holder.cut();
                continue;
            }
            // Looked at again when it would have been silent for long enough.
            let due = since.unwrap_or_else(Instant::now) + silence;
            tokio::select! {
                biased;
                turn = self.turn.lock() => return self.pass(turn),
                () = sleep_until(due) => {}
            }
        }
    }

    fn pass<'a>(&self, turn: MutexGuard<'a, ()>) -> Pass<'a> {
        let pulse = Arc::new(Pulse::new());
        *self.holder.lock().unwrap_or_else(PoisonError::into_inner) = Some(Arc::clone(&pulse));
        Pass { pulse, _turn: turn }
    }
}

impl Pass<'_> {
    /// What comes from the client, or goes to it, by which it is known to be there. It ends in an error once a newer
    /// upload took over.
    pub fn heard<T>(&self, io: T) -> Heard<T> {
        Heard::new(io, Arc::clone(&self.pulse))
    }

    /// What tells that the client is not waited for from now on, whatever was begun to be read from it.
    pub fn busy(&self) -> impl Fn() + Send + use<> {
        let pulse = Arc::clone(&self.pulse);
        move || pulse.rest()
    }

    /// Whether a newer upload took over.
    pub fn taken(&self) -> bool {
        self.pulse.is_cut()
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
    use tokio::time::{sleep, timeout};

    use super::Lane;

    const SILENCE: Duration = Duration::from_secs(5);

    #[tokio::test(start_paused = true)]
    async fn a_newer_one_takes_over_from_a_silent_one_and_waits_for_one_that_is_heard() {
        let lane = Lane::default();
        let older = lane.enter(SILENCE).await;
        let (mut client, server) = tokio::io::duplex(8);
        let mut from = older.heard(server);
        let older = async {
            let mut byte = [0];
            // A byte each four seconds is no silence.
            for _ in 0..3 {
                from.read_exact(&mut byte).await.unwrap();
            }
            let cut = from.read_exact(&mut byte).await.unwrap_err();
            assert!(older.taken());
            drop(older);
            cut.kind()
        };
        let client = async {
            for _ in 0..3 {
                sleep(Duration::from_secs(4)).await;
                client.write_all(b"x").await.unwrap();
            }
        };
        let newer = async {
            sleep(Duration::from_secs(1)).await;
            timeout(Duration::from_secs(30), lane.enter(SILENCE)).await.expect("it is waited for still").taken()
        };
        let (cut, (), taken) = tokio::join!(older, client, newer);
        assert_eq!((cut, taken), (std::io::ErrorKind::ConnectionAborted, false));
    }

    #[tokio::test(start_paused = true)]
    async fn one_that_is_busy_with_what_came_is_not_cut() {
        let lane = Lane::default();
        let older = lane.enter(SILENCE).await;
        let (_client, server) = tokio::io::duplex(8);
        let mut from = older.heard(server);
        // Begun and left, as one does who listens for what may come.
        assert!(timeout(Duration::from_secs(1), from.read_u8()).await.is_err());
        older.busy()();
        assert!(timeout(SILENCE * 4, lane.enter(SILENCE)).await.is_err());
        assert!(!older.taken());
    }
}
