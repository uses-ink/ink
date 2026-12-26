use std::time::Duration;

use super::*;

#[test]
fn what_is_chosen_or_allowed_is_a_hint_and_what_stopped_working_a_warning() {
    let mark = "done".into();
    let chosen = [Found::Unconfined, Found::Unheld { lacks: "landlock".to_owned() }, Found::Never { mark }];
    for found in chosen {
        assert_eq!(found.verdict(), Verdict::Hint, "{found}");
        assert!(!found.verdict().fails(true), "{found}");
    }
    let stale = Found::Stale { ago: Duration::from_hours(100) };
    assert!(stale.verdict().fails(true) && !stale.verdict().fails(false));
}
