use agon_modules::tasks::{RunStatus, StepStatus};
use agon_modules::workflows::{StepKind, Workflow};
use proptest::prelude::*;

use crate::server::server_properties::review_loop_workflow::review_loop_workflow;
use crate::support::server_properties::branching_fixtures::{
    branching_workflow, claim_and_finish, claim_step, find_step, read_run,
    start_branching_run,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const RUNNER_SLOTS: u32 = 16;
const OUTCOMES: [&str; 2] = ["approved", "changes"];

const REVIEW_STEP: (&str, StepKind) = ("review", StepKind::Agent);

fn review_workflow(round_limit: u32) -> Workflow {
    review_loop_workflow(REVIEW_STEP, round_limit)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(6))]

    #[test]
    fn test_post_run_events_property_a_fork_takes_only_the_matching_branch(
        chosen in 0_usize..2,
    ) {
        let test = TestServer::start();
        let workflow = branching_workflow(
            &[
                ("review", StepKind::Agent),
                ("ship", StepKind::Agent),
                ("fix", StepKind::Agent),
            ],
            &[(0, 1, Some("approved"), None), (0, 2, Some("changes"), None)],
        );
        let (taken, skipped) = if chosen == 0 {
            ("ship", "fix")
        } else {
            ("fix", "ship")
        };

        let run = block_on(async {
            let started =
                start_branching_run(&test, workflow, 1, RUNNER_SLOTS).await;
            let runner = &started.runners[0];
            let outcome = Some(OUTCOMES[chosen]);
            claim_and_finish(&test, runner, "review", outcome).await;
            claim_and_finish(&test, runner, taken, None).await;
            let leftover = claim_step(&test, runner).await;
            assert!(leftover.is_none());
            read_run(&test, &started.account, &started.run).await
        });

        prop_assert_eq!(find_step(&run, skipped).status, StepStatus::Skipped);
        prop_assert_eq!(find_step(&run, taken).status, StepStatus::Done);
        prop_assert_eq!(run.status, RunStatus::Done);
    }
}

#[test]
fn a_step_with_outcomes_cannot_finish_without_one() {
    let test = TestServer::start();

    let refused = block_on(async {
        let started =
            start_branching_run(&test, review_workflow(1), 1, RUNNER_SLOTS)
                .await;
        let runner = &started.runners[0];
        claim_and_finish(&test, runner, "draft", None).await;
        let review = claim_step(&test, runner).await.expect("review is ready");
        crate::support::server_properties::branching_fixtures::finish_claimed_step(
            &test, runner, &review, None,
        )
        .await
    });

    assert_eq!(refused.status, axum::http::StatusCode::UNPROCESSABLE_ENTITY);
    assert!(
        refused
            .error_message()
            .contains("one of the outcomes: approved, changes"),
        "{}",
        refused.error_message()
    );
}
