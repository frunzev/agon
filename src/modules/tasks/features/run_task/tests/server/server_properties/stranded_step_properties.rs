use agon_modules::devices::DeviceRole;
use agon_modules::tasks::{
    Run, RunStatus, RunnerTarget, Schedule, TaskStart, fail_stranded_steps,
    requeue_abandoned_steps, start_due_jobs,
};
use agon_shared::answering::ServerError;
use agon_shared::encryption::DeviceIdentity;
use axum::http::StatusCode;
use chrono::TimeDelta;
use proptest::option;
use proptest::prelude::*;
use proptest::sample::select;

use crate::run_task::server::server_properties::step_claim_tests::finish_step;
use crate::support::server_properties::claim_fixtures::{claim, pair_runners};
use crate::support::server_properties::device_place_fixtures::{
    remove_from_workspace, save_project,
};
use crate::support::server_properties::device_role_fixtures::{
    change_role, read_state,
};
use crate::support::server_properties::fixtures::{
    Account, create_account, create_project, one_agent_task, sample_project,
    save_task,
};
use crate::support::server_properties::local_folder_tests::folder_repository;
use crate::support::server_properties::requeue_fixtures::revoke_runner;
use crate::support::server_properties::test_client::{TestServer, block_on};
use crate::support::server_properties::workflow_fixtures::{
    chain_workflow, create_signed_workflow, workflow_task,
};

const STRANDED_CASES: u32 = 16;
const RUNNER_COUNT: u8 = 2;
const RUNNER_SLOTS: u32 = 4;
const FOLDER_PATH: &str = "/projects/app";
const JOB_PAUSE: TimeDelta = TimeDelta::hours(1);
const MOST_EARLIER_STEPS: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Need {
    AnyComputer,
    OneComputer,
    LocalFolder,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Leaving {
    Stays,
    IsRemoved,
    LeavesTheWorkspace,
    BecomesAClient,
}

const NEEDS: [Need; 3] =
    [Need::AnyComputer, Need::OneComputer, Need::LocalFolder];
const LEAVINGS: [Leaving; 4] = [
    Leaving::Stays,
    Leaving::IsRemoved,
    Leaving::LeavesTheWorkspace,
    Leaving::BecomesAClient,
];

#[derive(Debug)]
struct JobDesk {
    account: Account,
    computer: DeviceIdentity,
}

fn only_on(computer: &DeviceIdentity) -> RunnerTarget {
    RunnerTarget::SpecificRunner {
        device_id: computer.device_id(),
    }
}

async fn prepare_job(test: &TestServer, need: Need) -> JobDesk {
    let account = create_account(test).await;
    let mut runners =
        pair_runners(test, &account, RUNNER_COUNT, RUNNER_SLOTS).await;
    let computer = runners.remove(0);

    let mut project = sample_project(account.workspace_id);
    if need == Need::LocalFolder {
        let folder = folder_repository(&computer.device_id(), FOLDER_PATH);
        project.repositories.push(folder);
    }
    let saved = save_project(test, &account, &project).await;
    assert_eq!(saved, StatusCode::OK);

    let runs_on = if need == Need::OneComputer {
        only_on(&computer)
    } else {
        RunnerTarget::AnyFreeRunner
    };
    let schedule = Schedule::Hour { minute: 0 };
    let job = one_agent_task(project.id, runs_on, Some(schedule));
    save_task(test, &account, job, TaskStart::Later).await;
    JobDesk { account, computer }
}

async fn start_folder_task(
    test: &TestServer,
    folder_holder: usize,
    chosen_runner: Option<usize>,
) -> Vec<DeviceIdentity> {
    let account = create_account(test).await;
    let runners =
        pair_runners(test, &account, RUNNER_COUNT, RUNNER_SLOTS).await;
    let holder_id = runners[folder_holder].device_id();
    let mut project = sample_project(account.workspace_id);
    project
        .repositories
        .push(folder_repository(&holder_id, FOLDER_PATH));
    let saved = save_project(test, &account, &project).await;
    assert_eq!(saved, StatusCode::OK);

    let runs_on = chosen_runner
        .map_or(RunnerTarget::AnyFreeRunner, |position| {
            only_on(&runners[position])
        });
    let task = one_agent_task(project.id, runs_on, None);
    save_task(test, &account, task, TaskStart::Now).await;
    runners
}

async fn leave(test: &TestServer, desk: &JobDesk, leaving: Leaving) {
    let JobDesk { account, computer } = desk;
    let computer_id = computer.device_id();
    let status = match leaving {
        Leaving::Stays => StatusCode::OK,
        Leaving::IsRemoved => revoke_runner(test, account, computer).await,
        Leaving::LeavesTheWorkspace => {
            let workspace_id = account.workspace_id;
            remove_from_workspace(test, account, workspace_id, &computer_id)
                .await
        }
        Leaving::BecomesAClient => {
            let role = DeviceRole::Client;
            change_role(test, &account.owner, &computer_id, role)
                .await
                .status
        }
    };
    assert!(status.is_success(), "{leaving:?}: {status}");
}

fn look_after_steps(test: &TestServer) -> Result<Run, ServerError> {
    requeue_abandoned_steps(&test.server, test.now())?;
    fail_stranded_steps(&test.server)?;
    let state = read_state(test);
    let record = state.runs.values().next();
    Ok(record.expect("the task has a run").run.clone())
}

fn name_computer(test: &TestServer, computer: &DeviceIdentity) -> String {
    let state = read_state(test);
    state.devices[&computer.device_id()].name.clone()
}

async fn prepare_last_step_on(
    test: &TestServer,
    earlier_step_count: usize,
) -> (Account, Vec<DeviceIdentity>) {
    let account = create_account(test).await;
    let project = create_project(test, &account).await;
    let runners =
        pair_runners(test, &account, RUNNER_COUNT, RUNNER_SLOTS).await;

    let mut workflow = chain_workflow(earlier_step_count + 1);
    workflow.agents[earlier_step_count].runs_on = only_on(&runners[0]);
    let signed = create_signed_workflow(test, &account, workflow).await;
    let task = workflow_task(project.id, signed.id);
    save_task(test, &account, task, TaskStart::Now).await;
    (account, runners)
}

async fn finish_next_step(test: &TestServer, runner: &DeviceIdentity) {
    let assignment = claim(test, runner).await.assignment;
    let assignment = assignment.expect("the next step is given out");
    finish_step(test, runner, &assignment).await;
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(STRANDED_CASES))]

    #[test]
    fn test_fail_stranded_steps_property_only_work_of_a_gone_computer_fails(
        need in select(NEEDS.to_vec()),
        leaving in select(LEAVINGS.to_vec()),
        is_taken in any::<bool>(),
    ) {
        prop_assume!(!is_taken || leaving != Leaving::BecomesAClient);
        let test = TestServer::start();
        let desk = block_on(prepare_job(&test, need));
        let computer_name = name_computer(&test, &desk.computer);
        test.clock.advance(JOB_PAUSE);
        start_due_jobs(&test.server)?;
        if is_taken {
            let taken = block_on(claim(&test, &desk.computer));
            prop_assert!(taken.assignment.is_some());
        }

        block_on(leave(&test, &desk, leaving));
        let run = look_after_steps(&test)?;

        let is_stranded =
            need != Need::AnyComputer && leaving != Leaving::Stays;
        prop_assert_eq!(run.status == RunStatus::Failed, is_stranded);
        let names_the_computer = run
            .failure
            .is_some_and(|failure| failure.reason.contains(&computer_name));
        prop_assert_eq!(names_the_computer, is_stranded);

        test.clock.advance(JOB_PAUSE);
        let started_runs = start_due_jobs(&test.server)?;
        prop_assert_eq!(started_runs.len(), usize::from(is_stranded));
    }

    #[test]
    fn test_fail_stranded_steps_property_work_far_from_its_folder_fails(
        folder_holder in 0..usize::from(RUNNER_COUNT),
        chosen_runner in option::of(0..usize::from(RUNNER_COUNT)),
    ) {
        let test = TestServer::start();
        let runners = block_on(start_folder_task(
            &test, folder_holder, chosen_runner,
        ));

        let run = look_after_steps(&test)?;

        let is_far =
            chosen_runner.is_some_and(|chosen| chosen != folder_holder);
        prop_assert_eq!(run.status == RunStatus::Failed, is_far);
        let reason = run.failure.map(|failure| failure.reason);
        for runner in &runners {
            let runner_name = name_computer(&test, runner);
            let is_named = reason
                .as_ref()
                .is_some_and(|reason| reason.contains(&runner_name));
            prop_assert_eq!(is_named, is_far);
        }
        let taken = block_on(claim(&test, &runners[folder_holder]));
        prop_assert_eq!(taken.assignment.is_some(), !is_far);
    }

    #[test]
    fn test_find_stranded_step_property_a_step_fails_only_at_its_turn(
        earlier_step_count in 0..=MOST_EARLIER_STEPS,
    ) {
        let test = TestServer::start();
        let (account, runners) =
            block_on(prepare_last_step_on(&test, earlier_step_count));
        let revoked = block_on(revoke_runner(&test, &account, &runners[0]));
        prop_assert_eq!(revoked, StatusCode::OK);

        for _step in 0..earlier_step_count {
            let run = look_after_steps(&test)?;
            prop_assert_eq!(run.failure, None);
            block_on(finish_next_step(&test, &runners[1]));
        }
        let run = look_after_steps(&test)?;

        let failed_step = run.failure.map(|failure| failure.step_name);
        let last_step = run.steps.last().map(|step| step.name.clone());
        prop_assert_eq!(failed_step, last_step);
    }
}
