//! Files that take their time.

use russh::client::Msg;
use russh::{Channel, ChannelMsg};

use crate::caller::wren;
use crate::soon::soon;
use crate::town::Town;

/// A pipe for `slow.md` with a part of it sent, once the server holds that.
fn begun(town: &Town) -> Channel<Msg> {
    let pipe = town.runtime.block_on(async {
        let pipe = wren(town).await.channel_open_session().await.unwrap();
        pipe.exec(true, "slow.md").await.unwrap();
        pipe.data_bytes(&b"Slow."[..]).await.unwrap();
        pipe
    });
    let drafts = town.layout.places(&"wren".parse().unwrap()).drafts;
    soon("nothing came in", || std::fs::read_dir(&drafts).is_ok_and(|mut drafts| drafts.next().is_some()));
    pipe
}

#[test]
fn one_takes_a_place_of_those_for_open_files_until_it_is_there() {
    let town = Town::with(|host| host.share.open = 1);
    let pipe = begun(&town);
    let full = town.ssh("wren", &["hi.md"], b"Hi.\n");
    assert!(!full.ok() && full.err.contains("too many of your files are open"), "{}", full.err);
    town.runtime.block_on(ended(pipe));
    assert!(town.ssh("wren", &["hi.md"], b"Hi.\n").ok());
}

#[test]
fn one_is_kept_though_for_a_while_nobody_knew_whether_its_writer_is_closed() {
    let town = Town::new();
    let pipe = begun(&town);
    let record = town.layout.about(&"wren".parse().unwrap());
    let known = std::fs::read(&record).unwrap();
    std::fs::write(&record, "?").unwrap();
    assert!(!town.ssh("wren", &["no.md"], b"No.\n").ok());
    std::fs::write(&record, known).unwrap();
    assert!(town.ssh("wren", &["new.md"], b"New.\n").ok());
    town.runtime.block_on(ended(pipe));
    let names: Vec<_> = town.folder("wren").into_keys().collect();
    assert_eq!(names, ["new.md", "slow.md"]);
}

async fn ended(mut pipe: Channel<Msg>) {
    pipe.eof().await.unwrap();
    while !matches!(pipe.wait().await, None | Some(ChannelMsg::Close)) {}
}
