use russh::{ChannelId, Error};
use tracing::Instrument as _;

use super::Session;
use crate::ssh::ask::Ask;

impl Session {
    /// Does what is asked on a channel, beside the connection, which goes on hearing.
    pub(super) async fn start(
        &mut self,
        id: ChannelId,
        ask: Ask,
        session: &mut russh::server::Session,
    ) -> Result<(), Error> {
        // Something runs there already when it waits no more.
        let Some(mut line) = self.waiting.remove(&id) else { return session.channel_failure(id) };
        // What someone types a command into shows them all of the answer. A program that sends files may take half of a
        // colour out, and asks for the same whether it does or not: ssh, which rsync, scp and git run, shows all of it.
        line.colour &= ask.typed() || session.remote_sshid().starts_with(b"SSH-2.0-OpenSSH");
        let Some(talk) = line.talk(&self.ssh).await else { return session.channel_failure(id) };
        session.channel_success(id)?;
        let (work, line) = (talk.run(self.who.clone(), ask), session.handle());
        self.ssh.press.spawn(async move {
            // The line would stay open, and the client would wait for good.
            if let Err(error) = tokio::spawn(work.in_current_span()).await {
                tracing::error!(%error, "a bug stopped a session");
                let _ = line.exit_status_request(id, 1).await;
                let _ = line.close(id).await;
            }
        });
        Ok(())
    }
}
