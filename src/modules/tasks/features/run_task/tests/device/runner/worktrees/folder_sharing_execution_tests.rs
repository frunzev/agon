use std::fs;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use agon_modules::agents::AGENTS_FILE_NAME;
use agon_modules::projects::{AgentAccess, GitBranchPusher};
use agon_modules::tasks::{
    AgentRunExecutor, RunAssignment, RunExecutor, RunOutcome,
};
use tokio::runtime::Runtime;
use tokio::task::JoinHandle;
use tokio::time::timeout;

use crate::run_task::device::runner::step::fan_out_runs::queue_reviewers;
use crate::support::runner::fake_agent::{prepare_agent_folders, read_calls};
use crate::support::runner::fake_server::FakeServer;
use crate::support::runner::git_support::{create_bare_origin, repository_at};
use crate::support::runner::held_agents::{HOLD_AGENT, act_while_held};
use crate::support::runner::server_rules::CancellationRule;
use crate::support::runner::shared_tasks::SharedTask;
use crate::support::runner::silent_git_server::SilentGitServer;
use crate::support::runner::support::TestResult;

type SharedExecutor = Arc<AgentRunExecutor<FakeServer, GitBranchPusher>>;

const PATIENCE: Duration = Duration::from_secs(60);
const RUNNER_NUMBER: usize = 1;
const RULE_TITLE: &str = "Review calmly";

fn share_folder_between_steps() -> TestResult<(SharedTask, RunAssignment)> {
    let folders = prepare_agent_folders()?;
    let origin = create_bare_origin(folders.temporary.path(), "app", &[])?;
    let repository = repository_at(&origin, AgentAccess::ReadOnly);
    let instructions = [HOLD_AGENT.to_owned(), String::new()];
    let mut assignments = queue_reviewers(&instructions, vec![repository])?;
    let asking_step = assignments.pop().ok_or("the second step is missing")?;
    let assignment = assignments.pop().ok_or("the first step is missing")?;
    let task = SharedTask {
        folders,
        origin,
        assignment,
    };
    Ok((task, asking_step))
}

fn start_step(
    executor: &SharedExecutor,
    assignment: RunAssignment,
) -> JoinHandle<RunOutcome> {
    let executor = Arc::clone(executor);
    tokio::spawn(async move { executor.execute(assignment).await })
}

#[test]
fn a_silent_git_server_holds_up_no_other_step_of_the_folder() -> TestResult<()>
{
    let (task, asking_step) = share_folder_between_steps()?;
    let here = task.prepare_on(RUNNER_NUMBER)?;
    let agents_file = here.worktree.folder.join(AGENTS_FILE_NAME);
    let mut git_server = SilentGitServer::start()?;
    let is_stopped = Arc::new(AtomicBool::new(false));
    let rule = CancellationRule::OnceSet(Arc::clone(&is_stopped));
    let server = Arc::new(FakeServer::with_queue(Vec::new()).cancelling(rule));
    let configuration = task.configure_runner(RUNNER_NUMBER)?;
    let executor = Arc::new(AgentRunExecutor::new(
        server,
        GitBranchPusher,
        &configuration,
    )?);

    let steps = async {
        let working = start_step(&executor, task.assignment.clone());
        let asking_begins = async {
            git_server.become_origin_of(&here.worktree.folder)?;
            let asking = start_step(&executor, asking_step);
            git_server.accepted.recv().await;
            Ok((asking, fs::read_to_string(&agents_file)?))
        };
        let (asking, rules) =
            act_while_held(&task.folders, asking_begins).await?;
        let worked = working.await?;
        is_stopped.store(true, Ordering::Relaxed);
        Ok((worked, asking.await?, rules))
    };
    let in_time =
        Runtime::new()?.block_on(async { timeout(PATIENCE, steps).await });
    let endings: TestResult<(RunOutcome, RunOutcome, String)> = in_time?;
    let (worked, asked, rules) = endings?;

    assert_eq!(worked, RunOutcome::Finished);
    assert_eq!(asked, RunOutcome::Cancelled);
    assert!(rules.contains(RULE_TITLE), "{rules}");
    assert_eq!(read_calls(&task.folders)?.len(), 1);
    Ok(())
}
