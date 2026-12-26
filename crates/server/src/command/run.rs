mod fronts;
mod limits;
mod listen;
mod rights;
pub mod section;
mod welcome;

use std::num::NonZeroU16;
use std::sync::Arc;

use clap::Args;
use exn::ResultExt;
use home::Here;
use ink_server::{Claim, Error, Github, Keys, Layout, Press, Program, Ssh, Web, Writers};
use model::{Address, Confine, Contact, Gate};
use tokio::signal::unix::{SignalKind, signal};
use tokio::sync::{oneshot, watch};
use tokio::task::JoinHandle;

use super::Root;
use super::time::Time;

#[derive(Debug, Args)]
#[command(
    after_help = "ssh.idle is also INK_SSH_IDLE=5m, and idle = \"5m\" under [ssh] in the file that --config names."
)]
pub struct Run {
    /// The domain sites live under: `https://uses.ink` puts them at `https://<handle>.uses.ink`.
    #[arg(id = "domain", value_name = "URL", value_parser = Run::domain)]
    pub(super) domain: Address,
    /// Where someone without an invite may write, `mailto:you@example.org` or a page; the pages show it.
    #[arg(id = "contact", value_name = "URL")]
    contact: Option<Contact>,
    /// How long those connected when the server stops have to finish, and then the builds.
    #[arg(id = "stop", value_name = "TIME", default_value = "10s")]
    stop: Time,
    #[command(flatten)]
    pub(super) ssh: section::Ssh,
    #[command(flatten)]
    pub(super) http: section::Http,
    #[command(flatten)]
    search: section::Search,
    #[command(flatten)]
    domains: section::Domains,
    #[command(flatten)]
    github: section::Github,
    #[command(flatten)]
    join: section::Join,
    #[command(flatten)]
    pub(super) writer: section::Writer,
    #[command(flatten)]
    upload: section::Upload,
    #[command(flatten)]
    pub(super) build: section::Build,
    #[command(flatten)]
    pub(super) machine: section::Machine,
    #[command(flatten)]
    pub(super) disk: section::Disk,
    #[command(flatten)]
    pub(super) backup: section::Backup,
}

impl Run {
    /// This program as it runs now, though another was put in its place since.
    pub(in crate::command) const ITSELF: &str = "/proc/self/exe";

    /// Reads the domain: one that is a number, or too long already, has no room for a writer before it.
    fn domain(text: &str) -> Result<Address, String> {
        let domain: Address = text.parse().map_err(|error| format!("{error}"))?;
        let any = "wren".parse().map_err(|error| format!("{error}"))?;
        if domain.under(&any).is_some() { Ok(domain) } else { Err("no name can go before it".to_owned()) }
    }

    pub fn run(self, root: &Root) -> exn::Result<(), Error> {
        Self::files();
        Self::own();
        let layout = root.layout();
        // Given up last, after the runtime and with it any worker left: the next server must find no one at work.
        let claim = layout.claim()?;
        let runtime = tokio::runtime::Runtime::new().or_raise(|| Error::Start)?;
        runtime.block_on(self.serve(layout, &claim))
    }

    async fn serve(self, layout: Layout, claim: &Claim) -> exn::Result<(), Error> {
        // Before anything else: a server that cannot hear that it is to stop had better not start.
        let term = signal(SignalKind::terminate()).or_raise(|| Error::Start)?;
        let pace = self.pace();
        let split = self.machine.split(self.build.memory)?;
        // Told apart from other versions of it while all else goes on: it is long to read.
        let program = self.program()?;
        let worker = self.worker(split, program.clone());
        let read = tokio::task::spawn_blocking(move || {
            let itself = Program::read(Self::ITSELF.into())?;
            let maker = if program == itself.path { itself.clone() } else { Program::read(program)? };
            Ok::<_, exn::Exn<Error>>((maker, itself))
        });
        let lacks = worker.prove(self.domain.clone()).await?;
        match self.build.confine {
            Confine::Full => {}
            Confine::Most if lacks.is_empty() => {}
            Confine::Most => tracing::warn!(?lacks, "builds are not wholly kept to their folders"),
            Confine::None => tracing::warn!("builds can reach every file the server can"),
        }
        // Whoever comes from here on waits until the folder is ready.
        let (way, window, asking) = self.listeners().await?;
        let (ssh_at, http_at) = (Self::at(&way, self.ssh.listen)?, Self::at(&window, self.http.listen)?);
        let proof = self.proof(&layout, worker.clock)?;
        // After all that settings, ports or walls can fail: an older ink-server does not start on what this leaves.
        tokio::task::block_in_place(|| claim.bring())?;
        let keys = Keys::new(layout.clone());
        let host = keys.host(&mut rand::rng())?;
        let web = Web::new(layout.clone(), self.domain.clone(), worker.clock, self.writer.builds.0);
        let web = web.searching(self.allowance());
        let books = (layout.clone(), worker.clock);
        let web = Arc::new(proof.iter().fold(web, |web, proof| web.fronted(Arc::clone(proof))));
        let press = Arc::new(Press::new(
            layout.clone(),
            self.domain.clone(),
            Arc::clone(&web),
            worker,
            self.room(),
            self.share(split),
        ));
        tokio::task::block_in_place(|| press.doubt());
        let github = self.github.ask.then(|| Github::new(self.github.url.clone()));
        let welcome = self.welcome(&layout)?;
        let layout_of = layout.clone();
        let door = self.door(Writers::new(layout), github);
        let gate = Gate::new(&self.domain, self.ssh.port.map_or(ssh_at.port(), NonZeroU16::get));
        let print = Keys::print(host.public_key());
        let here = self.here(gate.clone(), print.clone(), Self::offered(proof.as_deref()));
        let ssh = Arc::new(Ssh::new(Arc::clone(&press), Arc::new(door), keys, gate.clone(), pace, host));
        layout_of.publish_gate(&gate)?;
        tracing::info!(all = %split.all, each = %split.each, at_once = split.builds, "memory for builds and pushes");
        tracing::info!(ssh = %ssh_at, http = %http_at, domain = %self.domain, key = print, version = env!("CARGO_PKG_VERSION"), "ink is up");
        welcome.say(&gate);
        web.expect(self.http.connections.get());
        let (stop, stopped) = watch::channel(());
        let wait = |mut stopped: watch::Receiver<()>| async move {
            let _ = stopped.changed().await;
        };
        let ssh_stop = wait(stopped.clone());
        // The web goes on until ssh is done with those who are connected: a restart takes no site down for longer than
        // it must.
        let (served_ssh, web_stop) = watch::channel(());
        let web_stop = wait(web_stop);
        let (press_stop, count_stop) = (wait(stopped.clone()), wait(stopped.clone()));
        let (watch_stop, ask_stop, tidy_stop) = (wait(stopped.clone()), wait(stopped.clone()), wait(stopped));
        let ask = Self::answer(proof, asking, ask_stop);
        // Made here: from now on, before any of what follows is polled, a domain waits for its own first look.
        let watching = Arc::clone(&press).watch(watch_stop)?;
        let tidy = self.tidy(books.0, books.1, tidy_stop);
        let again = Arc::clone(&press);
        let (mark, marked) = oneshot::channel();
        let asked = async move {
            let known = Self::resume(read, &again, here, mark).await;
            // Who does not know what sites are made by had better not go on.
            if known.is_ok() {
                Self::asked(term).await;
            }
            tracing::info!("stopping");
            drop(stop);
            known
        };
        let (known, (), (), (), served, (), asked_ok, ()) = tokio::join!(
            asked,
            Arc::clone(&press).wait(press_stop),
            async {
                // What an earlier server left of someone who never came in is in the way until then.
                if marked.await.is_ok() {
                    ssh.serve(way, ssh_stop).await;
                }
                drop(served_ssh);
            },
            web.tally(count_stop),
            Arc::clone(&web).serve(window, self.http.hall(pace.stop), web_stop),
            watching,
            ask,
            tidy
        );
        // What was read while those connected finished.
        tokio::task::block_in_place(|| web.settle());
        tracing::info!("stopped");
        known?;
        served.or_raise(|| Error::Listen { address: self.http.listen })?;
        asked_ok.or_raise(|| Error::Listen { address: self.domains.listen.unwrap_or(self.http.listen) })
    }

    /// Goes on with what an earlier server left, has the `mark` say that writers may come, and reads what sites are made
    /// by: all builds wait for that, and nobody else.
    async fn resume(
        read: JoinHandle<exn::Result<(Program, Program), Error>>,
        press: &Arc<Press>,
        here: Here,
        mark: oneshot::Sender<()>,
    ) -> exn::Result<(), Error> {
        // On a thread of its own: whoever reads a site is answered by the one this is on.
        let again = Arc::clone(press);
        tokio::task::spawn_blocking(move || again.resume()).await.or_raise(|| Error::Start)?;
        // Whoever would hear it stops too when this fails.
        let _ = mark.send(());
        let (maker, itself) = read.await.or_raise(|| Error::Start)??;
        press.identify(&maker);
        press.furnish(itself, here);
        Ok(())
    }
}
