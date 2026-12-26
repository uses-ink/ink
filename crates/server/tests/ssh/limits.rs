//! How much of the server strangers may take.

use std::num::NonZeroU32;
use std::time::Duration;

use crate::caller::{call, hung_up, key};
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
