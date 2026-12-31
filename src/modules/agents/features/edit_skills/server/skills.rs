use agon_shared::answering::{
    PathValue, ServerError, SignedRequest, parse_json_body,
};
use agon_shared::changes::{Change, ChangeTopic};
use agon_shared::ids::SkillId;
use agon_shared::names::validate_name;
use axum::Json;
use axum::extract::State;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::skill_access::require_skill_saving;
use crate::agents::features::edit_skills::record_skill_change;
use crate::agents::features::edit_skills::{
    SaveSkillRequest, Skill, SkillChangeOrigin,
};
use crate::agents::shared::reaches_scope;
use crate::devices::{SharedServer, StoredState};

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
    });
    Ok(Json(skills?))
}

pub async fn save_skill(
    State(server): State<SharedServer>,
    request: SignedRequest,
) -> Result<Json<Skill>, ServerError> {
    request.caller.require_client()?;
    let save_request: SaveSkillRequest = parse_json_body(&request.body)?;
    let caller_id = &request.caller.device_id;
    let skill = server.apply(caller_id, |state, _now| {
        let skill = &save_request.skill;
        require_skill_saving(state, caller_id, skill.id, &skill.scope)?;
        store_skill(state, skill)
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
        let skill = &save_request.skill;
        require_skill_saving(state, caller_id, skill_id, &skill.scope)?;
        replace_skill(state, skill_id, skill, now)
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
        instructions_proof: existing.instructions_proof.clone(),
        history: existing.history.clone(),
        ..skill.clone()
    };
    let changed = if skill.instructions == existing.instructions {
        kept
    } else {
        let origin = SkillChangeOrigin::PersonEdit;
        record_skill_change(&kept, &skill.instructions, origin, now)
    };
    let replaced = Skill {
        instructions_proof: skill.instructions_proof.clone(),
        ..changed
    };
    state.skills.insert(skill_id, replaced.clone());
    let event_text = format!("Changed skill {}", replaced.name);
    Ok(Change::recorded(replaced, ChangeTopic::Skills, event_text))
}
