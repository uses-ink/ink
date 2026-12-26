use super::killed;
use super::town::{Town, handle};
use crate::kept::Kept;
use crate::reads::Count;

#[test]
fn what_was_read_is_written_down_or_not_and_what_nobody_can_read_is_kept() {
    let wren = handle("wren");
    let all =
        |town: &Town| Kept::<Count>::at(town.0.reads(&wren)).read().map(|count| count.map(|count| count.site.all));
    killed(
        "settle",
        true,
        |_| {},
        |town, at, whole| {
            town.again();
            let all = all(town).unwrap();
            assert!(all == Some(2) || (all == Some(1) && !whole), "{at}: {all:?}");
        },
    );
    let broken = |town: &Town| std::fs::write(town.0.reads(&wren), "no numbers").unwrap();
    killed("settle", true, broken, |town, at, whole| {
        town.again();
        let kept = [town.0.reads(&wren), town.0.unread(&wren)].map(|path| std::fs::read(path).unwrap_or_default());
        assert!(kept.iter().any(|kept| kept == b"no numbers"), "{at}: it is lost");
        assert!(!whole || all(town).unwrap() == Some(1), "{at}");
    });
}
