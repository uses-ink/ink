use std::collections::BTreeSet;
use std::num::NonZeroU32;
use std::sync::Arc;

use model::{Code, Fate, Hash, Media, Path, Report, Tint};

use store::{Avif, Shelf};

use super::super::photo::Photo;
use super::super::work::Work;
use super::super::{Gallery, Pictures, Shrinking};
use super::{Place, png, refused};
use crate::assemble::found::Sent;
use crate::assemble::outputs::Outputs;
use crate::host::Shrink;
use crate::scan::Blob;

#[test]
fn copies_left_for_later_are_named_and_found_once_they_are_made() {
    let mut place = Place::shrink(|shrink| shrink.later = true);
    let bytes = png(32, 16);
    let path: Path = "canal.png".parse().unwrap();
    let blob = Blob { bytes: Arc::from(bytes.as_slice()), hash: Hash::of(&bytes) };
    let mut known = Pictures::default();
    let mut placed = |place: &Place| {
        let shrinking = Shrinking { shrink: &place.shrink, sent: &place.sent };
        let sent = vec![(Sent { path: &path, media: Media::Png, blob: &blob }, vec![None])];
        let mut report = Report::default();
        let shelf = (&place.shelf, Some(&mut known));
        (shrinking.place(sent, &mut Outputs::new(), shelf, &mut report), report)
    };
    let (Gallery { pictures, wants }, _) = placed(&place);
    assert_eq!((pictures[0].variants.len(), pictures[0].tint, place.shelf.made()), (0, None, 0));
    assert!(Arc::ptr_eq(&pictures[0].bytes, &blob.bytes), "nothing was to be taken out, so it is there once");
    assert!(wants[&path].cost > bytes.len() as u64);

    place.shrink.make(std::slice::from_ref(&blob), &place.shelf);
    for _ in 0..2 {
        let (Gallery { pictures, wants }, _) = placed(&place);
        assert_eq!((pictures[0].variants.len(), pictures[0].tint, wants.len()), (3, Some(Tint::Red), 0));
    }
    // Other settings make other copies, whatever was known.
    place.shrink.quality = 51.0;
    assert_eq!(placed(&place).0.wants.len(), 1);

    place.shrink.refuse(&blob, &place.shelf);
    let (Gallery { pictures, wants }, report) = placed(&place);
    assert_eq!((pictures.len(), wants.len()), (0, 0));
    assert_eq!(report.files()[0].fate, Fate::Skipped(Code::PictureBroken));
}

#[test]
fn a_picture_of_the_last_build_is_not_cleaned_again() {
    let bytes = super::clean::photo(super::clean::SIDEWAYS);
    let path: Path = "canal.jpg".parse().unwrap();
    let blob = Blob { bytes: Arc::from(bytes.as_slice()), hash: Hash::of(&bytes) };
    let (place, mut known) = (Place::default(), Pictures::default());
    let mut placed = || {
        let shrinking = Shrinking { shrink: &place.shrink, sent: &place.sent };
        let sent = vec![(Sent { path: &path, media: Media::Jpeg, blob: &blob }, vec![None])];
        let shelf = (&place.shelf, Some(&mut known));
        shrinking.place(sent, &mut Outputs::new(), shelf, &mut Report::default()).pictures.remove(0).bytes
    };
    assert!(Arc::ptr_eq(&placed(), &placed()));
}

#[test]
fn a_picture_that_could_not_be_read_is_not_read_again() {
    let mut bytes = png(32, 16);
    let end = bytes.len() - 30;
    bytes[end] ^= 0xff;
    let mut place = Place::default();
    assert_eq!(refused(&mut place, &bytes, Media::Png), Code::PictureBroken);
    let made = place.shelf.made();
    assert_eq!((refused(&mut place, &bytes, Media::Png), place.shelf.made()), (Code::PictureBroken, made));
}

#[test]
fn pictures_that_do_not_fit_in_memory_together_are_made_one_after_the_other() {
    let bytes = png(32, 16);
    let memory = Photo::open(&bytes, Media::Png).unwrap().reading(8).cost;
    let shrink = Shrink {
        widths: vec![NonZeroU32::new(8).unwrap()],
        quality: 50.0,
        speed: 10,
        pixels: 10_000,
        memory,
        together: memory,
        later: false,
    };
    let shrinking = Shrinking { shrink: &shrink, sent: &BTreeSet::new() };
    let blob = Blob { bytes: Arc::from(bytes.as_slice()), hash: Hash::of(&bytes) };
    let paths: Vec<Path> = (0..5).map(|n| format!("{n}.png").parse().unwrap()).collect();
    let sent = || paths.iter().map(|path| Sent { path, media: Media::Png, blob: &blob }).collect::<Vec<_>>();
    let opened = sent().iter().map(|sent| shrinking.open(sent.blob, &Shelf::default())).collect();
    let batches: Vec<_> = shrinking.batches(opened, Work::read).iter().map(Vec::len).collect();
    assert_eq!(batches.iter().filter(|&&held| held > 0).copied().collect::<Vec<_>>(), [1; 5]);
    let placed = shrinking
        .place(
            sent().into_iter().map(|sent| (sent, vec![None])).collect(),
            &mut Outputs::new(),
            (&Shelf::default(), None),
            &mut Report::default(),
        )
        .pictures;
    assert_eq!(placed.iter().map(|picture| &picture.source).collect::<Vec<_>>(), paths.iter().collect::<Vec<_>>());
    assert!(placed.iter().all(|picture| picture.variants.len() == 1));
}

#[test]
fn a_verdict_says_the_same_to_every_build() {
    let bytes = png(32, 16);
    for (problem, code) in [(Photo::heavy(9), Code::PictureHeavy), (Photo::broken(&"no end"), Code::PictureBroken)] {
        let mut place = Place::default();
        let shrinking = Shrinking { shrink: &place.shrink, sent: &place.sent };
        shrinking.refuse(Hash::of(&bytes), problem, &place.shelf);
        assert_eq!(refused(&mut place, &bytes, Media::Png), code);
    }
}

#[test]
fn copies_that_are_there_are_served_while_the_colour_is_not() {
    let place = Place::shrink(|shrink| shrink.later = true);
    let bytes = png(32, 16);
    let blob = Blob { bytes: Arc::from(bytes.as_slice()), hash: Hash::of(&bytes) };
    let read = Photo::open(&bytes, Media::Png).unwrap().reading(32).size.0;
    let Shrink { quality, speed, .. } = place.shrink;
    let shrinking = Shrinking { shrink: &place.shrink, sent: &place.sent };
    let copies = || shrinking.open(&blob, &place.shelf).map(|(served, work)| (served.copies.len(), work.is_some()));
    for (width, there) in [(8, 0), (16, 0), (32, 3)] {
        place.shelf.keep(&Avif { source: blob.hash, read, width, quality, speed }, vec![1]);
        assert_eq!(copies().unwrap(), (there, true), "all of them or none");
    }
}
