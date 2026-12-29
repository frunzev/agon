use axum::Json;
use axum::extract::State;
use orchestration_api::updates::ChangeTopic;
use orchestration_api::work::{ClaimRequest, ClaimResponse, RunAssignment};
use orchestration_core::agent_place::can_take_place;
use orchestration_core::device::Runner;
use orchestration_core::identifiers::{DeviceId, RunId, WorkspaceId};
use orchestration_core::library::{Rule, Skill};
use orchestration_core::local_folders::find_folder_device;
use orchestration_core::run_routing::is_step_claimable;
use orchestration_core::runner_matching::choose_runner;
use orchestration_core::scope_rules::applies_to;
use orchestration_core::task::{Task, TaskPlace};
use orchestration_core::workspace::{Project, Repository};

use crate::authentication::SignedRequest;
use crate::change::Change;
use crate::device_registration::name_device;
use crate::error::ServerError;
use crate::extractors::parse_json_body;
use crate::lost_steps::{WorkReport, requeue_steps_missing_in};
use crate::memberships::is_workspace_member;
use crate::run_starts::{
    describe_run, describe_run_detail, find_run_workflow,
};
use crate::run_tokens::issue_run_token;
use crate::runners::{PresenceWatch, present_runners};
use crate::runs::find_run;
use crate::server::SharedServer;
use crate::step_sessions::show_own_session;
use crate::step_targets::{leave_lost_runner, target_for_step};
use crate::stored_state::StoredState;
use crate::subscription_rules::{
    find_step_subscription, keep_runners_with_subscription,
};
use crate::task_places::{find_task_project, find_task_workspace};
use crate::waiting_runs::list_waiting_runs;
use crate::workspace_approvals::find_workspace_approval_policy;
use crate::workspace_protected_files::find_workspace_protected_files;

const OLDER_VERSION_REFUSAL: &str = concat!(
    "this computer runs an older version of the app, ",
    "so update it to get work again",
);

pub async fn claim_next_run(
    State(server): State<SharedServer>,
    request: SignedRequest,
) -> Result<Json<ClaimResponse>, ServerError> {
    request.caller.require_runner()?;
    let claim_request = read_claim_request(&request.body)?;
    let claim = WorkReport {
        runner_id: &request.caller.device_id,
        signed_at: request.signed_at,
        steps_in_work: &claim_request.steps_in_work,
    };
    requeue_steps_missing_in(&server, claim)?;

    server.note_working_runner(claim.runner_id)?;
    let working_runners = server.working_runners()?;
    let presence_timeout = server.settings().timings.runner_presence_timeout;
    let response = server.apply(claim.runner_id, |state, now| {
        let watch = PresenceWatch {
            presence: &working_runners,
            now,
            presence_timeout,
        };
        give_next_step(state, &watch, claim)
    })?;
    Ok(Json(response))
}

fn read_claim_request(body: &[u8]) -> Result<ClaimRequest, ServerError> {
    if body.is_empty() {
        return Err(ServerError::Invalid(OLDER_VERSION_REFUSAL.to_owned()));
    }
    parse_json_body(body)
}

fn give_next_step(
    state: &mut StoredState,
    watch: &PresenceWatch<'_>,
    claim: WorkReport<'_>,
) -> Result<Change<ClaimResponse>, ServerError> {
    let runner_id = claim.runner_id;
    let mut runners = present_runners(state, watch);
    let work_count = u32::try_from(claim.steps_in_work.len());
    let work_count = work_count.unwrap_or(u32::MAX);
    for runner in &mut runners {
        if runner.device_id == *runner_id {
            runner.slots_busy = runner.slots_busy.max(work_count);
        }
    }
    for run_id in list_waiting_runs(state, runner_id, claim.steps_in_work) {
        let step_name =
            find_claimable_step(state, run_id, &runners, runner_id);
        if let Some(step_name) = step_name {
            let assignment = assign_step(state, run_id, &step_name, claim)?;
            let event_text = format!(
                "Gave step {step_name} of {} to {}",
                describe_run(state, &assignment.run),
                name_device(state, runner_id)
            );
            let detail = describe_run_detail(state, &assignment.run);
            let response = ClaimResponse {
                assignment: Some(assignment),
            };
            let topic = ChangeTopic::Run { run_id };
            return Ok(Change::recorded_with_detail(
                response, topic, event_text, detail,
            ));
        }
    }
    Ok(Change::unchanged(ClaimResponse { assignment: None }))
}

fn find_claimable_step(
    state: &StoredState,
    run_id: RunId,
    runners: &[Runner],
    runner_id: &DeviceId,
) -> Option<String> {
    let record = state.runs.get(&run_id)?;
    let task = state.tasks.get(&record.run.task_id)?;
    let workspace_id = find_task_workspace(state, task).ok()?;
    let project = find_task_project(state, task).ok()?;
    let repositories: &[Repository] = match project {
        Some(project) => &project.repositories,
        None => &[],
    };
    let workflow = find_run_workflow(state, record);
    let is_chat = matches!(task.place, TaskPlace::InWorkspace { .. });
    let eligible_runners =
        eligible_runners(state, runners, task, workspace_id, repositories);

    for step in &record.run.steps {
        if !is_step_claimable(&record.run, step, workflow) {
            continue;
        }
        let target = target_for_step(record, step, task, workflow);
        let target = leave_lost_runner(record, step, target, runners);
        let subscription = find_step_subscription(task, workflow, step);
        let able_runners =
            keep_runners_with_subscription(&eligible_runners, subscription);
        let mut chosen_runner = choose_runner(&target, &able_runners);
        if chosen_runner.is_none() && is_chat {
            chosen_runner = choose_runner(&target, &free_slots(able_runners));
        }
        if chosen_runner.as_ref() == Some(runner_id) {
            return Some(step.name.clone());
        }
    }
    None
}

// The user can always talk to Agon, also while tasks fill every slot.
fn free_slots(mut runners: Vec<Runner>) -> Vec<Runner> {
    for runner in &mut runners {
        runner.slots_busy = 0;
    }
    runners
}

fn eligible_runners(
    state: &StoredState,
    runners: &[Runner],
    task: &Task,
    workspace_id: WorkspaceId,
    repositories: &[Repository],
) -> Vec<Runner> {
    let Ok(folder_device) = find_folder_device(repositories) else {
        return Vec::new();
    };
    let mut eligible = Vec::new();
    for runner in runners {
        let runner_id = &runner.device_id;
        let is_member = is_workspace_member(state, runner_id, workspace_id);
        let holds_folders = folder_device
            .as_ref()
            .is_none_or(|folder_device_id| folder_device_id == runner_id);
        let offers_place = can_take_place(&runner.offers, task.agent_place);
        if is_member && holds_folders && offers_place {
            eligible.push(runner.clone());
        }
    }
    eligible
}

fn assign_step(
    state: &mut StoredState,
    run_id: RunId,
    step_name: &str,
    claim: WorkReport<'_>,
) -> Result<RunAssignment, ServerError> {
    let project = find_run_project(state, run_id)?.cloned();
    let record = state
        .runs
        .get_mut(&run_id)
        .ok_or(ServerError::NotFound("the run"))?;
    for step in &mut record.run.steps {
        if step.name == step_name {
            step.runner = Some(claim.runner_id.clone());
        }
    }
    record.pinned_steps.remove(step_name);
    let claimed_at = claim.signed_at;
    let run_token =
        issue_run_token(record, step_name, project.as_ref(), claimed_at)?;
    if let Some(runner) = state.runners.get_mut(claim.runner_id) {
        let busy_with_this_step = runner.slots_busy.saturating_add(1);
        runner.slots_busy = busy_with_this_step.min(runner.slots_total);
    }
    let assignment = build_assignment(state, run_id, step_name)?;
    Ok(RunAssignment {
        run_token: Some(run_token),
        ..assignment
    })
}

pub fn find_run_project(
    state: &StoredState,
    run_id: RunId,
) -> Result<Option<&Project>, ServerError> {
    let record = find_run(state, run_id)?;
    let task = state
        .tasks
        .get(&record.run.task_id)
        .ok_or(ServerError::NotFound("the task"))?;
    find_task_project(state, task)
}

fn build_assignment(
    state: &StoredState,
    run_id: RunId,
    step_name: &str,
) -> Result<RunAssignment, ServerError> {
    let record = find_run(state, run_id)?;
    let run = show_own_session(record, step_name);
    let task = state
        .tasks
        .get(&run.task_id)
        .ok_or(ServerError::NotFound("the task"))?;
    let workspace_id = find_task_workspace(state, task)?;
    let project = find_task_project(state, task)?;
    let (skills, rules) = match project {
        Some(project) => list_project_library(state, project),
        None => (Vec::new(), Vec::new()),
    };
    Ok(RunAssignment {
        step_name: step_name.to_owned(),
        workflow: find_run_workflow(state, record).cloned(),
        task: task.clone(),
        workspace_id,
        workspace_approval_policy: find_workspace_approval_policy(
            state,
            workspace_id,
        )?,
        project: project.cloned(),
        skills,
        rules,
        run,
        follow_up: record.follow_ups.get(step_name).copied(),
        protected_files: find_workspace_protected_files(state, workspace_id)?,
        unfinished_work: record
            .unfinished_work
            .get(step_name)
            .cloned()
            .unwrap_or_default(),
        run_token: None,
    })
}

fn list_project_library(
    state: &StoredState,
    project: &Project,
) -> (Vec<Skill>, Vec<Rule>) {
    let workspace_id = project.workspace_id;
    let project_id = project.id;
    let skills = state
        .skills
        .values()
        .filter(|skill| applies_to(&skill.scope, workspace_id, project_id))
        .cloned()
        .collect();
    let rules = state
        .rules
        .values()
        .filter(|rule| applies_to(&rule.scope, workspace_id, project_id))
        .cloned()
        .collect();
    (skills, rules)
}
