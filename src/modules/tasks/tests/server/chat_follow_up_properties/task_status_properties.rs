use proptest::prelude::*;

use crate::server::chat_follow_up_properties::run_history_properties::{
    check_status_follows_latest_run, history_strategy, observe_history,
};

const STATUS_CASES: u32 = 6;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(STATUS_CASES))]

    #[test]
    fn test_sync_task_status_property_follows_the_latest_run_after_each_step(
        actions in history_strategy(),
    ) {
        let observed = observe_history(&actions);

        check_status_follows_latest_run(&observed)?;
    }
}
