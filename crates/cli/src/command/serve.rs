mod answer;
mod browser;
mod later;
mod live;
mod panel;
mod port;
#[cfg(test)]
mod tests;
mod wrong;

use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::extract::State;
use axum::http::{HeaderMap, Uri};
use axum::middleware::map_response;
use axum::serve::ListenerExt as _;
use clap::Args;
use disk::Folder;
use exn::ResultExt;
use jiff::ZonedDateTime;
use model::{Address, Artifacts, Blame, Coded as _, Route, Secret};
use show::{Line, Screen, Tone};
use site::Built;
use tokio::sync::watch;

use super::Source;
use super::source::Asked;
use crate::Failure;
use crate::error::Error;
use crate::publish::Publish;
use crate::reply;
use crate::told::Told;
use crate::watch::Watch;
use browser::Browser;
use later::Later;
use live::Live;
use port::Listen;
use wrong::Wrong;

#[derive(Debug, Args)]
pub struct Serve {
    #[arg(long, help = Listen::help())]
    port: Option<u16>,
    /// Open the preview in your browser.
    #[arg(long)]
    open: bool,
    #[command(flatten)]
    source: Source,
}

/// How long a folder must be quiet before a change is built that may not be whole: editors save in several steps.
const SETTLE: Duration = Duration::from_millis(150);

impl Serve {
    /// Every user of this computer can ask for every page, drafts too, and that is accepted: the addresses of drafts
    /// are the same at each start, so that a bookmark and an open tab live through one.
    const DRAFTS: Option<Secret> = Some(Secret::new([0; 32]));

    pub fn run(self) -> exn::Result<(), Error> {
        self.source.there()?;
        let folder = self.source.folder.clone();
        let unwatched = || Error::Watch { path: folder.clone() };
        let mut files = Folder::new(&folder).lasting();
        files.check().or_raise(unwatched)?;
        let Listen { listener, port, taken } = Listen::on(self.port)?;
        let failed = || Error::Serve { port };
        let mut watch = Watch::new(folder.as_std_path(), SETTLE).or_raise(unwatched)?;
        let address = Source::local(port)?;
        // As it will be online, where the ink that hosts it says so under every page.
        let hosted = format!("https://{}", Source::HOSTED).parse::<Address>().or_raise(failed)?;
        let kept = self.source.keep.open()?;
        let mut cache = site::Cache::on(kept.clone()).lasting();
        let source = self.source.clone();
        let mut later = Later::new(source.clone(), kept.clone(), watch.made())?;
        let mut rebuild = move |files: &mut Folder, saved: bool| -> exn::Result<_, Error> {
            let online = Asked { ink: Some(&hosted), secret: Self::DRAFTS, ..source.asked(&address) };
            let asked = Asked { served: true, later: true, ..online };
            let made = source.make(files, &mut cache, asked);
            source.keep.tidy(&kept);
            // Smaller copies are no news, a picture that cannot be read is.
            let told = saved || made.as_ref().map_or(true, |made| made.built.report.news().0.next().is_some());
            if told {
                Self::rule();
            }
            if let Err(error) = &made {
                source.stopped(error)?;
            }
            let made = made?;
            if told {
                source.tell(&made, Some(&address))?;
            }
            later.make(&made);
            Ok(made)
        };
        let first = rebuild(&mut files, true);
        let (live, built) = match first {
            Ok(made) => {
                let built = Arc::new(made.built);
                (Live::of(&built), Some(built))
            }
            // Something in the folder is wrong: the preview shows what, and follows the fix.
            Err(failure) if failure.blame() == Blame::Folder => {
                let mut live = Live::first(Artifacts::within(0));
                live.fail(Wrong::of(&failure));
                Failure::of(&failure).print();
                (live, None)
            }
            Err(failure) => return Err(failure),
        };
        let (send, site) = watch::channel(live);
        let (mut builds, live) = (site.clone(), site.clone());
        let path = folder.clone();
        std::thread::spawn(move || {
            // Whether it was said that the folder is gone: moving it is heard of more than once.
            let mut gone = false;
            while let Some(round) = watch.next() {
                let here = path.exists();
                if gone && !here {
                    continue;
                }
                gone = !here;
                // Of a folder that is gone, the build says so; that it cannot be watched either adds nothing.
                for error in round.missed.into_iter().filter(|_| here) {
                    let error = exn::Exn::new(error).raise(Error::Watch { path: path.clone() });
                    Failure::of(&error).print();
                }
                match rebuild(&mut files, round.saved) {
                    Ok(made) => send.send_modify(|live| live.follow(Live::of(&made.built))),
                    Err(failure) => {
                        send.send_modify(|live| live.fail(Wrong::of(&failure)));
                        Failure::of(&failure).print();
                    }
                }
            }
        });
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().or_raise(failed)?;
        runtime.block_on(async {
            // Else a page on a connection that was used before is 40 ms late. One the system refuses it is only slow.
            let listener = tokio::net::TcpListener::from_std(listener).or_raise(failed)?.tap_io(|stream| {
                let _ = stream.set_nodelay(true);
            });
            self.greet(port, taken, built.as_deref())?;
            let app = Router::new()
                .fallback(move |State(site): State<watch::Receiver<Live>>, headers: HeaderMap, uri: Uri| async move {
                    Self::answer(site, port, &headers, &uri).await
                })
                .with_state(site)
                // Of every answer: no page of another site may embed it, or learn that it is there.
                .layer(map_response(Self::ours));
            axum::serve(listener, app)
                .with_graceful_shutdown(async move {
                    // The sender goes with the builder, so this also ends when a build panics.
                    let stopped = async { while builds.changed().await.is_ok() {} };
                    tokio::select! { _ = tokio::signal::ctrl_c() => {} () = stopped => {} }
                })
                .await
                .or_raise(failed)
        })?;
        if live.has_changed().is_err() {
            exn::bail!(Error::Stopped);
        }
        Ok(())
    }

    /// A line across the screen with the time, over each report.
    fn rule() {
        let screen = Screen::stderr();
        let time = ZonedDateTime::now().strftime("%H:%M:%S").to_string();
        Screen::print(&format!("\n{}\n", screen.rule(&time)));
    }

    /// Where the preview is, and what to do now.
    fn greet(&self, port: u16, taken: Option<u16>, built: Option<&Built>) -> exn::Result<(), Error> {
        let origin = Source::local(port)?;
        let home = origin.at(&Route::home());
        let shown = Line::from(Tone::Strong.say(home.to_string()).to(home.clone())).draw(&Screen::stdout());
        let other = taken.map(|taken| format!(", {taken} is in use")).unwrap_or_default();
        reply::say(format_args!("\n  serving {} on {shown}  (ctrl-c stops{other})", self.source.folder))?;
        if let Some(built) = built {
            if built.report.files().is_empty() {
                Told::default().next(self.source.first()).print();
            } else if let Some((says, step)) = Publish::of(&self.source.folder, built).step() {
                Told::default().under(Line::from(Tone::Ink.say(says)), [step]).print();
            }
        }
        if self.open {
            Browser::open(&home);
        }
        Ok(())
    }
}
