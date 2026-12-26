use std::net::IpAddr;
use std::sync::Mutex;
use std::time::Duration;

use tokio::time::{Instant, sleep};

use site::Step;

use super::{Allowance, Queue, Seeker};

const SECOND: Duration = Duration::from_secs(1);
const PACE: Allowance = Allowance { most: 0, share: 20, wait: Duration::from_secs(60), room: 99 };

fn reader(n: u8) -> Seeker {
    Seeker::Reader(IpAddr::from([198, 51, 100, n]).into())
}

/// Who got to search, and when, of those who all come at once and take a second each.
async fn order(pace: Allowance, asked: &[(&'static str, Option<Seeker>)]) -> Vec<(usize, u64)> {
    let (queue, start, done) = (Queue::new(pace), Instant::now(), Mutex::new(Vec::new()));
    let one = |(n, (site, reader)): (usize, &(&'static str, Option<Seeker>))| {
        let (queue, done, site, reader) = (&queue, &done, site.parse().unwrap(), reader.clone());
        async move {
            let Some(go) = queue.enter(&site, reader).await else { return };
            done.lock().unwrap().push((n, start.elapsed().as_secs()));
            sleep(SECOND).await;
            drop(go);
        }
    };
    futures_util::future::join_all(asked.iter().enumerate().map(one)).await;
    assert!((queue.waiting() == 0), "nobody keeps a place");
    done.into_inner().unwrap()
}

#[tokio::test(start_paused = true)]
async fn one_searches_at_a_time_and_then_there_is_a_rest() {
    assert_eq!(order(PACE, &[("wren", Some(reader(1))), ("wren", Some(reader(2)))]).await, [(0, 0), (1, 5)]);
    let all = Allowance { share: 100, ..PACE };
    assert_eq!(order(all, &[("wren", Some(reader(1))), ("wren", Some(reader(2)))]).await, [(0, 0), (1, 1)]);
}

#[tokio::test(start_paused = true)]
async fn a_site_that_had_less_goes_before_one_that_is_flooded() {
    let flood = (1..=9).map(|n| ("wren", Some(reader(n))));
    let asked: Vec<_> = flood.chain([("ada", Some(reader(10))), ("ada", Some(reader(11)))]).collect();
    let order: Vec<usize> = order(PACE, &asked).await.into_iter().map(|(n, _)| n).collect();
    assert_eq!(order[..4], [0, 9, 1, 10], "they take turns, each in the order they came");
}

#[tokio::test(start_paused = true)]
async fn who_goes_from_one_new_site_to_the_next_does_not_stay_ahead() {
    let (queue, done) = (Queue::new(PACE), Mutex::new(Vec::new()));
    let search = async |site: String, n: u8| {
        let go = queue.enter(&site.parse().unwrap(), Some(reader(n))).await.unwrap();
        done.lock().unwrap().push(site);
        sleep(SECOND).await;
        drop(go);
    };
    let wander = async |n: u8| {
        sleep(SECOND).await;
        for next in 0..4 {
            search(format!("new{n}{next}"), n).await;
        }
    };
    let wren = |n| search("wren".to_owned(), n);
    tokio::join!(wren(1), wren(2), wren(3), wander(4), wander(5));
    let went = done.into_inner().unwrap();
    let wren: Vec<usize> = (0..went.len()).filter(|n| went[*n] == "wren").collect();
    assert_eq!(wren, [0, 2, 4], "each second turn is for a site that was there: {went:?}");
}

#[tokio::test(start_paused = true)]
async fn when_too_many_wait_the_site_most_wait_for_loses_its_last() {
    let asked: Vec<_> = (1..=6).map(|n| ("wren", Some(reader(n)))).chain([("ada", Some(reader(7)))]).collect();
    let few = Allowance { room: 3, ..PACE };
    let went: Vec<usize> = order(few, &asked).await.into_iter().map(|(n, _)| n).collect();
    assert_eq!(went, [0, 6, 1, 2], "the first at once, then the sites in turn, and the others were told no");
    assert_eq!(order(Allowance { room: 0, ..PACE }, &asked).await, [(0, 0)], "nobody waits, and one is served");
}

#[tokio::test(start_paused = true)]
async fn a_search_ends_so_early_that_the_next_reader_does_not_wait_in_vain() {
    let queue = Queue::new(Allowance { wait: 3 * SECOND, ..PACE });
    let (wren, ada) = ("wren".parse().unwrap(), "ada".parse().unwrap());
    let go = queue.enter(&wren, Some(reader(1))).await.unwrap();
    let mut steps = Vec::new();
    for step in [Step::Look, Step::Show] {
        while go.more(step) {
            sleep(SECOND / 100).await;
        }
        steps.push(go.since.elapsed());
    }
    assert_eq!(steps, [SECOND * 3 / 25, SECOND * 6 / 25], "with the rest a fifth of the wait each");
    drop(go);
    assert!(queue.enter(&ada, Some(reader(2))).await.is_some(), "with the rest after it");
}

#[tokio::test(start_paused = true)]
async fn a_reader_has_one_place_and_the_last_they_took_counts() {
    let twice = [
        ("wren", Some(reader(1))),
        ("wren", Some(reader(2))),
        ("ada", Some(reader(2))),
        ("wren", None),
        ("wren", None),
    ];
    let went: Vec<usize> = order(PACE, &twice).await.into_iter().map(|(n, _)| n).collect();
    assert_eq!(went, [0, 2, 3, 4], "and who is not known is not one with another");
}

#[tokio::test(start_paused = true)]
async fn who_waits_too_long_or_goes_away_gives_the_place_back() {
    let short = Allowance { wait: 3 * SECOND, ..PACE };
    assert_eq!(order(short, &[("wren", Some(reader(1))), ("wren", Some(reader(2)))]).await, [(0, 0)]);
    let queue = Queue::new(PACE);
    let site = "wren".parse().unwrap();
    let first = queue.enter(&site, Some(reader(1))).await.unwrap();
    let gone = tokio::time::timeout(SECOND, queue.enter(&site, Some(reader(2)))).await;
    assert!(gone.is_err() && (queue.waiting() == 0));
    drop(first);
    assert!(queue.enter(&site, Some(reader(3))).await.is_some());
}
