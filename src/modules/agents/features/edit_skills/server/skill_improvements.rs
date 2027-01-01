use agon_shared::answering::{
    PathValue, ServerError, SignedRequest, parse_json_body,
};
use agon_shared::changes::{Change, ChangeTopic};
use agon_shared::encryption::{ItemProof, SEALED_TEXT_PREFIX};
use agon_shared::ids::{DeviceId, RunId, SkillId};
use agon_shared::scope::applies_to;
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::skill_access::{require_skill_access, require_skill_change};
use crate::agents::features::edit_skills::{
    ImproveSkillRequest, Skill, SkillChangeOrigin, SkillImprovement,
    UndoSkillChangeRequest,
};
use crate::agents::features::edit_skills::{
    record_skill_change, undo_latest_agent_change,
};
use crate::devices::{SharedServer, StoredState, append_notification};
use crate::tasks::{
    ApprovalAction, ApprovalRequest, CreateApprovalRequest, find_run_project,
    find_work_start, require_step_holder, store_new_approval,
};

const UNKNOWN_SKILL: &str = "the skill";
const NEVER_IMPROVED: &str = "agents may not improve this skill";
const SKILL_OF_OTHER_WORK: &str = "the run does not have that skill";
const UNSEALED_INSTRUCTIONS: &str = "the proposed instructions are not sealed";

pub async fn improve_skill(
    State(server): State<SharedServer>,
    PathValue(skill_uuid): PathValue<Uuid>,
    request: SignedRequest,
) -> Result<StatusCode, ServerError> {
    request.caller.require_runner()?;
    let improvement: ImproveSkillRequest = parse_json_body(&request.body)?;
    let skill_id = SkillId(skill_uuid);
    let runner_id = &request.caller.device_id;
    server.apply(runner_id, |state, now| {
        require_skill_access(state, runner_id, skill_id)?;
        take_improvement(state, runner_id, skill_id, &improvement, now)
    })?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn undo_skill_change(
    State(server): State<SharedServer>,
    PathValue(skill_uuid): PathValue<Uuid>,
    request: SignedRequest,
) -> Result<Json<Skill>, ServerError> {
    request.caller.require_client()?;
    let undo_request: UndoSkillChangeRequest = if request.body.is_empty() {
        UndoSkillChangeRequest::default()
    } else {
        parse_json_body(&request.body)?
    };
    let skill_id = SkillId(skill_uuid);
    let caller_id = &request.caller.device_id;
    let skill = server.apply(caller_id, |state, _now| {
        require_skill_change(state, caller_id, skill_id)?;
        restore_previous_version(state, skill_id, &undo_request)
    })?;
    Ok(Json(skill))
}

pub fn save_approved_improvement(
    state: &mut StoredState,
    approval: &ApprovalRequest,
    proof: Option<&ItemProof>,
    now: DateTime<Utc>,
) {
    let ApprovalAction::ImproveSkill {
        skill_id,
        proposed_instructions,
        ..
    } = &approval.action
    else {
        return;
    };
    let (Some(run_id), Some(skill)) =
        (approval.run_id, state.skills.get(skill_id).cloned())
    else {
        return;
    };

    let origin = SkillChangeOrigin::ApprovedAgentRun { run_id };
    let improved =
        record_skill_change(&skill, proposed_instructions, origin, now);
    save_improvement(state, improved, proof);
    append_notification(state, ChangeTopic::Skills);
}

fn take_improvement(
    state: &mut StoredState,
    runner_id: &DeviceId,
    skill_id: SkillId,
    improvement: &ImproveSkillRequest,
    now: DateTime<Utc>,
) -> Result<Change<()>, ServerError> {
    let skill = state
        .skills
        .get(&skill_id)
        .cloned()
        .ok_or(ServerError::NotFound(UNKNOWN_SKILL))?;
    require_step_holder(state, runner_id, improvement.run_id)?;
    require_run_skill(state, improvement.run_id, &skill)?;
    if !improvement.instructions.starts_with(SEALED_TEXT_PREFIX) {
        return Err(ServerError::Invalid(UNSEALED_INSTRUCTIONS.to_owned()));
    }

    let may_change_skill =
        require_skill_change(state, runner_id, skill_id).is_ok();
    let is_outdated =
        is_changed_since_reading(state, runner_id, improvement.run_id, &skill);
    match skill.improvement {
        SkillImprovement::Never => Err(ServerError::Forbidden(NEVER_IMPROVED)),
        SkillImprovement::Auto if may_change_skill && !is_outdated => {
            let origin = SkillChangeOrigin::AutomaticAgentRun {
                run_id: improvement.run_id,
            };
            let instructions = &improvement.instructions;
            let improved =
                record_skill_change(&skill, instructions, origin, now);
            save_improvement(state, improved, improvement.proof.as_ref());
            let event_text = format!("An agent improved skill {}", skill.name);
            Ok(Change::recorded((), ChangeTopic::Skills, event_text))
        }
        SkillImprovement::Auto | SkillImprovement::AskMe => {
            ask_to_improve(state, runner_id, skill_id, improvement, now)
        }
    }
}

fn is_changed_since_reading(
    state: &StoredState,
    runner_id: &DeviceId,
    run_id: RunId,
    skill: &Skill,
) -> bool {
    let record = state.runs.get(&run_id);
    let work_start =
        record.and_then(|record| find_work_start(record, runner_id));
    let Some(read_at) = work_start else {
        return false;
    };
    let own_change = SkillChangeOrigin::AutomaticAgentRun { run_id };
    skill.history.iter().any(|change| {
        change.origin != own_change && change.saved_at >= read_at
    })
}

fn require_run_skill(
    state: &StoredState,
    run_id: RunId,
    skill: &Skill,
) -> Result<(), ServerError> {
    let project = find_run_project(state, run_id)?;
    let has_skill = project.is_some_and(|project| {
        applies_to(&skill.scope, project.workspace_id, project.id)
    });
    if has_skill {
        return Ok(());
    }
    Err(ServerError::Forbidden(SKILL_OF_OTHER_WORK))
}

fn ask_to_improve(
    state: &mut StoredState,
    runner_id: &DeviceId,
    skill_id: SkillId,
    improvement: &ImproveSkillRequest,
    now: DateTime<Utc>,
) -> Result<Change<()>, ServerError> {
    let approval_request = CreateApprovalRequest {
        id: None,
        run_id: Some(improvement.run_id),
        action: ApprovalAction::ImproveSkill {
            skill_id,
            summary: improvement.summary.clone(),
            proposed_instructions: improvement.instructions.clone(),
        },
    };
    let opened = store_new_approval(state, runner_id, &approval_request, now)?;
    Ok(Change {
        outcome: (),
        effect: opened.effect,
    })
}

fn save_improvement(
    state: &mut StoredState,
    improved: Skill,
    proof: Option<&ItemProof>,
) {
    let skill_id = improved.id;
    let signed = Skill {
        instructions_proof: proof.cloned(),
        ..improved
    };
    state.skills.insert(skill_id, signed);
}

fn restore_previous_version(
    state: &mut StoredState,
    skill_id: SkillId,
    request: &UndoSkillChangeRequest,
) -> Result<Change<Skill>, ServerError> {
    let skill = state
        .skills
        .get(&skill_id)
        .ok_or(ServerError::NotFound(UNKNOWN_SKILL))?;
    let undone = undo_latest_agent_change(skill)
        .map_err(|problem| ServerError::Conflict(problem.to_string()))?;
    let restored = Skill {
        instructions_proof: request.proof.clone(),
        ..undone
    };

    state.skills.insert(skill_id, restored.clone());
    let event_text =
        format!("Undid the agent change to skill {}", restored.name);
    Ok(Change::recorded(restored, ChangeTopic::Skills, event_text))
}
