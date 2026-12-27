use model::Path;
use proptest::prelude::*;

use super::Raw;

fn named(text: &[u8], path: &str) -> bool {
    let path: Path = path.parse().unwrap();
    !Raw::named(&[Raw(text)], &[&path]).is_empty()
}

#[test]
fn a_name_is_found_however_it_is_written() {
    let ways = [
        ("![](pics/boat.png)", "boat.png"),
        ("![[boat.png]]", "boat.png"),
        ("![](pics/bo%61t.png)", "boat.png"),
        ("![](pics/bo&#97;t.png)", "boat.png"),
        ("![](pics/bo&#x61;t.png)", "boat.png"),
        ("![](pics/%&#54;1.png)", "a.png"),
        ("image: \"pics/\\x62o\\u0061t.png\"", "boat.png"),
        ("![](pics/Boat.PNG)", "boat.png"),
        ("![](pics/my\\_boat.png)", "my_boat.png"),
        ("![](pics/my&lowbar;boat.png)", "my_boat.png"),
        ("![](<pics/my boat.png>)", "my boat.png"),
        ("![](pics/my%20boat.png)", "my boat.png"),
        ("![](pics/100%2525.png)", "100%25.png"),
        ("![](pics/café.png)", "café.png"),
        ("![](pics/cafe\u{301}.png)", "café.png"),
        ("![](pics/caf&eacute;.png)", "café.png"),
        ("![](pics/caf&#233;.png)", "café.png"),
        ("![](pics/caf%C3%A9.png)", "café.png"),
        ("![](pics/caf%E9.png)", "café.png"),
        ("image: \"caf\\xe9.png\"", "café.png"),
        ("image: \"caf\\u00e9.png\"", "café.png"),
        ("![](pics/日記.png)", "日記.png"),
        ("![](pics/caf&eacute.png)", "café.png"),
        ("見てboat.pngを", "boat.png"),
        ("_boat.png_", "boat.png"),
        ("boat.png", "boat.png"),
    ];
    for (text, name) in ways {
        let path = format!("pics/{name}");
        assert!(named(text.as_bytes(), &path), "{name} in {text}");
        for (mark, wide) in [([0xFF, 0xFE], u16::to_le_bytes as fn(u16) -> [u8; 2]), ([0xFE, 0xFF], u16::to_be_bytes)] {
            let wide: Vec<u8> = text.encode_utf16().flat_map(wide).collect();
            assert!(named(&wide, &path), "{name} in {text}, two bytes a letter");
            assert!(named(&[&mark, wide.as_slice()].concat(), &path), "{name} in {text}, which says so");
        }
    }
}

#[test]
fn another_name_is_not_found() {
    let others = [
        ("data.png", "a.png"),
        ("my-boat.png", "boat.png"),
        ("a.pngx", "a.png"),
        ("a.jpg", "a.png"),
        ("bo at.png", "boat.png"),
        ("cafe.png", "café.png"),
        ("![](boat.png)", "日記.png"),
        ("", "a.png"),
    ];
    for (text, path) in others {
        assert!(!named(text.as_bytes(), path), "{path} in {text}");
    }
}

#[test]
fn a_folder_written_before_a_name_rules_out_only_files_of_that_name_elsewhere() {
    let named = |text: &str, sent: &[&str]| -> Vec<String> {
        let paths: Vec<Path> = sent.iter().map(|path| path.parse().unwrap()).collect();
        let named = Raw::named(&[Raw(text.as_bytes())], &paths.iter().collect::<Vec<_>>());
        named.into_iter().map(ToString::to_string).collect()
    };
    let sent = ["1.png", "press/1.png", "a/trip/1.png", "b/my trip/1.png", "Mum's (2)/1.png"];
    let all: Vec<_> =
        sent.iter().map(ToString::to_string).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
    assert_eq!(named("![](press/1.png)", &sent), ["press/1.png"]);
    assert_eq!(named("![](Pr%65ss/1.png)", &sent), all, "as it is written it may be any");
    assert_eq!(named("![[Mum's (2)/1.png]]", &sent), ["Mum's (2)/1.png"]);
    assert_eq!(named("![](<b/my trip/1.png>)", &sent), ["a/trip/1.png", "b/my trip/1.png"]);
    for text in ["![](1.png)", "![](../1.png)", "image: /1.png", "![](https://wren.uses.ink/1.png)", "![](other/1.png)"]
    {
        assert_eq!(named(text, &sent), all, "{text}");
    }
    assert_eq!(named("![](trip/1.png)", &["press/1.png"]), ["press/1.png"], "no other can be meant");
}

/// However many files have one name and however often it is there, each letter is read a few times.
#[test]
fn many_files_of_one_name_are_looked_for_at_once() {
    let paths: Vec<Path> = (0..9_000).map(|n| format!("d{n}/a.png").parse().unwrap()).collect();
    let text = (0..40_000).map(|n| format!("![](x{n}/a.png)")).collect::<Vec<_>>().join(" ");
    assert_eq!(Raw::named(&[Raw(text.as_bytes())], &paths.iter().collect::<Vec<_>>()).len(), paths.len());
}

/// In Latin 1 an accent is one byte; in Shift JIS the second byte of a letter may be an `A`. Nothing says which it is.
#[test]
fn a_name_in_an_encoding_nobody_knows_is_found_by_the_rest_of_it() {
    assert!(named(b"![](pics/caf\xe9.png)", "pics/café.png"));
    assert!(named("![](pics/café.png)\0".as_bytes(), "pics/café.png"));
    assert!(named(b"![](\xf4\xee/me.png)", "фо/me.png"));
    assert!(named(b"![](pics/x\x83\x41y.png)", "pics/xアy.png"));
    assert!(!named(b"![](pics/x\x83\x41.png)", "pics/xアy.png"));
    assert!(!named(b"\xe9 ![](pics/data.png)", "pics/a.png"));
}

proptest! {
    #[test]
    fn any_name_is_found_as_an_address_has_it(name in r"[\w \-_.&%'()]{1,12}\.png", before in "\\PC{0,20}") {
        let path = format!("pics/{name}");
        prop_assume!(path.parse::<Path>().is_ok_and(|path| path.name() == name));
        let written = percent_encoding::utf8_percent_encode(&name, percent_encoding::NON_ALPHANUMERIC).to_string();
        let text = format!("{before} ![](pics/{written})");
        prop_assert!(named(text.as_bytes(), &path), "{}", text);
        let text = format!("{before} ![](<pics/{name}>)");
        prop_assert!(named(text.as_bytes(), &path), "{}", text);
    }

    #[test]
    fn any_bytes_are_read(bytes in prop::collection::vec(any::<u8>(), 0..200)) {
        named(&bytes, "é a.png");
    }
}
