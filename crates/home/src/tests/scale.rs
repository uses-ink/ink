use look::scale::pace;

use crate::sheet::Sheet;

#[test]
fn the_script_moves_at_the_pace_of_the_sheets() {
    let script = include_str!("../../art/pace.js");
    let says = |name: &str| {
        let line = script.lines().find_map(|line| line.strip_prefix(&format!("export const {name} = "))).unwrap();
        line.trim_end_matches(';').to_owned()
    };
    for (name, pace) in [("QUICK", pace::QUICK), ("CALM", pace::CALM)] {
        assert_eq!(says(name), (pace.num().thousandths() / 1000).to_string());
    }
    let bare = |text: &str| text.split_whitespace().collect::<String>();
    assert!(bare(&Sheet::text()).contains(&bare(&format!("--ease:{};", says("EASE").trim_matches('"')))));
}
