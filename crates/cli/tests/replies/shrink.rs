//! What a server has done with the pictures a build leaves for later.

use std::io::Write as _;
use std::process::{Output, Stdio};

use disk::{Boot, Published};
use model::{Answer, Batch, Card, Look, Order, Path, Want, Wants};

use crate::Place;
use crate::hand::Hand;

/// A place with a picture wide enough for a smaller copy, and low: whoever shrinks it gives way to all else.
pub fn place() -> (Place, Path) {
    let place = Place::new();
    let image = image::RgbImage::from_fn(700, 20, |x, _| image::Rgb([u8::try_from(x / 3).unwrap(), 90, 40]));
    image.save(place.path().join("notes/canal.png")).unwrap();
    std::fs::write(place.path().join("notes/shown.md"), "![canal](canal.png) [boat](boat.png)\n").unwrap();
    (place, "canal.png".parse().unwrap())
}

impl Place {
    fn has(&self, route: &str) -> bool {
        let folder = camino::Utf8PathBuf::from_path_buf(self.path().join("site")).unwrap();
        Published::open(&folder, Boot::now().as_ref()).unwrap().unwrap().read(&route.parse().unwrap()).is_ok()
    }
}

fn want(file: Path) -> Want {
    Want { file, cost: 1, card: None, smaller: true, mailed: false }
}

/// Has a batch done in so much memory.
fn shrink(place: &Place, batch: &Batch, memory: &str) -> Output {
    let words = ["shrink", "notes", "--cache", "cache", "--together", "100000000B", "--max-memory", memory];
    let mut ink = place.ink(&words);
    ink.env("RAYON_NUM_THREADS", "2");
    let mut child = ink.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let mut to = child.stdin.take().unwrap();
    // One that stops before it asks for its order leaves nobody to read it.
    if let Err(error) = writeln!(to, "{}", serde_json::to_string(batch).unwrap()) {
        assert_eq!(error.kind(), std::io::ErrorKind::BrokenPipe);
    }
    // It ends with whoever asked, so that is there until it did.
    let ended = child.wait_with_output().unwrap();
    drop(to);
    ended
}

fn wants(hand: &mut Hand) -> Wants {
    let [Answer::Live { wants, .. }, _] = hand.build(false).unwrap() else { panic!("not live") };
    wants
}

#[test]
fn a_build_finds_what_was_shrunk_since_the_last() {
    let (place, file) = place();
    let mut hand = Hand::new(&place, &["--later", "9"]);
    let before = wants(&mut hand);
    assert_eq!((before.pictures, &before.first[0].file), (1, &file));
    assert!(!place.has("/canal.png-640w.avif"));
    let done = shrink(&place, &Batch::Make(vec![want(file)]), "1000000000B");
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    assert_eq!(wants(&mut hand), Wants::default());
    assert!(place.has("/canal.png-640w.avif"));
}

#[test]
fn no_more_are_named_than_were_asked_for() {
    let (place, _) = place();
    std::fs::copy(place.path().join("notes/canal.png"), place.path().join("notes/boat.png")).unwrap();
    let mut hand = Hand::new(&place, &["--later", "1"]);
    let named =
        |wants: Wants| (wants.first.iter().map(|want| want.file.to_string()).collect::<Vec<_>>(), wants.pictures);
    assert_eq!(named(wants(&mut hand)), (vec!["boat.png".to_owned()], 2));
    let mut after = |name: &str| {
        let order = Order { after: Some(name.parse().unwrap()), ..Hand::order(false) };
        let [Answer::Live { wants, .. }, _] = hand.ask(&order).unwrap() else { panic!("not live") };
        named(wants)
    };
    assert_eq!(after("boat.png"), (vec!["canal.png".to_owned()], 2));
    assert_eq!(after("canal.png"), (Vec::new(), 2));
}

#[test]
fn one_noted_as_unread_is_left_out() {
    let (place, file) = place();
    assert!(shrink(&place, &Batch::Refuse(want(file)), "1000000000B").status.success());
    let mut hand = Hand::new(&place, &["--later", "9"]);
    assert!(hand.live(false).contains("reading it takes more than it may"));
    assert!(!place.has("/canal.png"));
}

#[test]
fn it_stops_at_its_memory_and_says_what_is_no_fault_of_a_picture() {
    let (place, file) = place();
    let batch = Batch::Make(vec![want(file)]);
    let run = |memory: u64| shrink(&place, &batch, &format!("{memory}B"));
    // The thread that watches for the one who asked comes first, and where that does not fit it panics: a server reads that
    // as too much memory, which it is. ink says where it gave up and nothing else.
    let threadless = |ended: &Output| {
        let said = String::from_utf8_lossy(&ended.stderr);
        ["error[cli.threads]", "library/std/src/thread/"].iter().any(|none| said.contains(none))
    };
    // Less than the stacks of its two threads, then enough for anything. How much the threads take differs from one
    // system and allocator to another, so the least that holds them is looked for.
    let (mut few, mut enough) = (3_000_000, 1_000_000_000);
    let ended = run(few);
    assert!(!ended.status.success() && threadless(&ended), "not even its threads fit: {ended:?}");
    // The run that just fits is the one looked at: another with the same bytes can miss by a page.
    let mut fits = run(enough);
    while enough - few > 1 << 16 {
        let half = u64::midpoint(few, enough);
        let ended = run(half);
        if threadless(&ended) {
            few = half;
        } else {
            (enough, fits) = (half, ended);
        }
    }
    let broke = fits.status;
    assert!(!broke.success() && broke.code() != Some(3), "{broke} with {enough} bytes, where the threads just fit");
    std::fs::rename(place.path().join("notes"), place.path().join("gone")).unwrap();
    let lost = shrink(&place, &batch, "1000000000B");
    assert_eq!(lost.status.code(), Some(3));
    assert!(String::from_utf8_lossy(&lost.stderr).contains("the pictures could not be shrunk"));
}

#[test]
fn a_page_has_its_card_once_that_was_drawn() {
    let (place, _) = place();
    std::fs::write(place.path().join("notes/gears.md"), "# Gears\n").unwrap();
    let mut hand = Hand::new(&place, &["--later", "9", "--cards"]);
    let Wants { first, pictures } = wants(&mut hand);
    assert_eq!(pictures, 1, "the picture");
    let (gears, rest): (Vec<_>, Vec<_>) =
        first.into_iter().filter(|want| want.card.is_some()).partition(|want| want.file.as_str() == "gears.md");
    assert_eq!(gears[0].card, Some(Card::new("Gears", "wren", Look::Quiet)));
    assert!(shrink(&place, &Batch::Make(gears), "1000000000B").status.success());
    let left = |hand: &mut Hand| wants(hand).first.into_iter().filter(|want| want.card.is_some()).collect::<Vec<_>>();
    assert_eq!(left(&mut hand), rest);
    for want in rest {
        assert!(shrink(&place, &Batch::Refuse(want), "1000000000B").status.success());
    }
    assert_eq!(left(&mut hand), []);
}
