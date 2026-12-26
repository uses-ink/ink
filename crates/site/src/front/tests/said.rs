use model::{Code, Problem};

use super::RULES;
use crate::front::{Day, Front, NoDay};

#[test]
fn a_draft_is_one_however_it_is_said() {
    let held = |text: &str| Front::split(&format!("---\n{text}\n---\n"), RULES).front.err();
    for text in [
        "draft: \"true\"",
        "draft: 1",
        "Draft: true",
        "DRAFT: maybe",
        "Draft:",
        "drafts: yes",
        "published: false",
        "published: no",
        "Published: \"false\"",
        "published: 0",
        "published: soon",
        "published: in May 2024",
        "published: 2024-05-06, still a draft",
        "published: May 40, 2024",
        "published:",
        "publish: false",
        "unpublished: true",
        "hidden: true",
        "status: draft",
        "visibility: private",
        "status: private",
        "draft\u{200b}: true",
        "Status: Draft",
    ] {
        let note = held(text).unwrap_or_else(|| panic!("{text} is a page"));
        assert_eq!((note.code(), note.line), (Code::FrontValue, Some(2)), "{text}");
        assert!(note.problem.to_string().ends_with("so the file is left out, in case it is one"), "{text}");
    }
    for text in [
        "Draft: false",
        "draft: 'no'",
        "draft: \"false\"",
        "cover:\n  hidden: true",
        "published: true",
        "published: yes",
        "published: 2024-05-06",
        "published: May 6, 2024",
        "published: May 6, 2024 10:00 AM",
        "published: 6 May 2024",
        "published: Mon, 06 May 2024 10:00:00 GMT",
        "published: 2024-05-06 10:00:00 +0200",
        "published: 2024-5-6",
        "published: 2024-05-06T10:00:00+0200",
        "visibility: public",
        "category: private",
        "published: 2024/05/06",
        "published: 31/05/2024",
        "published: 05/31/2024",
        "published: 31.05.2024",
        "craft: beer",
        "hidden: false",
        "status: done",
        "draft: false",
    ] {
        assert_eq!(held(text), None, "{text}");
    }
}

#[test]
fn a_day_is_read_as_other_programs_write_it() {
    for text in [
        "2024-05-06 10:00:00 +0200",
        "2024-05-06 23:30 -0500",
        "2024-05-06 10:00:00.123456 +02:00",
        "2024-05-06T10:00:00+0200",
        "2024-5-06 10:00:00",
        "2024/5/06 10:00:00",
        "May 6, 2024 10:00 AM",
        "6 May 2024",
        "Mon, 06 May 2024 10:00:00 GMT",
        "06.05.2024",
    ] {
        assert_eq!(text.parse(), Ok(Day(jiff::civil::date(2024, 5, 6))), "{text}");
    }
    for text in ["2024-05", "05/06/2024", "2024-05-061", "2024-05-06 or later", "May 40, 2024", "soon"] {
        assert_eq!(text.parse::<Day>(), Err(NoDay), "{text}");
    }
}

#[test]
fn a_page_that_is_only_hidden_is_told_why() {
    let note = Front::split("---\nhidden: true\n---\n", RULES).front.unwrap_err();
    let Problem::FrontValue(misfit) = note.problem else { panic!("{note:?}") };
    assert!(misfit.wanted.ends_with("ink has no page that is up and in no list"), "{misfit:?}");
}
