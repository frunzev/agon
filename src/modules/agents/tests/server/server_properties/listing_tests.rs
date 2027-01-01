use agon_modules::agents::Skill;
use agon_modules::devices::{DeviceRole, report_machine_outages};
use agon_modules::tasks::{
    ChatAuthor, ChatMessage, RUNNERS, RUNS, Run, RunEvent, Runner,
    RunnerTarget, TaskStart, is_run_finished,
};
use agon_modules::workspaces::{
    CreateWorkspaceRequest, WORKSPACES, Workspace, WorkspaceProofs,
};
use agon_shared::ids::{TaskId, WorkspaceId};
use axum::http::StatusCode;
use chrono::TimeDelta;
use proptest::collection::vec;
use proptest::prelude::*;
use uuid::Uuid;

use crate::support::server_properties::deletion_fixtures::cancel_run;
use crate::support::server_properties::fixtures::{
    Account, SEALED_DETAILS, WORKSPACE_NAME, create_account, create_project,
    heartbeat_with, identity_from_seed, one_agent_task, pair_device,
    save_task, sealed_key_for, send_heartbeat,
};
use crate::support::server_properties::run_fixtures::{
    numbered_log_events, post_events, run_path, start_claimed_run,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const LISTING_CASES: u32 = 6;
const MOST_EXTRA_RUNS: usize = 3;
const MOST_WORKSPACES: usize = 4;
const MOST_LOG_LINES: usize = 40;
const MOST_MESSAGES: usize = 10;
const FIRST_RUNNER_SEED: u8 = 60;
const RUNNER_PRESENCE_SECONDS: i64 = 60;
const MOST_SILENT_SECONDS: i64 = 200;
const RUN_START_SPACING: TimeDelta = TimeDelta::seconds(1);
const WORKSPACE_NAME_PATTERN: &str = "[a-z][a-z0-9-]{0,20}";

fn task_runs_path(task_id: TaskId) -> String {
    format!("/tasks/{}/runs", task_id.0)
}

async fn start_task_with_runs(
    test: &TestServer,
    account: &Account,
    task_id: TaskId,
    extra_runs: usize,
) {
    for _extra_run in 0..extra_runs {
        cancel_active_runs(test, account, task_id).await;
        test.clock.advance(RUN_START_SPACING);
        let response = test
            .post_empty(&account.owner, &task_runs_path(task_id))
            .await;
        assert_eq!(response.status, StatusCode::CREATED, "{response:?}");
    }
}

async fn cancel_active_runs(
    test: &TestServer,
    account: &Account,
    task_id: TaskId,
) {
    let response = test.get(&account.owner, &task_runs_path(task_id)).await;
    let runs: Vec<Run> = response.json();
    for run in &runs {
        if !is_run_finished(run.status) {
            cancel_run(test, account, run).await;
        }
    }
}

fn agent_message_events(
    test: &TestServer,
    message_count: usize,
) -> Vec<RunEvent> {
    let message = ChatMessage {
        at: test.now(),
        author: ChatAuthor::Agent,
        text: SEALED_DETAILS.to_owned(),
        is_error: false,
        waiting_to_send: false,
        choice: None,
        for_step: None,
        read_at: None,
        proof: None,
    };
    vec![RunEvent::ChatAppended { message }; message_count]
}

async fn save_started_task(test: &TestServer, account: &Account) -> TaskId {
    let project = create_project(test, account).await;
    let task = one_agent_task(project.id, RunnerTarget::AnyFreeRunner, None);
    let saved = save_task(test, account, task, TaskStart::Now).await;
    saved.task.id
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(LISTING_CASES))]

    #[test]
    fn test_list_task_runs_property_lists_only_its_runs_by_start_time(
        first_extra_runs in 0..=MOST_EXTRA_RUNS,
        second_extra_runs in 0..=MOST_EXTRA_RUNS,
    ) {
        let test = TestServer::start();
        let (first_task_id, listed_runs) = block_on(async {
            let account = create_account(&test).await;
            let first_task_id = save_started_task(&test, &account).await;
            let second_task_id = save_started_task(&test, &account).await;
            start_task_with_runs(
                &test,
                &account,
                first_task_id,
                first_extra_runs,
            )
            .await;
            start_task_with_runs(
                &test,
                &account,
                second_task_id,
                second_extra_runs,
            )
            .await;
            let response = test
                .get(&account.owner, &task_runs_path(first_task_id))
                .await;
            let listed_runs: Vec<Run> = response.json();
            (first_task_id, listed_runs)
        });

        prop_assert_eq!(listed_runs.len(), first_extra_runs + 1);
        let run_numbers = 1..;
        for (expected_number, run) in run_numbers.zip(&listed_runs) {
            prop_assert_eq!(run.task_id, first_task_id);
            prop_assert_eq!(run.number, expected_number);
        }
    }

    #[test]
    fn test_list_runs_property_log_and_chat_never_make_the_list_longer(
        line_count in 1..=MOST_LOG_LINES,
        message_count in 1..=MOST_MESSAGES,
    ) {
        let test = TestServer::start();
        let (short_list, long_list, shown) = block_on(async {
            let claimed = start_claimed_run(&test).await;
            let owner = &claimed.account.owner;
            let run = &claimed.run;
            let short_list = test.get(owner, RUNS).await.body;

            let step_name = &run.steps[0].name;
            let mut events =
                numbered_log_events(test.now(), step_name, line_count);
            events.extend(agent_message_events(&test, message_count));
            post_events(&test, &claimed.holder, run, events).await;
            let long_list = test.get(owner, RUNS).await.body;
            let shown: Run = test.get(owner, &run_path(run)).await.json();
            (short_list, long_list, shown)
        });

        prop_assert_eq!(long_list, short_list);
        prop_assert_eq!(shown.log.len(), line_count);
        prop_assert_eq!(shown.chat.len(), message_count);
    }

    #[test]
    fn test_list_runners_property_online_only_while_heartbeats_are_recent(
        silent_seconds in 0..=MOST_SILENT_SECONDS,
    ) {
        let test = TestServer::start();
        let listed_runners = block_on(async {
            let account = create_account(&test).await;
            let runner = identity_from_seed(FIRST_RUNNER_SEED);
            pair_device(&test, &account, &runner, "runner", DeviceRole::Runner)
                .await;
            send_heartbeat(&test, &runner, &heartbeat_with(&["mac"], 2, 0))
                .await;
            let heard_at = test.now();
            test.clock.advance(TimeDelta::seconds(silent_seconds));
            report_machine_outages(&test.server, heard_at)
                .expect("the outages are reported");
            let listed_runners: Vec<Runner> =
                test.get(&account.owner, RUNNERS).await.json();
            listed_runners
        });

        let expected_online = silent_seconds <= RUNNER_PRESENCE_SECONDS;
        prop_assert_eq!(listed_runners.len(), 1);
        prop_assert_eq!(listed_runners[0].online, expected_online);
    }

    #[test]
    fn test_list_workspaces_property_lists_every_created_workspace(
        names in vec(WORKSPACE_NAME_PATTERN, 0..=MOST_WORKSPACES),
    ) {
        let test = TestServer::start();
        let (account_workspace_id, created_ids, listed) = block_on(async {
            let account = create_account(&test).await;
            let mut created_ids = Vec::new();
            for name in &names {
                let workspace_id = WorkspaceId(Uuid::new_v4());
                let request = CreateWorkspaceRequest {
                    name: name.clone(),
                    sealed_workspace_key: sealed_key_for(workspace_id),
                    shared_skills: Vec::<Skill>::new(), proofs: WorkspaceProofs::default(), };
                let response =
                    test.post(&account.owner, WORKSPACES, &request).await;
                assert_eq!(response.status, StatusCode::CREATED);
                created_ids.push(workspace_id);
            }
            let listed: Vec<Workspace> =
                test.get(&account.owner, WORKSPACES).await.json();
            (account.workspace_id, created_ids, listed)
        });

        prop_assert_eq!(listed.len(), names.len() + 1);
        let account_workspace = listed
            .iter()
            .find(|workspace| workspace.id == account_workspace_id);
        prop_assert_eq!(
            account_workspace.map(|workspace| workspace.name.as_str()),
            Some(WORKSPACE_NAME)
        );
        for (created_id, name) in created_ids.iter().zip(&names) {
            let listed_workspace = listed
                .iter()
                .find(|workspace| workspace.id == *created_id);
            prop_assert_eq!(
                listed_workspace.map(|workspace| &workspace.name),
                Some(name)
            );
        }
    }
}
