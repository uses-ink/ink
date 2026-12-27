//! How much of the server strangers may take.

use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::Duration;

use russh::ChannelMsg;
use russh::client::{self, Handle};
use tokio::io::AsyncReadExt as _;
use tokio::net::{TcpSocket, TcpStream};
use tokio::time::timeout;

use crate::caller::{Caller, call, hung_up, key, wren};
use crate::device::told;
use crate::town::Town;

#[test]
fn nobody_guesses_faster_than_the_host_lets_them() {
    let town = Town::with(|host| host.terms.tries = NonZeroU32::new(2).unwrap());
    let invite = town.writers.invite(None, &mut rand::rng()).unwrap();
    let done = town.typed("mira", &format!("a b\rmira\r{invite}\r"));
    assert!(!done.ok() && done.out.contains("a lot of answers from your address"), "{}", done.out);
    assert_eq!(town.writers.find(&"mira".parse().unwrap()).unwrap(), None, "though the invite was good");
}

#[test]
fn a_stranger_has_only_so_long_to_sign_up() {
    let (greeting, joining) = (Duration::from_millis(400), Duration::from_millis(900));
    let town = Town::with(|host| (host.pace.greeting, host.pace.joining) = (greeting, joining));
    town.runtime.block_on(async {
        let mut mira = call(&town).await;
        assert!(!mira.authenticate_publickey("mira", key("mira")).await.unwrap().success());
        assert!(mira.authenticate_publickey("join", key("mira")).await.unwrap().success());
        hung_up(mira).await;
    });
}

#[test]
fn few_may_sign_up_at_once() {
    let town = Town::with(|host| host.pace.guests = 1);
    town.runtime.block_on(async {
        let mut mira = call(&town).await;
        assert!(mira.authenticate_publickey("join", key("mira")).await.unwrap().success());
        let robin = tokio::task::block_in_place(|| town.typed("robin", "robin\r"));
        assert!(!robin.ok() && robin.err.contains("too many are signing up"), "{}{}", robin.out, robin.err);
        drop(mira);
    });
}

#[test]
fn who_has_all_sign_ups_of_their_address_open_is_told_so() {
    let town = Town::with(|host| host.pace.guests_each = 1);
    town.runtime.block_on(async {
        let mut mira = call(&town).await;
        assert!(mira.authenticate_publickey("join", key("mira")).await.unwrap().success());
        let robin = tokio::task::block_in_place(|| town.typed("robin", "robin\r"));
        assert!(!robin.ok() && robin.err.contains("from your address are open"), "{}{}", robin.out, robin.err);
        drop(mira);
    });
}

async fn line(town: &Town, from: [u8; 4]) -> TcpStream {
    let line = TcpSocket::new_v4().unwrap();
    line.bind((from, 0).into()).unwrap();
    line.connect(([127, 0, 0, 1], town.port).into()).await.unwrap()
}

/// A connection from an address of this machine that says nothing, once the server greeted it.
async fn silent(town: &Town, from: [u8; 4]) -> TcpStream {
    let mut line = line(town, from).await;
    line.read_exact(&mut [0; 4]).await.unwrap();
    line
}

#[test]
fn who_has_shown_no_key_makes_room_where_most_are_and_who_has_stays() {
    let town = Town::with(|host| (host.pace.connections, host.pace.each) = (3, 3));
    town.runtime.block_on(async {
        let wren = wren(&town).await;
        let mut held = [silent(&town, [127, 0, 0, 2]).await, silent(&town, [127, 0, 0, 2]).await];
        let _comes = silent(&town, [127, 0, 0, 1]).await;
        let mut rest = Vec::new();
        timeout(Duration::from_secs(5), held[0].read_to_end(&mut rest)).await.unwrap().unwrap();
        assert!(wren.channel_open_session().await.is_ok());
    });
}

#[test]
fn a_device_let_in_by_a_word_keeps_its_seat_where_most_are() {
    let town = Town::with(|host| (host.pace.connections, host.pace.each) = (4, 4));
    town.runtime.block_on(async {
        // It stays connected, so that every seat is known to be taken.
        let wren = wren(&town).await;
        let mut keys = wren.channel_open_session().await.unwrap();
        keys.exec(true, "keys add").await.unwrap();
        let mut out = Vec::new();
        while let Some(said) = keys.wait().await {
            match said {
                ChannelMsg::Data { data: more } => out.extend_from_slice(&more),
                ChannelMsg::Close => break,
                _ => {}
            }
        }
        let out = anstream::adapter::strip_str(&String::from_utf8(out).unwrap()).to_string();
        let crowded = [127, 0, 0, 2];
        let mut phone = client::connect_stream(Arc::default(), line(&town, crowded).await, Caller).await.unwrap();
        assert!(phone.authenticate_publickey(told(&out), key("phone")).await.unwrap().success());
        let mut held = [silent(&town, crowded).await, silent(&town, crowded).await];
        let _comes = silent(&town, [127, 0, 0, 1]).await;
        let mut rest = Vec::new();
        timeout(Duration::from_secs(5), held[0].read_to_end(&mut rest)).await.unwrap().unwrap();
        assert!(phone.channel_open_session().await.is_ok());
    });
}

/// Someone who comes from there, and has shown a key to sign up with.
async fn joins(town: &Town, from: [u8; 4], who: &str) -> Handle<Caller> {
    let mut caller = client::connect_stream(Arc::default(), line(town, from).await, Caller).await.unwrap();
    assert!(caller.authenticate_publickey("join", key(who)).await.unwrap().success());
    caller
}

#[test]
fn who_has_signed_up_leaves_the_place_for_it_to_the_next() {
    let look = Duration::from_millis(400);
    let town = Town::with(|host| (host.pace.guests_each, host.pace.greeting) = (2, look));
    town.runtime.block_on(async {
        let mira = joins(&town, [127, 0, 0, 1], "mira").await;
        let robin = joins(&town, [127, 0, 0, 1], "robin").await;
        tokio::task::block_in_place(|| town.admit("mira", "mira"));
        // The server looks at each connection so often.
        tokio::time::sleep(look * 3).await;
        // Told so if there were no place, and gone after the greeting.
        let crow = joins(&town, [127, 0, 0, 1], "crow").await;
        tokio::time::sleep(look * 3).await;
        for one in [&mira, &robin, &crow] {
            assert!(one.channel_open_session().await.is_ok());
        }
    });
}

#[test]
fn a_writer_who_has_every_seat_gives_the_newest_to_another() {
    let town = Town::with(|host| (host.pace.connections, host.pace.each) = (3, 4));
    town.admit("robin", "robin");
    town.runtime.block_on(async {
        let (one, two) = (wren(&town).await, wren(&town).await);
        let three = wren(&town).await;
        let robin = tokio::task::block_in_place(|| town.ssh("robin", &["hi.md"], b"Hi.\n"));
        assert!(robin.ok(), "{}", robin.err);
        hung_up(three).await;
        assert!(one.channel_open_session().await.is_ok() && two.channel_open_session().await.is_ok());
    });
}
