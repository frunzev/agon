use axum::http::StatusCode;
use orchestration_api::routes::RUNS;
use orchestration_api::work::RunEvent;
use orchestration_core::library::SkillImprovement;
use orchestration_core::run::Run;
use orchestration_server::requeue_abandoned_steps;
use proptest::option;
use proptest::prelude::*;

use crate::device_place_fixtures::{add_to_workspace, remove_from_workspace};
use crate::follow_up_fixtures::{agent_message, end_run, run_ending_strategy};
use crate::run_fixtures::{
    ClaimedRun, claim_by, post_events, run_path, start_claimed_run,
};
use crate::saved_state::read_state;
use crate::skill_improvement_fixtures::{
    ImprovableSkill, propose, start_with_skill,
};
use crate::test_client::{TestServer, block_on};

const LEFT_CASES: u32 = 8;

async fn take_holder_out(test: &TestServer, claimed: &ClaimedRun) {
    let account = &claimed.account;
    let workspace_id = account.workspace_id;
    let holder_id = claimed.holder.device_id();
    let removed =
        remove_from_workspace(test, account, workspace_id, &holder_id).await;
    assert_eq!(removed, StatusCode::NO_CONTENT);
}

async fn put_holder_back(test: &TestServer, claimed: &ClaimedRun) {
    let account = &claimed.account;
    let workspace_id = account.workspace_id;
    let holder_id = claimed.holder.device_id();
    let added =
        add_to_workspace(test, account, workspace_id, &holder_id).await;
    assert_eq!(added, StatusCode::OK);
}

async fn use_run(
    test: &TestServer,
    improvable: &ImprovableSkill,
) -> [StatusCode; 3] {
    let ClaimedRun { holder, run, .. } = &improvable.claimed;
    let shown = test.get(holder, &run_path(run)).await.status;
    let message = agent_message(test, 0);
    let events = vec![RunEvent::ChatAppended { message }];
    let (posted, _run) = post_events(test, holder, run, events).await;
    let proposed = propose(test, holder, improvable).await;
    [shown, posted, proposed]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(LEFT_CASES))]

    #[test]
    fn test_works_on_run_property_a_runner_out_of_the_workspace_has_no_run(
        ending in option::of(run_ending_strategy()),
    ) {
        let test = TestServer::start();
        let (refused, listed, before, after, allowed) = block_on(async {
            let improvable =
                start_with_skill(&test, SkillImprovement::Auto).await;
            let claimed = &improvable.claimed;
            if let Some(ending) = ending {
                end_run(&test, claimed, ending).await;
            }
            take_holder_out(&test, claimed).await;
            let before = read_state(&test);
            let refused = use_run(&test, &improvable).await;
            let listed: Vec<Run> =
                test.get(&claimed.holder, RUNS).await.json();
            let after = read_state(&test);
            put_holder_back(&test, claimed).await;
            let allowed = use_run(&test, &improvable).await;
            (refused, listed, before, after, allowed)
        });

        prop_assert_eq!(refused, [StatusCode::FORBIDDEN; 3]);
        prop_assert_eq!(listed, Vec::new());
        prop_assert_eq!(after, before);
        let accepted =
            [StatusCode::OK, StatusCode::OK, StatusCode::NO_CONTENT];
        prop_assert_eq!(allowed, accepted);
    }

    #[test]
    fn test_requeue_abandoned_steps_property_a_runner_taken_out_loses_its_step(
        is_added_back in any::<bool>(),
    ) {
        let test = TestServer::start();
        let (released_count, next_run_id, run_id) = block_on(async {
            let claimed = start_claimed_run(&test).await;
            take_holder_out(&test, &claimed).await;
            if is_added_back {
                put_holder_back(&test, &claimed).await;
            }
            let released_count =
                requeue_abandoned_steps(&test.server, test.now())
                    .expect("the requeue pass works");
            let next_run = claim_by(&test, &claimed.other).await;
            (released_count, next_run.map(|run| run.id), claimed.run.id)
        });

        if is_added_back {
            prop_assert_eq!((released_count, next_run_id), (0, None));
        } else {
            prop_assert_eq!((released_count, next_run_id), (1, Some(run_id)));
        }
    }
}
