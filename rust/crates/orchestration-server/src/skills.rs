use axum::Json;
use axum::extract::State;
use chrono::{DateTime, Utc};
use orchestration_api::catalog::SaveSkillRequest;
use orchestration_api::updates::ChangeTopic;
use orchestration_core::identifiers::SkillId;
use orchestration_core::library::{Skill, SkillChangeOrigin};
use orchestration_core::naming::validate_name;
use orchestration_core::skill_history::record_skill_change;
use uuid::Uuid;

use crate::authentication::SignedRequest;
use crate::change::Change;
use crate::error::ServerError;
use crate::extractors::{PathValue, parse_json_body};
use crate::library_access::{
    reaches_scope, require_skill_change, require_whole_scope_access,
};
use crate::server::SharedServer;
use crate::stored_state::StoredState;

pub async fn list_skills(
    State(server): State<SharedServer>,
    request: SignedRequest,
) -> Result<Json<Vec<Skill>>, ServerError> {
    let caller_id = &request.caller.device_id;
    let skills = server.read(|state| {
        let visible_skills = state
            .skills
            .values()
            .filter(|skill| reaches_scope(state, caller_id, &skill.scope));
        Ok(visible_skills.cloned().collect())
    })?;
    Ok(Json(skills))
}

pub async fn save_skill(
    State(server): State<SharedServer>,
    request: SignedRequest,
) -> Result<Json<Skill>, ServerError> {
    request.caller.require_client()?;
    let save_request: SaveSkillRequest = parse_json_body(&request.body)?;
    let caller_id = &request.caller.device_id;
    let skill = server.apply(caller_id, |state, _now| {
        let skill_id = save_request.skill.id;
        if state.skills.contains_key(&skill_id) {
            require_skill_change(state, caller_id, skill_id)?;
        }
        let new_scope = &save_request.skill.scope;
        require_whole_scope_access(state, caller_id, new_scope)?;
        store_skill(state, &save_request.skill)
    });
    Ok(Json(skill?))
}

pub async fn update_skill(
    State(server): State<SharedServer>,
    PathValue(skill_uuid): PathValue<Uuid>,
    request: SignedRequest,
) -> Result<Json<Skill>, ServerError> {
    request.caller.require_client()?;
    let save_request: SaveSkillRequest = parse_json_body(&request.body)?;
    let skill_id = SkillId(skill_uuid);
    let caller_id = &request.caller.device_id;
    let skill = server.apply(caller_id, |state, now| {
        require_skill_change(state, caller_id, skill_id)?;
        let new_scope = &save_request.skill.scope;
        require_whole_scope_access(state, caller_id, new_scope)?;
        replace_skill(state, skill_id, &save_request.skill, now)
    })?;
    Ok(Json(skill))
}

fn store_skill(
    state: &mut StoredState,
    skill: &Skill,
) -> Result<Change<Skill>, ServerError> {
    validate_name(&skill.name)?;
    state.skills.insert(skill.id, skill.clone());
    let event_text = format!("Saved skill {}", skill.name);
    Ok(Change::recorded(
        skill.clone(),
        ChangeTopic::Skills,
        event_text,
    ))
}

fn replace_skill(
    state: &mut StoredState,
    skill_id: SkillId,
    skill: &Skill,
    now: DateTime<Utc>,
) -> Result<Change<Skill>, ServerError> {
    let existing = state
        .skills
        .get(&skill_id)
        .ok_or(ServerError::NotFound("the skill"))?;
    if skill.id != skill_id {
        return Err(ServerError::Invalid(
            "the skill id does not match the address".to_owned(),
        ));
    }
    validate_name(&skill.name)?;

    let kept = Skill {
        source: existing.source,
        instructions: existing.instructions.clone(),
        history: existing.history.clone(),
        ..skill.clone()
    };
    let replaced = if skill.instructions == existing.instructions {
        kept
    } else {
        let origin = SkillChangeOrigin::PersonEdit;
        record_skill_change(&kept, &skill.instructions, origin, now)
    };
    state.skills.insert(skill_id, replaced.clone());
    let event_text = format!("Changed skill {}", replaced.name);
    Ok(Change::recorded(replaced, ChangeTopic::Skills, event_text))
}
