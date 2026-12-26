use model::Path;
use site::Tree;

/// Whether a text belongs to the page its folder is, which has no other pages in it:
/// <https://gohugo.io/content-management/page-bundles/#leaf-bundles>
pub fn holds(path: &Path, tree: &Tree) -> bool {
    let folders = std::iter::successors(path.parent(), Path::parent).filter(|folder| folder.depth() > 0);
    // The page itself, in any language.
    let own = path.stem().split('.').next() == Some("index");
    let page = |folder: Path| format!("{folder}/index.md").parse().is_ok_and(|page| tree.get(&page).is_some());
    folders.skip(usize::from(own)).any(page)
}
