use std::net::TcpListener;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::support::error_description::describe;
use crate::support::git_origin::run_git;
use crate::support::requirements::approvals_world::APPROVED;
use crate::support::requirements::fleet_work::CLAIM_LIMIT;
use crate::support::requirements::task_agents::find_repository_folder;
use crate::support::requirements::task_window_world::TaskWindowWorld;
use crate::support::shown_approvals::decide_as_shown;
use crate::support::waiting::wait_for;

const ANY_LOCAL_PORT: &str = "127.0.0.1:0";

fn approve_push_without_answer(
    world: &mut TaskWindowWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    let git_server = TcpListener::bind(ANY_LOCAL_PORT).map_err(describe)?;
    git_server.set_nonblocking(true).map_err(describe)?;
    let server_address = git_server.local_addr().map_err(describe)?;
    let push_address = format!("http://{server_address}/app.git");
    let folder = world.agents.agent(&title)?.folder;
    let repository = folder.join(find_repository_folder(&folder)?);
    let choosing = ["config", "remote.origin.pushurl", &push_address];
    run_git(&repository, &choosing)?;
    run_git(&repository, &["config", "http.proxy", ""])?;

    let approval_id = world.agents.wait_for_approval_of(&title)?;
    let fleet = world.agents.fleet()?;
    decide_as_shown(|command| fleet.run(command), &approval_id, APPROVED)?;
    let (unanswered_push, _git_address) =
        wait_for(CLAIM_LIMIT, "the push", || Ok(git_server.accept().ok()))?;
    world.unanswered_push = Some(unanswered_push);
    Ok(())
}

fn stop_and_retry(
    world: &mut TaskWindowWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    let run_id = world.agents.run_id(&title)?;
    for command in ["cancel_run", "retry_run"] {
        let change = json!({ "command": command, "run_id": run_id });
        world.agents.fleet()?.run(&change)?;
    }
    Ok(())
}

pub const UNANSWERED_PUSH_STEPS: &[StepDefinition<TaskWindowWorld>] = &[
    StepDefinition {
        pattern: "the user approved it and the git server gives no answer",
        handler: approve_push_without_answer,
    },
    StepDefinition {
        pattern: "the user presses Stop and at once Retry during the push",
        handler: stop_and_retry,
    },
];
