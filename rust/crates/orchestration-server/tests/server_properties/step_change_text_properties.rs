use orchestration_core::run::StepStatus;
use proptest::prelude::*;

use crate::deletion_fixtures::read_last_audit_event;
use crate::follow_up_fixtures::change_step_status;
use crate::run_fixtures::start_claimed_run;
use crate::test_client::{TestServer, block_on};

const CHANGE_CASES: u32 = 4;
const OPEN_STEP_TEXTS: [(StepStatus, &str); 4] = [
    (StepStatus::Waiting, "Queued"),
    (StepStatus::Running, "Started"),
    (StepStatus::WaitingForApproval, "Paused for approval"),
    (StepStatus::WaitingForPerson, "Asked a person in"),
];

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CHANGE_CASES))]

    #[test]
    fn test_describe_step_status_property_every_change_is_told_in_words(
        changes in Just(OPEN_STEP_TEXTS.to_vec()).prop_shuffle(),
    ) {
        let test = TestServer::start();
        let claimed = block_on(start_claimed_run(&test));
        let step_name = &claimed.run.steps[0].name;

        for (status, verb) in changes {
            block_on(change_step_status(&test, &claimed, status));

            let told =
                block_on(read_last_audit_event(&test, &claimed.account));
            let expected_start = format!("{verb} step {step_name} in ");
            prop_assert!(told.starts_with(&expected_start));
        }
    }
}
