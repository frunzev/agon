use axum::Json;
use axum::extract::State;
use chrono::{DateTime, TimeDelta, Utc};
use orchestration_api::updates::ChangeTopic;
use orchestration_api::work::{
    HeartbeatAnswer, HeartbeatRequest, SetAcceptingRunsRequest,
};
use orchestration_core::device::Runner;
use orchestration_core::identifiers::DeviceId;

use crate::authentication::SignedRequest;
use crate::change::Change;
use crate::device_registration::name_device;
use crate::error::ServerError;
use crate::extractors::{PathValue, parse_json_body};
use crate::forgotten_work::find_forgotten_work;
use crate::lost_steps::{WorkReport, requeue_steps_missing_in};
use crate::memberships::require_device_access;
use crate::request_ledger::Presence;
use crate::runner_views::{show_runner_to, show_runners_to};
use crate::server::SharedServer;
use crate::stored_state::StoredState;

pub async fn list_runners(
    State(server): State<SharedServer>,
    request: SignedRequest,
) -> Result<Json<Vec<Runner>>, ServerError> {
    let caller_id = &request.caller.device_id;
    let runners =
        server.read(|state| Ok(show_runners_to(state, caller_id)))?;
    Ok(Json(runners))
}

pub async fn receive_heartbeat(
    State(server): State<SharedServer>,
    request: SignedRequest,
) -> Result<Json<HeartbeatAnswer>, ServerError> {
    request.caller.require_runner()?;
    let heartbeat: HeartbeatRequest = parse_json_body(&request.body)?;
    let runner_id = &request.caller.device_id;
    let runner = server.apply(runner_id, |state, _now| {
        record_heartbeat(state, runner_id, &heartbeat)
    })?;
    if heartbeat.slots_busy == 0 {
        let idle_report = WorkReport {
            runner_id,
            signed_at: request.signed_at,
            steps_in_work: &[],
        };
        requeue_steps_missing_in(&server, idle_report)?;
    } else {
        server.note_working_runner(runner_id)?;
    }
    let forgotten_work =
        server.read(|state| Ok(find_forgotten_work(state, &heartbeat)))?;
    Ok(Json(HeartbeatAnswer {
        runner,
        forgotten_work,
    }))
}

pub async fn set_accepting_runs(
    State(server): State<SharedServer>,
    PathValue(device_text): PathValue<String>,
    request: SignedRequest,
) -> Result<Json<Runner>, ServerError> {
    let runner_id = DeviceId(device_text);
    let caller_id = &request.caller.device_id;
    if caller_id != &runner_id {
        request.caller.require_client()?;
    }
    let accepting: SetAcceptingRunsRequest = parse_json_body(&request.body)?;
    let accepting_new_runs = accepting.accepting_new_runs;
    let runner = server.apply(caller_id, |state, _now| {
        switch_accepting(state, caller_id, &runner_id, accepting_new_runs)
    })?;
    let shown_runner =
        server.read(|state| Ok(show_runner_to(state, caller_id, runner)))?;
    Ok(Json(shown_runner))
}

#[derive(Clone, Copy, Debug)]
pub struct PresenceWatch<'presence> {
    pub presence: &'presence Presence,
    pub now: DateTime<Utc>,
    pub presence_timeout: TimeDelta,
}

impl PresenceWatch<'_> {
    pub fn is_present(&self, device_id: &DeviceId) -> bool {
        self.presence.get(device_id).is_some_and(|seen_at| {
            self.now.signed_duration_since(*seen_at) <= self.presence_timeout
        })
    }
}

pub fn present_runners(
    state: &StoredState,
    watch: &PresenceWatch<'_>,
) -> Vec<Runner> {
    state
        .runners
        .values()
        .map(|runner| apply_presence(runner, watch))
        .collect()
}

fn apply_presence(runner: &Runner, watch: &PresenceWatch<'_>) -> Runner {
    Runner {
        online: watch.is_present(&runner.device_id),
        ..runner.clone()
    }
}

fn record_heartbeat(
    state: &mut StoredState,
    runner_id: &DeviceId,
    heartbeat: &HeartbeatRequest,
) -> Result<Change<Runner>, ServerError> {
    if heartbeat.slots_busy > heartbeat.slots_total {
        return Err(ServerError::Invalid(
            "a runner cannot use more slots than it has".to_owned(),
        ));
    }
    let existing = state.runners.get(runner_id);
    let accepting_new_runs =
        existing.is_none_or(|runner| runner.accepting_new_runs);
    let runner = Runner {
        device_id: runner_id.clone(),
        labels: heartbeat.labels.clone(),
        slots_total: heartbeat.slots_total,
        slots_busy: heartbeat.slots_busy,
        link: heartbeat.link,
        online: true,
        accepting_new_runs,
        offers: heartbeat.offers.clone(),
        agents: heartbeat.agents.clone(),
        allowed_hosts: heartbeat.allowed_hosts.clone(),
        cached_repositories: heartbeat.cached_repositories.clone(),
    };
    if existing == Some(&runner) {
        return Ok(Change::unchanged(runner));
    }

    state.runners.insert(runner_id.clone(), runner.clone());
    let slot_noun = if runner.slots_total == 1 {
        "slot"
    } else {
        "slots"
    };
    let event_text = format!(
        "{} reported {} of {} {slot_noun} busy",
        name_device(state, runner_id),
        runner.slots_busy,
        runner.slots_total
    );
    Ok(Change::recorded(runner, ChangeTopic::Runners, event_text))
}

fn switch_accepting(
    state: &mut StoredState,
    caller_id: &DeviceId,
    runner_id: &DeviceId,
    accepting_new_runs: bool,
) -> Result<Change<Runner>, ServerError> {
    let device = state
        .devices
        .get(runner_id)
        .ok_or(ServerError::NotFound("the runner"))?;
    require_device_access(state, caller_id, device)?;
    let runner = state
        .runners
        .get_mut(runner_id)
        .ok_or(ServerError::NotFound("the runner"))?;
    if runner.accepting_new_runs == accepting_new_runs {
        return Ok(Change::unchanged(runner.clone()));
    }
    runner.accepting_new_runs = accepting_new_runs;
    let switched = runner.clone();
    let verb = if accepting_new_runs {
        "Resumed"
    } else {
        "Paused"
    };
    let event_text =
        format!("{verb} new runs on {}", name_device(state, runner_id));
    Ok(Change::recorded(switched, ChangeTopic::Runners, event_text))
}
