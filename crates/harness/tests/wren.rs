//! The site of wren, built whole: its report, its files and its pages, snapshotted.

use ink_harness::Case;

#[test]
fn the_site_of_wren_builds_whole() {
    let out = Case::fixture("wren").build();
    out.snapshot_report();
    out.snapshot_routes();
    out.snapshot_page("/");
    out.snapshot_page("/gear-ratios/");
    out.snapshot_text("/feed.xml");
}
