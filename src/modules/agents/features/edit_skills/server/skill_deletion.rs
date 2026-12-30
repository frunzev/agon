use std::collections::BTreeSet;

use agon_shared::answering::{PathValue, ServerError, SignedRequest};
use agon_shared::changes::{Change, ChangeTopic};
use agon_shared::ids::SkillId;
use axum::extract::State;
use axum::http::StatusCode;
use uuid::Uuid;

use super::skill_access::require_skill_change;
use crate::agents::shared::forget_skills_in_tasks;
use crate::devices::{SharedServer, StoredState, append_notification};

pub async fn delete_skill(
    State(server): State<SharedServer>,
    PathValue(skill_uuid): PathValue<Uuid>,
    request: SignedRequest,
) -> Result<StatusCode, ServerError> {
    request.caller.require_client()?;
    let skill_id = SkillId(skill_uuid);
    let caller_id = &request.caller.device_id;
    server.apply(caller_id, |state, _now| {
        require_skill_change(state, caller_id, skill_id)?;
        drop_skill(state, skill_id)
    })?;
    Ok(StatusCode::NO_CONTENT)
}

fn drop_skill(
    state: &mut StoredState,
    skill_id: SkillId,
) -> Result<Change<()>, ServerError> {
    let removed = state
        .skills
        .remove(&skill_id)
        .ok_or(ServerError::NotFound("the skill"))?;
    forget_skills_in_tasks(state, &BTreeSet::from([skill_id]));
    append_notification(state, ChangeTopic::Tasks);
    let event_text = format!("Deleted skill {}", removed.name);
    Ok(Change::recorded((), ChangeTopic::Skills, event_text))
}
