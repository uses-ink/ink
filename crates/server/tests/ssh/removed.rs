//! A computer whose key is removed while it is connected.

use russh::client::Handle;
use russh::{Channel, ChannelMsg, client::Msg};
use russh_sftp::client::SftpSession;
use tokio::io::AsyncWriteExt as _;
use tokio::time::{Duration, Instant, timeout};

use crate::blog::{blog, commit, made, push, taken};
use crate::caller::{Caller, hung_up, sftp, wren, writer};
use crate::domain::Zone;
use crate::town::Town;

/// Asks this over a connection that is there, and gives all that is said; nothing once the server has hung up.
pub async fn ask(caller: &Handle<Caller>, command: &str, sent: &[u8]) -> String {
    let Ok(mut channel) = caller.channel_open_session().await else { return String::new() };
    if channel.exec(true, command).await.is_err() {
        return String::new();
    }
    let _ = channel.data_bytes(sent.to_vec()).await;
    let _ = channel.eof().await;
    heard(&mut channel).await
}

async fn heard(channel: &mut Channel<Msg>) -> String {
    let mut said = Vec::new();
    while let Some(message) = channel.wait().await {
        match message {
            ChannelMsg::Data { data: bytes } | ChannelMsg::ExtendedData { data: bytes, .. } => {
                said.extend_from_slice(&bytes);
            }
            ChannelMsg::Close => break,
            _ => {}
        }
    }
    String::from_utf8_lossy(&said).into_owned()
}

/// Begins to send, and gives the channel once the server has begun to listen.
async fn begun(caller: &Handle<Caller>, command: &str, sent: &[u8]) -> Channel<Msg> {
    let mut channel = caller.channel_open_session().await.unwrap();
    channel.exec(true, command).await.unwrap();
    while !matches!(channel.wait().await, Some(ChannelMsg::Success)) {}
    channel.data_bytes(sent.to_vec()).await.unwrap();
    channel
}

/// What git says to have `main` deleted, which is at `tip`.
fn forgetting(tip: &str) -> Vec<u8> {
    let change = format!("{tip} {} refs/heads/main\0 report-status delete-refs", "0".repeat(40));
    format!("{:04x}{change}0000", change.len() + 4).into_bytes()
}

#[test]
fn nothing_asked_over_a_connection_that_is_open_still_is_done() {
    let town = Town::with(|host| host.dns = Some(Zone::default()));
    town.admit("wren", "laptop");
    assert!(town.ssh("laptop", &["hi.md"], b"Hi.\n").ok() && town.ssh("laptop", &["hi.md"], b"Hello.\n").ok());
    let before = town.folder("wren");
    town.runtime.block_on(async {
        let caller = wren(&town).await;
        // By another program, so that the server is not told.
        town.shut_out("wren");
        for (command, sent) in [
            ("leave wren", &b""[..]),
            ("late.md", b"# Late\n"),
            ("rm hi.md", b""),
            ("mv hi.md ho.md", b""),
            ("undo", b""),
            ("keys remove computer-2", b""),
            ("domain add mine.example.org", b""),
            ("scp -t /", b"C0644 5 a.md\nOne.\n\0"),
        ] {
            let said = ask(&caller, command, sent).await;
            assert!(said.is_empty() || said.contains("this computer was just removed"), "{command}: {said}");
        }
        hung_up(caller).await;
    });
    assert_eq!(town.folder("wren"), before);
    assert!(town.has("wren", "/hi/") && town.ssh("laptop", &["hi.md"], b"Again.\n").ok());
    assert!(!town.ssh("laptop", &["domain"], b"").out.contains("mine.example.org"));
}

#[test]
fn what_was_half_sent_when_the_key_was_removed_does_not_come_in() {
    let town = blog(&[]);
    taken(&push(&town, &["main"]));
    let (before, tip) = (town.folder("wren"), town.git("blog", &["rev-parse", "main"]).out);
    town.runtime.block_on(async {
        let caller = wren(&town).await;
        let mut open = Vec::new();
        for (command, half, rest) in [
            ("half.md", &b"half "[..], b"a file\n".to_vec()),
            ("scp -t /", b"C0644 9 cut.md\nhalf", b"rest.\0".to_vec()),
            ("git-receive-pack /", b"", forgetting(tip.trim())),
        ] {
            open.push((begun(&caller, command, half).await, rest));
        }
        let session = SftpSession::new(sftp(&caller).await.unwrap().into_stream()).await.unwrap();
        let mut file = session.create("open.md").await.unwrap();
        file.write_all(b"half").await.unwrap();
        file.flush().await.unwrap();
        town.shut_out("wren");
        let _ = file.shutdown().await;
        for (channel, rest) in &open {
            let _ = channel.data_bytes(rest.clone()).await;
            let _ = channel.eof().await;
        }
        for (mut channel, _) in open {
            let _ = timeout(Duration::from_secs(4), heard(&mut channel)).await;
        }
        hung_up(caller).await;
    });
    assert_eq!(town.folder("wren"), before);
    town.admit("wren", "wren");
    let same = push(&town, &["main"]);
    assert!(same.ok() && same.err.contains("up-to-date"), "{}", same.err);
}

/// A commit that changes no file asks nothing of the folder: only the history would be another.
#[test]
fn a_push_that_changes_no_file_moves_nothing_once_its_key_is_removed() {
    let town = blog(&[]);
    taken(&push(&town, &["main"]));
    let refs = || town.git("blog", &["--git-dir", &town.repo("wren"), "show-ref"]).out;
    let (before, tip) = (refs(), town.git("blog", &["rev-parse", "main"]).out);
    commit(&town, &[]);
    let next = town.git("blog", &["rev-parse", "main"]).out;
    made(&town, &["repack", "-adq"]);
    let packed = std::fs::read_dir(town.temp.path().join("blog/.git/objects/pack")).unwrap();
    let packed = packed.map(|file| file.unwrap().path()).find(|path| path.extension().is_some_and(|is| is == "pack"));
    let pack = std::fs::read(packed.unwrap()).unwrap();
    let (half, rest) = pack.split_at(pack.len() / 2);
    let change = format!("{} {} refs/heads/main\0 report-status", tip.trim(), next.trim());
    let first = [format!("{:04x}{change}0000", change.len() + 4).as_bytes(), half].concat();
    town.runtime.block_on(async {
        let caller = wren(&town).await;
        let mut pushing = begun(&caller, "git-receive-pack /", &first).await;
        // The server reads one thing after another, so once this is answered it has the half.
        assert!(ask(&caller, "ls", b"").await.contains("hi.md"));
        town.shut_out("wren");
        let _ = pushing.data_bytes(rest.to_vec()).await;
        let _ = pushing.eof().await;
        let _ = timeout(Duration::from_secs(4), heard(&mut pushing)).await;
        hung_up(caller).await;
    });
    assert_eq!(refs(), before);
    town.admit("wren", "wren");
    taken(&push(&town, &["main"]));
}

#[test]
fn a_removed_computer_is_hung_up_on_at_once_and_the_others_are_not() {
    // Long, as it is for a host: nothing else may be what ends them.
    let town = Town::with(|host| host.pace.greeting = Duration::from_secs(30));
    for who in ["laptop", "phone"] {
        town.admit("wren", who);
    }
    town.runtime.block_on(async {
        let (one, other) = (wren(&town).await, writer(&town, "phone").await);
        let laptop = writer(&town, "laptop").await;
        let print = |who: &str| {
            let key = Town::key(who).public_key().clone();
            key.fingerprint(russh::keys::HashAlg::Sha256).to_string()
        };
        let start = Instant::now();
        let said = ask(&laptop, &format!("keys remove {}", print("wren")), b"").await;
        assert!(said.contains("is out"), "{said}");
        hung_up(one).await;
        // By the host, in a program of its own.
        town.write("phone.pub", &Town::line("phone"));
        let mut host = std::process::Command::new(env!("CARGO_BIN_EXE_ink-server"));
        host.args(["keys", "remove"]).arg(town.temp.path().join("phone.pub")).arg("--root").arg(town.layout.root());
        assert!(host.output().unwrap().status.success());
        hung_up(other).await;
        assert!(start.elapsed() < Duration::from_secs(4), "{:?}", start.elapsed());
        assert!(ask(&laptop, "hi.md", b"Hi.\n").await.contains("/hi/") && !laptop.is_closed());
    });
    assert_eq!(town.sent("wren"), ["hi.md"]);
}
