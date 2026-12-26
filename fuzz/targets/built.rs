#![no_main]
//! What a build that was taken over may answer: the server draws what it tells its writer on any width without
//! giving up, and no name or address it says itself steers their terminal.

#![expect(clippy::unwrap_used, clippy::indexing_slicing, reason = "a target: a panic is what it finds")]

#[expect(clippy::unwrap_used, reason = "a target may panic")]
mod press;
#[expect(dead_code, clippy::unwrap_used, reason = "a target uses what it needs of it, and may panic")]
mod within;

use std::sync::LazyLock;

use ink_server::fuzz;
use libfuzzer_sys::arbitrary::{self, Arbitrary};
use libfuzzer_sys::fuzz_target;
use model::Handle;
use serde_json::{Value, json};
use show::Screen;
use tokio::runtime::{Builder, Runtime};
use within::{Within, plain};

static RUNTIME: LazyLock<Runtime> =
    LazyLock::new(|| Builder::new_multi_thread().worker_threads(1).enable_all().build().unwrap());

#[derive(Debug, Arbitrary)]
enum Line<'a> {
    Live {
        report: &'a str,
        /// What became of the one file, and its name or address.
        sole: Option<(u8, &'a str)>,
        next: Option<i32>,
        /// The pictures that wait, what each takes, and the title of its card.
        wants: Vec<(&'a str, u64, Option<&'a str>)>,
        pictures: usize,
    },
    Refused(&'a str),
    /// Anything at all.
    Raw(&'a [u8]),
}

impl Line<'_> {
    fn bytes(&self) -> Vec<u8> {
        let answer = match *self {
            Self::Raw(bytes) => return bytes.to_vec(),
            Self::Refused(report) => json!({"refused": {"report": report, "files": {"files": [], "left": 0}}}),
            Self::Live { report, sole, next, ref wants, pictures } => {
                let sole = sole.map(|(how, name)| {
                    let how = ["at", "draft", "off"][usize::from(how % 3)];
                    Value::Object([(how.to_owned(), json!(name))].into_iter().collect())
                });
                let next = next.map(|next| jiff::Timestamp::from_second(next.into()).unwrap().to_string());
                let wants: Vec<Value> = wants
                    .iter()
                    .map(|&(file, cost, title)| {
                        let card = title.map(|title| json!({"title": title, "name": title, "look": "paper"}));
                        json!({"file": file, "cost": cost, "card": card})
                    })
                    .collect();
                let wants = json!({"first": wants, "pictures": pictures});
                let files = json!({"files": [], "left": pictures});
                json!({"live": {"report": report, "sole": sole, "files": files, "next": next, "wants": wants}})
            }
        };
        answer.to_string().into_bytes()
    }
}

fuzz_target!(|built: (Line<'_>, u8, bool)| {
    let (line, width, again) = built;
    let within = Within::new();
    let press = press::of(&within);
    let handle: Handle = "wren".parse().unwrap();
    let told = RUNTIME.block_on(async { fuzz::answer(&press, &handle, &line.bytes(), again).unwrap() });
    let Some(told) = told else { return };
    for colour in [false, true] {
        let screen = Screen::new(colour, width.into());
        let _ = (told.draw(&screen), told.page().draw(&screen));
    }
    for end in &told.end {
        plain(&end.draw(&Screen::plain()));
    }
});
