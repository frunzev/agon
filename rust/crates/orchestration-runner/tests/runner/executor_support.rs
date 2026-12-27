use std::sync::Arc;

use orchestration_api::work::{RunAssignment, RunEvent};
use orchestration_core::approval::ApprovalDecision;
use orchestration_core::run::StepStatus;
use orchestration_runner::agent_run_executor::AgentRunExecutor;
use orchestration_runner::branch_pusher::GitBranchPusher;
use orchestration_runner::run_executor::{RunExecutor, RunOutcome};
use orchestration_runner::runner_configuration::RunnerConfiguration;
use proptest::prelude::TestCaseError;
use tokio::runtime::Runtime;

use crate::fake_agent::{AgentFolders, local_configuration};
use crate::fake_server::FakeServer;
use crate::server_rules::{ApprovalAnswer, CancellationRule};
use crate::support::{TestResult, to_case_error};

pub const RUN_NUMBER: u128 = 0x9001;
pub const STEP_NAME: &str = "claude-code";

pub async fn execute_with_git_pusher(
    server: &Arc<FakeServer>,
    configuration: &RunnerConfiguration,
    assignment: RunAssignment,
) -> TestResult<RunOutcome> {
    let executor = AgentRunExecutor::new(
        Arc::clone(server),
        GitBranchPusher,
        configuration,
    )?;
    Ok(executor.execute(assignment).await)
}

pub async fn execute_in_folders(
    folders: &AgentFolders,
    assignment: &RunAssignment,
    server: &Arc<FakeServer>,
) -> TestResult<RunOutcome> {
    let configuration = local_configuration(folders, 1)?;
    execute_with_git_pusher(server, &configuration, assignment.clone()).await
}

pub fn finish_in_folders(
    folders: &AgentFolders,
    assignment: &RunAssignment,
    server: &Arc<FakeServer>,
) -> Result<RunOutcome, TestCaseError> {
    let runtime = Runtime::new().map_err(to_case_error)?;
    runtime
        .block_on(execute_in_folders(folders, assignment, server))
        .map_err(to_case_error)
}

pub async fn execute_and_read_events(
    server: &Arc<FakeServer>,
    configuration: &RunnerConfiguration,
    assignment: RunAssignment,
) -> TestResult<(RunOutcome, Vec<RunEvent>)> {
    let run_id = assignment.run.id;
    let outcome =
        execute_with_git_pusher(server, configuration, assignment).await?;
    Ok((outcome, server.events_of(run_id)))
}

pub fn server_answering(decision: ApprovalDecision) -> Arc<FakeServer> {
    let answer = ApprovalAnswer::Decide(decision);
    Arc::new(FakeServer::with_queue(Vec::new()).answering_approvals(answer))
}

pub fn server_cancelling_at_approval() -> Arc<FakeServer> {
    Arc::new(
        FakeServer::with_queue(Vec::new())
            .answering_approvals(ApprovalAnswer::NeverDecide)
            .cancelling(CancellationRule::WhenApprovalRequested),
    )
}

pub fn step_status_pairs(
    statuses: &[StepStatus],
) -> Vec<(String, StepStatus)> {
    let mut pairs = Vec::new();
    for status in statuses {
        pairs.push((STEP_NAME.to_string(), *status));
    }
    pairs
}
