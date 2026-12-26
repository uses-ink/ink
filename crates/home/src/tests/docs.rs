//! The tree of the docs.

use std::collections::BTreeSet;

use super::*;

/// The addresses of the groups of the docs, and of the pages in each, on a server with nobody to write to.
fn tree() -> Vec<(String, Vec<String>)> {
    let page = |group: &str, name: &str| (name != "report").then(|| format!("/docs/{group}/{name}/"));
    let group = |(group, names): &(&str, &[&str])| {
        (format!("/docs/{group}/"), names.iter().filter_map(|name| page(group, name)).collect())
    };
    Docs::TREE.iter().map(group).collect()
}

#[test]
fn every_page_of_the_docs_and_the_front_page_has_a_picture_for_links() {
    let site = built();
    let docs = tree().into_iter().flat_map(|(group, pages)| [group].into_iter().chain(pages));
    for route in docs.map(|route| route.parse().unwrap()).chain([Home::docs(), Route::home()]) {
        let card = each(&page(&site, &route), "meta[property='og:image']", "content").concat();
        let card: Route = card.strip_prefix("https://uses.ink").unwrap().parse().unwrap();
        assert_eq!(site.get(&card).unwrap().media, Media::Png, "{route}");
    }
}

#[test]
fn every_page_of_the_docs_has_its_place_in_them() {
    let (site, tree) = (built(), tree());
    let topics = |route: &Route| -> Vec<String> {
        each(&page(&site, route), "nav[aria-label='what is in here'] a", "href")
            .into_iter()
            .map(str::to_owned)
            .collect()
    };
    let top = |route: &Route, here: &str| {
        each(&page(&site, route), &format!("header nav a[aria-current={here}]"), "href").concat()
    };
    assert_eq!(top(&Home::docs(), "page"), "https://uses.ink/docs/");
    assert_eq!(each(&page(&site, &Route::home()), "header nav a", "aria-current"), [""; 0]);
    let groups: Vec<&String> = tree.iter().map(|(group, _)| group).collect();
    assert_eq!(topics(&Home::docs()).iter().collect::<Vec<_>>(), groups);
    let all: Vec<&String> = tree.iter().flat_map(|(_, pages)| pages).collect();
    for (group, pages) in &tree {
        assert_eq!(
            topics(&group.parse().unwrap()),
            *pages,
            "in the order they are read: a new page goes into `Docs::TREE`"
        );
        assert!((2..=5).contains(&pages.len()), "{group} has {} pages, which is no group", pages.len());
        for route in [group].into_iter().chain(pages) {
            let page = page(&site, &route.parse().unwrap());
            assert_eq!(each(&page, "nav[aria-label=docs] a[aria-current=page]", "href"), [route]);
            assert_eq!(top(&route.parse().unwrap(), "true"), "https://uses.ink/docs/", "{route}");
            // All of it is in the menu, and only the group one is in is open.
            let menu = each(&page, "nav[aria-label=docs] a", "href");
            let whole = tree.iter().flat_map(|(group, pages)| [group].into_iter().chain(pages));
            assert_eq!(menu, whole.collect::<Vec<_>>(), "{route}");
            let open = each(&page, "nav[aria-label=docs] details[open] a", "href");
            assert_eq!(open, [group].into_iter().chain(pages).collect::<Vec<_>>(), "{route}");
            if let Some(at) = all.iter().position(|page| *page == route) {
                let near = each(&page, "nav[aria-label='before and after'] a", "href");
                assert_eq!(near.len(), 2 - usize::from(at == 0) - usize::from(at + 1 == all.len()));
            }
        }
    }
}

#[test]
fn every_file_of_the_docs_is_in_the_tree() {
    let docs = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("words/docs");
    let within = |folder: &std::path::Path| std::fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().path());
    let (groups, pages): (Vec<_>, Vec<_>) = within(&docs).partition(|path| path.is_dir());
    assert_eq!(pages, [docs.join("_readme.md")], "a page that is in no group is on no page");
    let files: BTreeSet<_> = groups.iter().flat_map(|group| within(group)).collect();
    let known = Docs::TREE.iter().flat_map(|(group, names)| {
        let file = move |name: &str| format!("{group}/{name}.md");
        names.iter().map(move |name| file(name)).chain([file("_readme")])
    });
    assert_eq!(files, known.map(|file| docs.join(file)).collect());
}
