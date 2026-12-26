use model::Media;

use super::clean::{holds, photo};
use super::{Place, served};

#[test]
fn what_hides_in_a_jpeg_is_left_behind() {
    let sent = photo(b"");
    let clean = served(&sent, Media::Jpeg).bytes;
    let pixels = sent.windows(2).position(|at| at == b"\xff\xda").unwrap();
    assert!(clean.ends_with(&sent[pixels..]), "the pixels are all there");
    let scan = clean.windows(2).position(|at| at == b"\xff\xda").unwrap();
    let segment = |marker: u8, body: &[u8]| {
        [&[0xff, marker][..], &u16::try_from(body.len() + 2).unwrap().to_be_bytes(), body].concat()
    };
    let spliced = |at: usize, more: &[u8]| {
        let mut sent = clean.to_vec();
        sent.splice(at..at, more.iter().copied());
        served(&sent, Media::Jpeg).bytes
    };
    let end = clean.len() - 2;
    assert_eq!(spliced(end, &segment(0xfe, b"GPS")), clean, "a comment after the scan");
    assert_eq!(spliced(scan, &segment(0xeb, b"JP GPS")), clean, "a segment no list names");
    assert_eq!(spliced(scan, &segment(0xf5, b"GPS")), clean, "a marker with no meaning");
    assert_eq!(spliced(scan, b"GPS"), clean, "bytes between segments");
    // The segments that are kept are known by their names, not by their markers alone.
    for (marker, body) in
        [(0xe0, &b"JFXX\0GPS thumbnail"[..]), (0xe2, b"MPF\0GPS second picture"), (0xee, b"GPS, and long enough")]
    {
        assert_eq!(spliced(scan, &segment(marker, body)), clean, "{body:?}");
    }
    let profile = segment(0xe2, b"ICC_PROFILE\0\x01\x01the colours");
    assert!(holds(&spliced(scan, &profile), &profile), "a colour profile says how to draw");
    let transform = segment(0xee, b"Adobe\0\x64\0\0\0\0\x01");
    let kept = spliced(scan, &segment(0xee, b"Adobe\0\x64\0\0\0\0\x01GPS"));
    assert!(holds(&kept, &transform) && !holds(&kept, b"GPS"), "and so does Adobe, up to its transform");
    let preview = segment(0xe0, b"JFIF\0\x01\x01\0\0\x01\0\x01\x01\x01GPS");
    let kept = spliced(2, &preview);
    assert!(!holds(&kept, b"GPS") && holds(&kept, b"JFIF\0\x01\x01\0\0\x01\0\x01\0\0\xff"), "a preview in the header");
}

#[test]
fn a_jpeg_ends_where_a_second_frame_would_begin() {
    let clean = served(&photo(b""), Media::Jpeg).bytes;
    let frame = clean.windows(2).position(|at| at == b"\xff\xc0").unwrap();
    // A reader stops at the marker that stands alone, which ink leaves out.
    let sent = [&clean[..clean.len() - 2], b"\xff\x01", &clean[frame..]].concat();
    assert_eq!(served(&sent, Media::Jpeg).bytes, clean);
}

#[test]
fn a_jpeg_with_a_second_frame_before_any_pixels_is_left_out() {
    let clean = served(&photo(b""), Media::Jpeg).bytes;
    let at = |marker: &[u8]| clean.windows(2).position(|at| at == marker).unwrap();
    let (frame, scan) = (at(b"\xff\xc0"), at(b"\xff\xda"));
    // A reader takes the frame after the marker that stands alone, and ink ends the picture before it.
    let sent = [&clean[..scan], b"\xff\x01", &clean[frame..]].concat();
    let (picture, _) = Place::default().put(&sent, Media::Jpeg);
    assert!(picture.is_none());
}
