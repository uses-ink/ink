use std::time::Duration;

use exn::ResultExt;
use model::{Address, Handle, Path, Route};
use russh::keys::PublicKey;
use ureq::Agent;

use crate::error::Error;

/// GitHub, which tells anyone the ssh keys of its users: who has the name there gets it here, and nobody else.
#[derive(Debug, Clone)]
pub struct Github {
    agent: Agent,
    at: Address,
}

/// What GitHub says of a name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Listed {
    /// Nobody has it there.
    Nobody,
    /// Someone has, with these keys; an organisation has none.
    Keys(Vec<PublicKey>),
}

impl Github {
    /// The most it is read of the keys of one user.
    const MOST: u64 = 1 << 20;
    /// How long it may take to answer: someone waits.
    const WAIT: Duration = Duration::from_secs(10);

    /// The one at this address.
    #[must_use]
    pub fn new(at: Address) -> Self {
        let config = Agent::config_builder();
        // A name that was given up leads to the new one, which is another name.
        let config = config.http_status_as_error(false).max_redirects(0).max_redirects_will_error(false);
        let agent = config.timeout_global(Some(Self::WAIT)).build().new_agent();
        Self { agent, at }
    }

    /// Asks who has a name. It blocks.
    ///
    /// # Errors
    /// When there is no answer, or none that makes sense, so nothing is known of the name.
    pub fn ask(&self, handle: &Handle) -> exn::Result<Listed, Error> {
        let failed = || Error::Github { handle: handle.clone() };
        let file = format!("{handle}.keys").parse::<Path>().or_raise(failed)?;
        let mut answer = self.agent.get(self.at.at(&Route::kept(&file)).as_str()).call().or_raise(failed)?;
        match answer.status().as_u16() {
            200 => {
                let text = answer.body_mut().with_config().limit(Self::MOST).read_to_string().or_raise(failed)?;
                let keys = text.lines().filter(|line| !line.is_empty());
                // One of a kind this server does not know can be nobody's here.
                Ok(Listed::Keys(keys.filter_map(|line| PublicKey::from_openssh(line).ok()).collect()))
            }
            404 => Ok(Listed::Nobody),
            301 | 302 | 307 | 308 => Ok(Listed::Keys(Vec::new())),
            status => Err(exn::Exn::new(Error::Answered { status }).raise(failed())),
        }
    }
}
