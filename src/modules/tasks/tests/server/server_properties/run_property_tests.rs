use proptest::prelude::*;

use crate::support::server_properties::fixtures::SEALED_DETAILS;
use crate::support::server_properties::run_fixtures::{
    numbered_log_events, post_events, start_claimed_run,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

proptest! {
    #![proptest_config(ProptestConfig::with_cases(6))]

    #[test]
    fn test_post_run_events_property_log_lines_keep_their_order(
        line_count in 0_usize..12,
    ) {
        let test = TestServer::start();
        let (updated_run, step_name) = block_on(async {
            let claimed = start_claimed_run(&test).await;
            let step_name = claimed.run.steps[0].name.clone();
            let events =
                numbered_log_events(test.now(), &step_name, line_count);
            let holder = &claimed.holder;
            let (_status, updated_run) =
                post_events(&test, holder, &claimed.run, events).await;
            (updated_run, step_name)
        });

        let updated_run = updated_run.expect("the runner may post log lines");
        prop_assert_eq!(updated_run.log.len(), line_count);
        for (position, line) in updated_run.log.iter().enumerate() {
            prop_assert_eq!(&line.step_name, &step_name);
            let expected_text = format!("{SEALED_DETAILS}{position}");
            prop_assert_eq!(&line.text, &expected_text);
        }
    }
}
