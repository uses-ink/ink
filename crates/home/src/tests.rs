mod docs;
mod front;
mod link;

use model::{Artifacts, Gate, Look, Media, Report, Route, Secret};
use scraper::{Html, Selector};
use show::{Listing, Screen};
use site::{Build, Cache, Limits, Missing, Scan, Sitemap};
use strum::VariantArray as _;

mod said;
mod scale;

use crate::docs::Docs;
use crate::sample::{Sample, WREN};
use crate::sheet::Sheet;
use crate::term::shown::Shown;
use crate::{Here, Home};

/// Files a writer sends, each its name and its text.
type Files = Vec<(String, String)>;

/// What a writer may send, for the docs to say.
const ROOM: crate::Room =
    crate::Room { file: model::Size(1 << 20), folder: model::Size(1 << 30), files: 100, changes: 10 };

fn here() -> Here {
    let domain = "https://uses.ink".parse().unwrap();
    Here {
        gate: Gate::new(&domain, 22),
        domain,
        github: true,
        contact: None,
        print: "SHA256:x".to_owned(),
        room: ROOM,
        domains: Some(crate::Domains { bare: false, kept: 30 }),
    }
}

fn built() -> Artifacts {
    let built = Home::build(&here()).unwrap();
    let noted: Vec<_> = built.report.files().iter().filter(|file| !file.diagnostics.is_empty()).collect();
    assert!(noted.is_empty(), "{noted:#?}");
    built.artifacts
}

/// The pages of a server that is not at uses.ink.
fn other() -> Artifacts {
    let domain = "http://ink.test".parse().unwrap();
    Home::build(&Here {
        gate: Gate::new(&domain, 2222),
        domain,
        github: false,
        contact: None,
        print: "SHA256:x".to_owned(),
        room: ROOM,
        domains: None,
    })
    .unwrap()
    .artifacts
}

fn page(site: &Artifacts, route: &Route) -> Html {
    Html::parse_document(str::from_utf8(&site.get(route).unwrap().bytes).unwrap())
}

fn each<'a>(page: &'a Html, css: &str, name: &str) -> Vec<&'a str> {
    let css = Selector::parse(css).unwrap();
    page.select(&css).filter_map(|element| element.value().attr(name)).collect()
}

/// The folder of the sample after `change`, built after the build that left `cache`.
fn send(cache: &mut Cache, change: impl Fn(&mut Files)) -> Result<Report, exn::Exn<site::Error>> {
    let text = |file: &include_dir::File<'_>| {
        (file.path().to_str().unwrap().to_owned(), file.contents_utf8().unwrap().to_owned())
    };
    let mut files: Files = WREN.files().map(text).collect();
    files.extend(Sample::pictures().map(|(name, text)| (name.to_owned(), text)));
    change(&mut files);
    let mut scan = Scan::new(Limits::NONE);
    for (name, text) in files {
        scan.file(&name, text.into_bytes())?;
    }
    let mut host = Home::host("https://wren.uses.ink".parse().unwrap(), "wren");
    host.secret = Some(Secret::new([7; 32]));
    Ok(Build::new(host).emit((Sitemap,)).run(&scan.finish(), cache)?.report)
}

/// What a terminal of the front page shows between the commands and the address, without git's word before each line.
fn shown(name: &str) -> String {
    let here = here();
    let ways = Shown { here: &here }.ways();
    let way = ways.iter().find(|way| way.name == name).unwrap();
    let lines = way.shown.iter().map(|line| line.iter().map(|(_, text)| text.as_ref()).collect::<String>());
    let told = lines.filter(|line| !line.starts_with("$ ") && !line.contains("https://"));
    told.map(|line| line.trim_start_matches("remote: ").to_owned() + "\n").collect()
}

#[test]
fn a_terminal_on_the_front_page_shows_what_ink_says() {
    let without = |files: &mut Files, start: &str| files.retain(|(name, _)| !name.starts_with(start));
    let add = |files: &mut Files, name: &str, text: &str| files.push((name.into(), text.into()));
    let edit = |files: &mut Files, start: &str| {
        files.iter_mut().find(|(name, _)| name.starts_with(start)).unwrap().1.push_str("\nx\n");
    };
    let says = |before: &dyn Fn(&mut Files), after: &dyn Fn(&mut Files)| {
        let mut cache = Cache::default();
        send(&mut cache, before).unwrap();
        let report = send(&mut cache, after).unwrap();
        Listing { report: &report, site: None, rows: show::Shown::Glance, text: |_: &_| None }.draw(&Screen::plain())
    };
    let old = |files: &mut Files| {
        without(files, "2025-12-28");
        add(files, "old.md", "# old");
    };
    assert_eq!(shown("rsync"), says(&old, &|_| {}));
    assert_eq!(shown("git"), says(&|files| without(files, "2026-08-21"), &|_| {}));
    assert_eq!(shown("scp"), says(&|files| edit(files, "about"), &|_| {}));
    assert_eq!(shown("a pipe"), says(&|_| {}, &|files| add(files, &Sample::file(), &Sample::text())));
}

#[test]
fn the_sheet_declares_every_colour_a_drawing_uses() {
    let (sheet, crayon) = (Sheet::text(), look::Sheets::look(Look::Crayon));
    for tone in ["ink", "sheet", "soft", "sun", "lead", "bubble", "sky", "tomato", "grass", "good"] {
        let declared = format!("--{tone}:");
        assert!(sheet.contains(&declared) || crayon.contains(&declared), "{tone}");
    }
}

#[test]
fn the_pages_of_another_server_send_nobody_to_uses_ink() {
    let site = other();
    let text = |route: &Route| page(&site, route).root_element().text().collect::<String>();
    for (route, _) in site.iter().filter(|(_, file)| file.media == Media::Html) {
        assert!(!page(&site, route).html().contains("uses.ink"), "{route} leads to uses.ink");
        let text = text(route);
        for wrong in ["github", "{{", "{%"] {
            let ours = wrong == "github" && route.as_str() == "/docs/write/markdown/";
            assert!(ours || !text.contains(wrong), "{route} says {wrong}");
        }
    }
    let front = text(&Route::home());
    for said in ["ssh -p 2222 join@ink.test", "scp -P 2222 *.md ink.test:/", "ssh://ink.test:2222/"] {
        assert!(front.contains(said), "{said}");
    }
}

#[test]
fn a_drawing_sent_as_a_file_has_the_colours_of_the_page() {
    let site = built();
    let sheets = site.iter().filter(|(_, file)| file.media == Media::Css);
    let sheets: String = sheets.map(|(_, file)| str::from_utf8(&file.bytes).unwrap()).collect();
    for (name, text) in Sample::pictures() {
        let colours: Vec<&str> = text.split('"').filter(|value| value.starts_with('#')).collect();
        assert!(!colours.is_empty(), "{name} has no colour");
        for colour in colours {
            assert!(sheets.contains(colour), "{name} has {colour}, which no sheet has");
        }
    }
}
