use agon_shared::answering::{
    PathValue, ServerError, SignedRequest, parse_json_body,
};
use agon_shared::ids::{DeviceId, RunId};
use axum::extract::State;
use axum::http::StatusCode;
use chrono::{DateTime, Utc};
use subtle::ConstantTimeEq;
use uuid::Uuid;

use super::run_workspaces::is_in_run_workspace;
use super::runs::find_run;
use crate::devices::{RunRecord, SharedServer, StoredRunToken, StoredState};
use crate::projects::Project;
use crate::tasks::shared::{
    RepositoryAccessRequest, Run, digest_run_token, generate_run_token,
    is_run_finished, is_step_finished,
};

const REFUSED_TOKEN: &str = "the run token does not open this repository";

pub async fn check_repository_access(
    State(server): State<SharedServer>,
    PathValue(run_uuid): PathValue<Uuid>,
    request: SignedRequest,
) -> Result<StatusCode, ServerError> {
    request.caller.require_runner()?;
    let access: RepositoryAccessRequest = parse_json_body(&request.body)?;
    let runner_id = &request.caller.device_id;
    server.read(|state| {
        require_repository_access(state, RunId(run_uuid), runner_id, &access)
    })?;
    Ok(StatusCode::NO_CONTENT)
}

pub fn issue_run_token(
    record: &mut RunRecord,
    step_name: &str,
    project: Option<&Project>,
    claimed_at: DateTime<Utc>,
) -> Result<String, ServerError> {
    let mut repositories = Vec::new();
    for repository in project.iter().flat_map(|found| &found.repositories) {
        repositories.push(repository.address.clone());
    }
    let run_token = generate_run_token()?;
    let stored_token = StoredRunToken {
        digest: digest_run_token(&run_token),
        repositories,
        claimed_at,
    };
    record.run_tokens.insert(step_name.to_owned(), stored_token);
    Ok(run_token)
}

#[must_use]
pub fn find_work_start(
    record: &RunRecord,
    runner_id: &DeviceId,
) -> Option<DateTime<Utc>> {
    let held_steps = record.run.steps.iter().filter(|step| {
        step.runner.as_ref() == Some(runner_id)
            && !is_step_finished(step.status)
    });
    let beginnings = held_steps.flat_map(|step| {
        let token = record.run_tokens.get(&step.name);
        [token.map(|token| token.claimed_at), step.started_at]
    });
    beginnings.flatten().min()
}

pub fn withdraw_ended_tokens(record: &mut RunRecord) {
    let run = &record.run;
    record
        .run_tokens
        .retain(|step_name, _token| is_step_in_work(run, step_name));
}

fn is_step_in_work(run: &Run, step_name: &str) -> bool {
    let is_held = run.steps.iter().any(|step| {
        step.name == step_name
            && step.runner.is_some()
            && !is_step_finished(step.status)
    });
    is_held && !is_run_finished(run.status)
}

fn require_repository_access(
    state: &StoredState,
    run_id: RunId,
    runner_id: &DeviceId,
    access: &RepositoryAccessRequest,
) -> Result<(), ServerError> {
    let record = find_run(state, run_id)?;
    let step_name = &access.step_name;
    let is_held_by_caller = record.run.steps.iter().any(|step| {
        &step.name == step_name && step.runner.as_ref() == Some(runner_id)
    });
    let stored_token = record.run_tokens.get(step_name);
    let is_open = stored_token.is_some_and(|stored_token| {
        opens_repository(stored_token, access)
            && is_step_in_work(&record.run, step_name)
    });
    let is_in_workspace = is_in_run_workspace(state, record, runner_id);
    if !is_held_by_caller || !is_open || !is_in_workspace {
        return Err(ServerError::Forbidden(REFUSED_TOKEN));
    }
    Ok(())
}

fn opens_repository(
    stored_token: &StoredRunToken,
    access: &RepositoryAccessRequest,
) -> bool {
    let offered_digest = digest_run_token(&access.run_token);
    let is_same_token: bool = stored_token
        .digest
        .as_bytes()
        .ct_eq(offered_digest.as_bytes())
        .into();
    is_same_token
        && stored_token
            .repositories
            .contains(&access.repository_address)
}
