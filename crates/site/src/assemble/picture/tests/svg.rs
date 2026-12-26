use model::{Media, Problem};

use super::clean::{SIDEWAYS, holds, photo};
use super::{Code, Place, refused, served};

fn svg(inside: &str) -> Vec<u8> {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink"
        xmlns:sodipodi="http://sodipodi.sourceforge.net/DTD/sodipodi-0.dtd" viewBox="0 0 9 9"
        sodipodi:docname="/home/wren/GPS.svg" onload="GPS()">{inside}</svg>"#
    )
    .into_bytes()
}

#[test]
fn a_drawing_keeps_only_what_draws() {
    let drawn = r##"<path id="a" d="M0 0L9 9" fill="#e44"/><use href="#a"/>"##;
    let clean = served(&svg(drawn), Media::Svg);
    assert_eq!((clean.media, clean.size), (Media::Svg, None));
    assert!(holds(&clean.bytes, b"M0 0L9 9") && holds(&clean.bytes, b"\"#a\"") && holds(&clean.bytes, b"viewBox"));
    assert!(!holds(&clean.bytes, b"GPS"), "neither the editor's notes nor a handler");
    for hidden in [
        "<script>GPS()</script>",
        "<!-- GPS -->",
        "<metadata>GPS</metadata>",
        "<foreignObject><body xmlns=\"http://www.w3.org/1999/xhtml\">GPS</body></foreignObject>",
        "<a href=\"javascript:GPS()\"><path d=\"M0 0\"/></a>",
    ] {
        let clean = served(&svg(hidden), Media::Svg).bytes;
        assert!(!holds(&clean, b"GPS"), "{hidden} leaves {}", String::from_utf8_lossy(&clean));
    }
    for other in [
        "<image href=\"https://evil.test/a.png\"/>",
        "<style>@import url(https://evil.test/a.css); a { fill: url(//evil.test/b) }</style>",
        "<path style=\"fill:url(https://evil.test/a)\"/>",
    ] {
        let clean = served(&svg(other), Media::Svg).bytes;
        for fetch in [&b"@import"[..], b"url(http", b"url(//", b"href=\"http", b"href=\"//"] {
            assert!(!holds(&clean, fetch), "{other} leaves {}", String::from_utf8_lossy(&clean));
        }
    }
    assert_eq!(
        refused(&mut Place::default(), b"<svg xmlns=\"http://www.w3.org/2000/svg\"><g>", Media::Svg),
        Code::PictureBroken
    );
}

#[test]
fn a_drawing_has_the_size_it_says_in_pixels() {
    let size = |said: &str| {
        let drawing = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" {said}><path d="M0 0L9 9"/></svg>"#);
        served(drawing.as_bytes(), Media::Svg).size
    };
    assert_eq!(size(r#"width="40" height="20""#), Some((40, 20)));
    for unsaid in ["", r#"width="40""#, r#"width="4em" height="2em""#, r#"width="100%" height="9""#] {
        assert_eq!(size(unsaid), None, "{unsaid}");
    }
}

#[test]
fn a_photo_inside_a_drawing_loses_its_metadata_too() {
    let photo = photo(&[SIDEWAYS, b"GPS"].concat());
    let hex = percent_encoding::percent_encode(&photo, percent_encoding::NON_ALPHANUMERIC);
    let sent = svg(&format!(r#"<image width="9" height="9" xlink:href="data:image/jpeg,{hex}"/>"#));
    let clean = String::from_utf8(served(&sent, Media::Svg).bytes.to_vec()).unwrap();
    let start = clean.find("data:image/jpeg;base64,").expect(&clean);
    // `GPS` at each of the three places a byte may start in base64.
    assert!(!["R1BT", "dQU", "HUF"].iter().any(|gps| clean[start..].contains(gps)), "{clean}");
}

#[test]
fn a_drawing_may_name_a_text_but_not_repeat_it_without_end() {
    let named = |uses: usize| {
        let text = "&a;".repeat(uses);
        let name = "x".repeat(4096);
        format!(
            "<!DOCTYPE svg [<!ENTITY a \"{name}\">]><svg xmlns=\"http://www.w3.org/2000/svg\"><text>{text}</text></svg>"
        )
    };
    assert!(holds(&served(named(2).as_bytes(), Media::Svg).bytes, &[b'x'; 8192]));
    assert_eq!(refused(&mut Place::default(), named(1000).as_bytes(), Media::Svg), Code::PictureBroken);
}

#[test]
fn what_a_drawing_says_is_said_as_it_was() {
    let text = "<text><tspan>in</tspan><tspan>k</tspan> <tspan>a</tspan>nd<tspan>&amp;</tspan></text>";
    let clean = served(&svg(text), Media::Svg).bytes;
    assert!(holds(&clean, text.as_bytes()), "{}", String::from_utf8_lossy(&clean));
}

#[test]
fn an_import_goes_alone() {
    for style in [
        "<style>@import url(https://evil.test/a;b.css) screen; .a { fill: red }</style>",
        "<style>@IMPORT 'a.css'; .a { fill: red }</style>",
        "<style><![CDATA[@import \"x;y\"; .a > b { fill: red }]]></style>",
        "<style><![CDATA[@import url(https://evil.test/a;b.css); .a { fill: red }]]></style>",
    ] {
        let clean = served(&svg(style), Media::Svg).bytes;
        assert!(holds(&clean, b"fill: red") && holds(&clean, b".a"), "{}", String::from_utf8_lossy(&clean));
        assert!(!holds(&clean, b"import") && !holds(&clean, b".css"), "{}", String::from_utf8_lossy(&clean));
    }
}

#[test]
fn a_drawing_tells_nothing_of_where_it_was_drawn() {
    let clean = served(
        &svg("<image href=\"file:///home/wren/a.png\"/><g data-path=\"/home/wren\"><path d=\"M0 0\"/></g>"),
        Media::Svg,
    );
    assert!(!holds(&clean.bytes, b"wren"), "{}", String::from_utf8_lossy(&clean.bytes));
}

#[test]
fn what_a_drawing_loses_is_named() {
    let told = |inside: &str| {
        let line = Place::default().put(&svg(inside), Media::Svg).1;
        line.diagnostics.into_iter().map(|note| note.problem).collect::<Vec<_>>()
    };
    let part = |name: &str| vec![Problem::PicturePart { name: name.to_owned() }];
    assert_eq!(told("<foreignObject><p>words</p></foreignObject>"), part("foreignObject"));
    assert_eq!(told("<image href=\"https://a.test/b.png\"/>"), part("image"));
    let unseen = "<metadata><x/></metadata><script>x()</script><sodipodi:namedview/><title>a</title><path d=\"M0 0\"/>";
    assert_eq!(told(unseen), []);
}

#[test]
fn a_drawing_whose_names_have_a_prefix_is_one_too() {
    let drawing = "<ns0:svg xmlns:ns0=\"http://www.w3.org/2000/svg\" xmlns:i=\"urn:x\" viewBox=\"0 0 9 9\">\
                   <ns0:path d=\"M0 0L9 9\"/><i:note>mine</i:note></ns0:svg>";
    let clean = served(drawing.as_bytes(), Media::Svg).bytes;
    assert!(holds(&clean, b"M0 0L9 9") && !holds(&clean, b"mine"), "{}", String::from_utf8_lossy(&clean));
}

#[test]
fn words_that_only_look_like_an_import_stay() {
    for text in ["<text>@import is css;</text>", "<text><![CDATA[@import is css;]]></text>"] {
        let clean = served(&svg(text), Media::Svg).bytes;
        assert!(holds(&clean, b"@import is css;"), "{}", String::from_utf8_lossy(&clean));
    }
}

#[test]
fn an_avif_inside_a_drawing_stays() {
    let avif = super::avif();
    let hex = percent_encoding::percent_encode(&avif, percent_encoding::NON_ALPHANUMERIC);
    let sent = svg(&format!(r#"<image width="9" height="9" xlink:href="data:image/avif,{hex}"/>"#));
    assert!(holds(&served(&sent, Media::Svg).bytes, b"data:image/avif;base64,"));
}
