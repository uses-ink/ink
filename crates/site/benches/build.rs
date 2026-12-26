//! How long a whole site takes to build, the first time and after one post was edited.

use std::num::{NonZeroU32, NonZeroUsize};

use divan::{Bencher, black_box};
use ink_site::{Blob, Build, Cache, Host, Limits, Scan, Shrink, Tree};
use jiff::Timestamp;
use jiff::civil::date;

const SITES: [u32; 4] = [10, 200, 2000, 5000];

fn main() {
    divan::main();
}

/// A post of about 2 KB, with what posts have: a heading, emphasis, code, a list, a quote and a link to another.
fn post(number: u32, ending: &str) -> Blob {
    let line = "The river runs past the old mill, where nobody has ground corn for years. ";
    let para = line.repeat(6);
    Blob::from(
        format!(
            "---\ntags: [t{}, t{}]\n---\n# Post number {number}\n\n{para}\n\n## A second part\n\n{para} *{line}* `x`\n\n\
             ```rust\nfn double(x: u32) -> u32 {{\n    x.wrapping_mul({number}) // {line}\n}}\n```\n\n- {line}\n- {line}\n\n\
             > {line}\n\nSee [the first one]({}).\n\n{para}\n{ending}",
            number % 12,
            number % 7,
            name(0),
        )
        .into_bytes(),
    )
}

/// A dated name, one day after another.
fn name(number: u32) -> String {
    let day = date(2000, 1, 1).saturating_add(jiff::Span::new().days(number));
    format!("{day}-post-{number}.md")
}

fn folder(posts: u32) -> Vec<(String, Blob)> {
    (0..posts).map(|number| (name(number), post(number, ""))).collect()
}

fn scan(files: &[(String, Blob)]) -> Tree {
    let mut scan = Scan::new(Limits::NONE);
    for (name, blob) in files {
        assert!(scan.blob(name, blob.clone()).is_ok(), "{name} is not taken");
    }
    scan.finish()
}

fn host() -> Option<Host> {
    let shrink = Shrink {
        widths: vec![NonZeroU32::new(640)?],
        quality: 70.0,
        speed: 6,
        pixels: u64::MAX,
        memory: u64::MAX,
        together: u64::MAX,
        later: false,
    };
    Some(Host {
        address: "http://wren.localhost".parse().ok()?,
        given: None,
        name: "wren".to_owned(),
        ink: None,
        secret: None,
        now: Timestamp::MAX,
        limits: Limits { list: NonZeroUsize::new(200)?, ..Limits::NONE },
        cards: false,
        search: true,
        shrink,
    })
}

/// Every post read and drawn, as a builder's first build of a folder does, without the disk.
#[divan::bench(args = SITES, sample_count = 10, sample_size = 1)]
fn first(bencher: Bencher<'_, '_>, posts: u32) {
    let (files, host) = (folder(posts), host());
    let built = host.clone().map(|host| Build::new(host).run(&scan(&files), &mut Cache::default()));
    assert!(matches!(built, Some(Ok(_))), "a site that does not build times nothing");
    bencher.bench_local(|| {
        let host = host.clone()?;
        Build::new(host).run(black_box(&scan(&files)), &mut Cache::default().lasting()).ok()
    });
}

/// One post changed since the last build of a builder that stayed.
#[divan::bench(args = SITES, sample_count = 20, sample_size = 1)]
fn edit(bencher: Bencher<'_, '_>, posts: u32) {
    let (mut files, host) = (folder(posts), host());
    let versions = [post(posts / 2, "One way.\n"), post(posts / 2, "Another.\n")];
    let Some(build) = host.map(Build::new) else { return };
    let mut cache = Cache::default().lasting();
    assert!(build.run(&scan(&files), &mut cache).is_ok(), "a site that does not build times nothing");
    let mut turn = 0;
    bencher.bench_local(|| {
        turn += 1;
        if let Some((file, version)) = files.get_mut(posts as usize / 2).zip(versions.get(turn % 2)) {
            file.1 = version.clone();
        }
        build.run(black_box(&scan(&files)), &mut cache).ok()
    });
}
