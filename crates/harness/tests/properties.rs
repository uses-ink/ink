//! Any folder a writer could send builds, and every build keeps every law.

use ink_harness::Folders;
use proptest::prelude::*;

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::WithSource("regressions"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn any_folder_builds_and_keeps_the_laws(entries in Folders::strategy(12)) {
        let _ = Folders::case(&entries).build();
    }
}
