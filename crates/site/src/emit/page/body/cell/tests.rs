use super::Cell;

#[test]
fn a_number_stays_with_its_unit() {
    for whole in ["16 KiB", "1,840 MiB/s", "4 tbsp", "\u{0663} \u{0643}\u{063a}", "2026-12-24"] {
        assert!(Cell::whole(whole), "{whole}");
    }
    for wraps in ["204", "9,804", "olive oil", "", "150 g of the brown ones"] {
        assert!(!Cell::whole(wraps), "{wraps}");
    }
}
