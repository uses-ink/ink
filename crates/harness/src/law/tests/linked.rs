use super::*;

#[test]
fn a_file_served_that_nothing_shows_breaks_linked_and_so_does_one_that_vanishes_without_a_word() {
    let folder = |unlinked: &[&str]| {
        Folder {
            sent: vec!["cv.pdf".parse().unwrap()],
            unlinked: unlinked.iter().map(|name| (*name).to_owned()).collect(),
            ..Folder::default()
        }
        .at(["https://wren.uses.ink"])
    };
    let told = |fate: Option<Fate>, notes: Vec<model::Diagnostic>| {
        let mut report = Report::default();
        if let Some(fate) = fate {
            report.add("cv.pdf".parse::<model::Path>().unwrap(), fate, notes);
        }
        report
    };
    let linked = |artifacts: &Artifacts, report: &Report, unlinked: &[&str]| {
        Linked.breaches(&View::new(artifacts, report).of(Some(folder(unlinked)))).len()
    };
    let served = told(Some(Fate::Published(Kind::File, "/cv.pdf".parse().unwrap())), Vec::new());
    assert_eq!(linked(&site(""), &served, &[]), 1);
    assert_eq!(linked(&site(r#"<a href="/cv.pdf">cv</a>"#), &served, &[]), 0);
    assert_eq!(linked(&site(""), &served, &["cv.pdf"]), 0);
    for own in ["https://wren.uses.ink/cv.pdf", "//wren.uses.ink/cv.pdf"] {
        assert_eq!(linked(&site(&format!(r#"<a href="{own}">cv</a>"#)), &served, &[]), 0, "{own}");
    }
    assert_eq!(linked(&site(r#"<a href="https://elsewhere.org/cv.pdf">cv</a>"#), &served, &[]), 1, "of another host");
    assert_eq!(linked(&site(""), &told(None, Vec::new()), &[]), 1, "no line");
    assert_eq!(linked(&site(""), &told(Some(Fate::Unlinked), Vec::new()), &[]), 1, "no note");
    let noted = told(Some(Fate::Unlinked), vec![model::Problem::FileUnlinked.into()]);
    assert_eq!(linked(&site(""), &noted, &[]), 0);
}
