//! The bytes that say what is in a pack. A pack is made again from its folder, so a new shape needs no new layout number,
//! but every site of a server is away until its pack is: whoever changes this says so in the log.

use std::collections::BTreeMap;

use model::{Codec, Hash, Keep, Media, Route};

use super::{Boot, List, Span};
use crate::pack::Item;

#[test]
fn the_list_of_a_site_has_the_shape_it_had() {
    let hash = Hash::of(b"page");
    let item = Item {
        media: Media::Html,
        keep: Keep::Ask,
        shut: false,
        page: true,
        hash,
        whole: Span { at: 48, len: 4 },
        copies: BTreeMap::from([(Codec::of(Media::Html)[0], Span { at: 52, len: 2 })]),
    };
    let list = List {
        squeeze: hash,
        by: Some(hash),
        boot: Some(Boot::named("a")),
        safe: true,
        files: BTreeMap::from([(Route::home(), item)]),
        words: None,
        record: Some(Span { at: 54, len: 2 }),
        account: None,
    };
    let written = serde_json::to_string(&list).unwrap().replace(&hash.to_string(), "HASH");
    assert_eq!(
        written,
        r#"{"squeeze":"HASH","by":"HASH","boot":"a","safe":true,"files":{"/":{"media":"text/html; charset=utf-8","keep":"ask","page":true,"hash":"HASH","whole":[48,4],"copies":{"brotli":[52,2]}}},"words":null,"record":[54,2]}"#
    );
    let before = serde_json::to_string(&list).unwrap().replace(r#""words":null,"#, "");
    assert_eq!(serde_json::from_str::<List>(&before).unwrap(), list, "one from before sites were searched");
    // One with an account says whose it is, and one without is as it was before there was such a thing.
    let account = "@wren@social.example".parse().ok();
    let written = serde_json::to_string(&List { account, ..list }).unwrap();
    assert!(written.ends_with(r#","account":"@wren@social.example"}"#), "{written}");
}
