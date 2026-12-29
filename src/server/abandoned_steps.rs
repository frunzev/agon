use agon_modules::workspaces::is_workspace_member;
use agon_shared::answering::ServerError;
use agon_shared::changes::Change;
use agon_shared::ids::{DeviceId, RunId};
use chrono::{DateTime, Utc};
use orchestration_core::device::{DeviceRole, RunnerTarget};
use orchestration_core::run::RunStep;
use orchestration_core::run_lifecycle::{is_run_finished, is_step_finished};

use crate::machine_outages::OutageWatch;
use crate::run_starts::find_run_workflow;
use crate::run_workspaces::find_run_workspace;
use crate::server::Server;
use crate::step_release::release_steps;
use crate::step_targets::target_for_step;
use crate::stored_state::{RunRecord, StoredState};

pub fn requeue_abandoned_steps(
    server: &Server,
    watching_since: DateTime<Utc>,
) -> Result<usize, ServerError> {
    let watch = watch_step_holders(server, watching_since)?;
    let abandoned_runs =
        server.read(|state| Ok(find_abandoned_runs(state, &watch)))?;

    let scheduler_id = server.device_id();
    let mut released_count = 0;
    for run_id in abandoned_runs {
        released_count += server.apply(&scheduler_id, |state, _now| {
            release_abandoned_steps(state, run_id, &watch)
        })?;
    }
    Ok(released_count)
}

fn watch_step_holders(
    server: &Server,
    watching_since: DateTime<Utc>,
) -> Result<OutageWatch, ServerError> {
    let runner_watch = OutageWatch {
        presence: server.working_runners()?,
        watching_since,
        now: server.now(),
        silence_limit: server.settings().timings.abandoned_step_timeout,
    };
    if runner_watch.hears_anyone() {
        return Ok(runner_watch);
    }
    Ok(OutageWatch {
        presence: server.presence_snapshot()?,
        ..runner_watch
    })
}

fn find_abandoned_runs(
    state: &StoredState,
    watch: &OutageWatch,
) -> Vec<RunId> {
    let mut abandoned_runs = Vec::new();
    for (run_id, record) in &state.runs {
        let abandoned_steps = find_abandoned_steps(state, record, watch);
        if !abandoned_steps.is_empty() {
            abandoned_runs.push(*run_id);
        }
    }
    abandoned_runs
}

fn find_abandoned_steps(
    state: &StoredState,
    record: &RunRecord,
    watch: &OutageWatch,
) -> Vec<String> {
    let mut step_names = Vec::new();
    if is_run_finished(record.run.status) {
        return step_names;
    }
    for step in &record.run.steps {
        if is_abandoned_step(state, record, step, watch) {
            step_names.push(step.name.clone());
        }
    }
    step_names
}

fn is_abandoned_step(
    state: &StoredState,
    record: &RunRecord,
    step: &RunStep,
    watch: &OutageWatch,
) -> bool {
    if is_step_finished(step.status) {
        return false;
    }
    if let Some(holder) = &step.runner {
        let fails_instead = runs_no_tasks(state, holder)
            && is_pinned_to(state, record, step, holder);
        let is_abandoned =
            !fails_instead && has_abandoned(state, holder, watch);
        return is_abandoned || has_left_run(state, record, holder);
    }
    let Some(pinned_runner) = record.pinned_steps.get(&step.name) else {
        return false;
    };
    has_abandoned(state, pinned_runner, watch)
        || has_left_run(state, record, pinned_runner)
}

fn has_abandoned(
    state: &StoredState,
    runner_id: &DeviceId,
    watch: &OutageWatch,
) -> bool {
    runs_no_tasks(state, runner_id) || watch.went_out(runner_id)
}

pub fn is_gone_from_run(
    state: &StoredState,
    record: &RunRecord,
    runner_id: &DeviceId,
) -> bool {
    runs_no_tasks(state, runner_id) || has_left_run(state, record, runner_id)
}

fn runs_no_tasks(state: &StoredState, device_id: &DeviceId) -> bool {
    state.devices.get(device_id).is_none_or(|device| {
        device.revoked || device.role == DeviceRole::Client
    })
}

fn has_left_run(
    state: &StoredState,
    record: &RunRecord,
    runner_id: &DeviceId,
) -> bool {
    find_run_workspace(state, record).is_some_and(|workspace_id| {
        !is_workspace_member(state, runner_id, workspace_id)
    })
}

fn find_lost_runners(
    state: &StoredState,
    record: &RunRecord,
    step_names: &[String],
) -> Vec<DeviceId> {
    let mut lost_runners = Vec::new();
    for step in &record.run.steps {
        let pinned_runner = record.pinned_steps.get(&step.name);
        if step_names.contains(&step.name)
            && let Some(runner_id) = step.runner.as_ref().or(pinned_runner)
            && !is_gone_from_run(state, record, runner_id)
        {
            lost_runners.push(runner_id.clone());
        }
    }
    lost_runners
}

fn is_pinned_to(
    state: &StoredState,
    record: &RunRecord,
    step: &RunStep,
    holder: &DeviceId,
) -> bool {
    let Some(task) = state.tasks.get(&record.run.task_id) else {
        return false;
    };
    let workflow = find_run_workflow(state, record);
    let target = target_for_step(record, step, task, workflow);
    let holder_target = RunnerTarget::SpecificRunner {
        device_id: holder.clone(),
    };
    target == holder_target
}

fn release_abandoned_steps(
    state: &mut StoredState,
    run_id: RunId,
    watch: &OutageWatch,
) -> Result<Change<usize>, ServerError> {
    let mut record = state
        .runs
        .get(&run_id)
        .cloned()
        .ok_or(ServerError::NotFound("the run"))?;
    let step_names = find_abandoned_steps(state, &record, watch);
    if step_names.is_empty() {
        return Ok(Change::unchanged(0));
    }

    let lost_runners = find_lost_runners(state, &record, &step_names);
    record.lost_runners.extend(lost_runners);
    for step_name in &step_names {
        record.pinned_steps.remove(step_name);
    }
    Ok(release_steps(state, record, &step_names))
}
