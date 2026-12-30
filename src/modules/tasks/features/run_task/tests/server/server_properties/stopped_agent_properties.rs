use agon_modules::tasks::{
    RUNNER_CLAIM, Run, RunEvent, StepInWork, StepStatus, TaskStart,
};
use agon_shared::encryption::DeviceIdentity;
use agon_shared::ids::{RunId, TaskId};
use axum::http::{Method, StatusCode};
use proptest::prelude::*;
use uuid::Uuid;

use crate::support::server_properties::claim_fixtures::{
    claim, claim_beside, create_account_with_runner, list_held_steps,
    queue_runs_for_runner,
};
use crate::support::server_properties::fixtures::{
    Account, create_project, save_task, workspace_task,
};
use crate::support::server_properties::follow_up_fixtures::send_person_message;
use crate::support::server_properties::run_fixtures::post_events;
use crate::support::server_properties::run_requests::{cancel_run, retry_run};
use crate::support::server_properties::test_client::{TestServer, block_on};
use crate::support::server_properties::workflow_fixtures::{
    create_signed_workflow, workflow_task, workflow_with_connections,
};

const STOPPED_CASES: u32 = 6;
const RUNNER_SLOTS: u32 = 8;
const MOST_AGENTS: usize = 3;
const OLDER_VERSION_REFUSAL: &str = concat!(
    "this computer runs an older version of the app, ",
    "so update it to get work again",
);

#[derive(Clone, Copy, Debug)]
enum NextStart {
    Retry,
    Message,
    NewRun,
}

fn next_start_strategy() -> impl Strategy<Value = NextStart> {
    prop_oneof![
        Just(NextStart::Retry),
        Just(NextStart::Message),
        Just(NextStart::NewRun),
    ]
}

struct WorkingAgents {
    account: Account,
    runner: DeviceIdentity,
    run: Run,
    steps_in_work: Vec<StepInWork>,
}

impl WorkingAgents {
    async fn start(test: &TestServer, agent_count: usize) -> Self {
        let (account, runner) =
            create_account_with_runner(test, RUNNER_SLOTS).await;
        let project = create_project(test, &account).await;
        let workflow = workflow_with_connections(agent_count, &[]);
        let workflow = create_signed_workflow(test, &account, workflow).await;
        let task = workflow_task(project.id, workflow.id);
        let saved = save_task(test, &account, task, TaskStart::Now).await;

        let mut agents = Self {
            account,
            runner,
            run: saved.run.expect("the task starts at once"),
            steps_in_work: Vec::new(),
        };
        for _position in 0..agent_count {
            agents.start_next_agent(test).await;
        }
        agents
    }

    async fn start_next_agent(&mut self, test: &TestServer) {
        let steps_in_work = &self.steps_in_work;
        let claimed = claim_beside(test, &self.runner, steps_in_work).await;
        let assignment = claimed.assignment.expect("each agent gets a step");
        let started = RunEvent::StepStatusChanged {
            step_name: assignment.step_name.clone(),
            status: StepStatus::Running,
        };
        let (status, _run) =
            post_events(test, &self.runner, &self.run, vec![started]).await;
        assert_eq!(status, StatusCode::OK);
        self.steps_in_work.push(assignment.step_in_work());
    }

    async fn stop_and_start_again(&self, test: &TestServer, next: NextStart) {
        let owner = &self.account.owner;
        let stopped = cancel_run(test, &self.account, &self.run).await;
        assert_eq!(stopped.status, StatusCode::OK, "{stopped:?}");

        match next {
            NextStart::Retry => {
                let retried = retry_run(test, &self.account, &self.run).await;
                assert_eq!(retried.status, StatusCode::OK, "{retried:?}");
            }
            NextStart::Message => {
                send_person_message(test, owner, &self.run, 0).await;
            }
            NextStart::NewRun => {
                let path = format!("/tasks/{}/runs", self.run.task_id.0);
                let started = test.post_empty(owner, &path).await;
                assert!(started.status.is_success(), "{started:?}");
            }
        }
    }

    async fn claim_task_beside(
        &self,
        test: &TestServer,
        steps_in_work: &[StepInWork],
    ) -> Option<TaskId> {
        let claimed = claim_beside(test, &self.runner, steps_in_work).await;
        claimed.assignment.map(|assignment| assignment.task.id)
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(STOPPED_CASES))]

    #[test]
    fn test_list_waiting_runs_property_a_task_waits_for_its_stopped_agents(
        agent_count in 1..=MOST_AGENTS,
        next in next_start_strategy(),
    ) {
        let test = TestServer::start();

        let (task_id, given_early, given_at_last) = block_on(async {
            let agents = WorkingAgents::start(&test, agent_count).await;
            agents.stop_and_start_again(&test, next).await;

            let mut given_early = Vec::new();
            let mut still_ending = agents.steps_in_work.clone();
            while !still_ending.is_empty() {
                let given =
                    agents.claim_task_beside(&test, &still_ending).await;
                given_early.extend(given);
                still_ending.pop();
            }
            let given_at_last = agents.claim_task_beside(&test, &[]).await;
            (agents.run.task_id, given_early, given_at_last)
        });

        prop_assert_eq!(given_early, Vec::new());
        prop_assert_eq!(given_at_last, Some(task_id));
    }

    #[test]
    fn test_list_waiting_runs_property_other_tasks_go_on_meanwhile(
        agent_count in 1..=MOST_AGENTS,
        next in next_start_strategy(),
        unknown_number in any::<u128>(),
    ) {
        let test = TestServer::start();

        let (tasks, given_tasks) = block_on(async {
            let agents = WorkingAgents::start(&test, agent_count).await;
            agents.stop_and_start_again(&test, next).await;
            let other_task = workspace_task(agents.account.workspace_id);
            let other_task_id = other_task.id;
            save_task(&test, &agents.account, other_task, TaskStart::Now)
                .await;

            let still_ending = &agents.steps_in_work;
            let given_meanwhile =
                agents.claim_task_beside(&test, still_ending).await;
            let unknown_step = StepInWork {
                run_id: RunId(Uuid::from_u128(unknown_number)),
                step_name: still_ending[0].step_name.clone(),
            };
            let mut steps_in_work = list_held_steps(&test, &agents.runner);
            steps_in_work.push(unknown_step);
            let given_beside_unknown =
                agents.claim_task_beside(&test, &steps_in_work).await;
            (
                [Some(other_task_id), Some(agents.run.task_id)],
                [given_meanwhile, given_beside_unknown],
            )
        });

        prop_assert_eq!(given_tasks, tasks);
    }

    #[test]
    fn test_claim_next_run_property_a_claim_without_its_steps_is_refused(
        unreadable_body in prop::collection::vec(any::<u8>(), 1..40),
        run_count in 1_usize..3,
    ) {
        let test = TestServer::start();

        let (without_steps, unreadable, claimed) = block_on(async {
            let (_account, runner) =
                queue_runs_for_runner(&test, RUNNER_SLOTS, run_count).await;

            let without_steps = test.post_empty(&runner, RUNNER_CLAIM).await;
            let sending = test.send_signed(
                &runner,
                Method::POST,
                RUNNER_CLAIM,
                unreadable_body,
            );
            let unreadable = sending.await;
            let mut claimed = 0;
            while claim(&test, &runner).await.assignment.is_some() {
                claimed += 1;
            }
            (without_steps, unreadable, claimed)
        });

        let refused = StatusCode::UNPROCESSABLE_ENTITY;
        prop_assert_eq!(without_steps.status, refused);
        prop_assert_eq!(without_steps.error_message(), OLDER_VERSION_REFUSAL);
        prop_assert_eq!(unreadable.status, refused);
        prop_assert_eq!(claimed, run_count);
    }
}
