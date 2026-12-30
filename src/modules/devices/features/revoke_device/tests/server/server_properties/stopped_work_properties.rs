use agon_modules::agents::SkillImprovement;
use agon_modules::tasks::{
    ApprovalDecision, RunStatus, RunnerTarget, TASKS, TaskStart,
};
use axum::http::StatusCode;
use proptest::collection::vec;
use proptest::prelude::*;

use crate::support::server_properties::fixtures::{
    create_account, create_project, one_agent_task, save_task,
};
use crate::support::server_properties::helper_device::{
    HELPER_SEED, pair_helper,
};
use crate::support::server_properties::removal_fixtures::{
    revoke, revoke_device,
};
use crate::support::server_properties::run_requests::retry_run;
use crate::support::server_properties::saved_state::read_state;
use crate::support::server_properties::signature_check_fixtures::{
    create_sample_workflow, plan_workflow_task, sign_as, start_run,
};
use crate::support::server_properties::skill_improvement_fixtures::{
    decide, list_approvals, propose, start_with_skill, stored_skill,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const WORK_CASES: u32 = 6;
const MOST_TASKS: usize = 4;
const MOST_PROPOSALS: usize = 3;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(WORK_CASES))]

    #[test]
    fn test_revoke_device_property_exactly_its_own_runs_stop(
        origins in vec((any::<bool>(), any::<bool>()), 1..=MOST_TASKS),
    ) {
        let test = TestServer::start();
        let started = block_on(async {
            let account = create_account(&test).await;
            let helper = pair_helper(&test, &account).await;
            let project = create_project(&test, &account).await;
            let mut started = Vec::new();
            for (is_saved_by_helper, is_started_by_helper) in origins {
                let saver =
                    if is_saved_by_helper { &helper } else { &account };
                let starter =
                    if is_started_by_helper { &helper } else { &account };
                let task = one_agent_task(
                    project.id,
                    RunnerTarget::AnyFreeRunner,
                    None,
                );
                let runs_path = format!("{TASKS}/{}/runs", task.id.0);
                let task_id = task.id;
                save_task(&test, saver, task, TaskStart::Later).await;
                let status = start_run(&test, starter, &runs_path).await;
                assert_eq!(status, StatusCode::CREATED);
                started.push((
                    task_id,
                    is_saved_by_helper || is_started_by_helper,
                ));
            }
            revoke(&test, &account, HELPER_SEED).await;
            started
        });

        let state = read_state(&test);
        for (task_id, comes_from_helper) in started {
            for record in state.runs.values() {
                if record.run.task_id == task_id {
                    let is_stopped =
                        record.run.status == RunStatus::Cancelled;
                    prop_assert_eq!(is_stopped, comes_from_helper);
                }
            }
        }
    }

    #[test]
    fn test_revoke_device_property_work_it_signed_stops_for_good(
        is_signed_by_helper in any::<bool>(),
    ) {
        let test = TestServer::start();
        let (status, retried) = block_on(async {
            let account = create_account(&test).await;
            let helper = pair_helper(&test, &account).await;
            let signer = if is_signed_by_helper { &helper } else { &account };
            let workflow = create_sample_workflow(&test, &account).await;
            sign_as(&test, &signer.owner, &workflow).await;
            let runs_path =
                plan_workflow_task(&test, &account, workflow.id).await;
            let started = start_run(&test, &account, &runs_path).await;
            assert_eq!(started, StatusCode::CREATED);

            revoke(&test, &account, HELPER_SEED).await;

            let state = read_state(&test);
            let record = state.runs.values().next().expect("a run started");
            let retried = retry_run(&test, &account, &record.run).await;
            (record.run.status, retried)
        });

        prop_assert_eq!(status == RunStatus::Cancelled, is_signed_by_helper);
        prop_assert_eq!(retried.status, StatusCode::CONFLICT);
        prop_assert_eq!(
            String::from_utf8_lossy(&retried.body).contains("not signed"),
            is_signed_by_helper,
        );
    }

    #[test]
    fn test_revoke_device_property_its_skill_proposals_go_with_it(
        proposal_count in 1..=MOST_PROPOSALS,
        decision in prop_oneof![
            Just(ApprovalDecision::Approved),
            Just(ApprovalDecision::Denied),
        ],
    ) {
        let test = TestServer::start();
        let (approvals, statuses, is_unchanged) = block_on(async {
            let improvable =
                start_with_skill(&test, SkillImprovement::AskMe).await;
            let runner = &improvable.claimed.holder;
            for _proposal in 0..proposal_count {
                propose(&test, runner, &improvable).await;
            }
            let before = stored_skill(&test, &improvable).await;

            revoke_device(&test, &improvable.claimed.account, runner).await;

            let approvals = list_approvals(&test, &improvable).await;
            let mut statuses = Vec::new();
            for approval in &approvals {
                let decided =
                    decide(&test, &improvable, approval, decision).await;
                statuses.push(decided);
            }
            let after = stored_skill(&test, &improvable).await;
            (approvals, statuses, before == after)
        });

        prop_assert!(!approvals.is_empty());
        prop_assert!(approvals.iter().all(|approval| approval.is_withdrawn));
        prop_assert!(statuses.iter().all(|status| !status.is_success()));
        prop_assert!(is_unchanged);
    }
}
